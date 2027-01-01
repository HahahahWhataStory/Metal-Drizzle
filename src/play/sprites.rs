use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};
const DEFEATED: u8 = 128;

impl Machine {
    pub(super) fn update_objects(&mut self) {
        self.hw.ram[OBJECT_SLOT] = 23;
        while self.hw.ram[OBJECT_SLOT] != 0 {
            let slot = self.hw.ram[OBJECT_SLOT] as usize;
            let ram = &self.hw.ram;
            let frozen = slot >= 4 && ram[FREEZE] >= 128 && ram[OBJ_POSE + slot] < 128;
            if ram[OBJ_ACTIVE + slot] != 0 && !frozen {
                let terrain = self.hw.terrain_around(slot);
                self.update_object(slot);
                self.hw.restore_terrain(terrain);
            }
            self.hw.ram[OBJECT_SLOT] -= 1;
        }
    }
    pub(super) fn build_sprites(&mut self) -> Result<(), String> {
        let defs = self.hw.data.entry(tables::SPRITES_ROOT, 0);
        self.hw.put_ptr(SPRITE_TABLE_PTR, defs);
        let ram = &mut self.hw.ram;
        ram[SPRITE_PASS] = ram[SPRITE_PASS].wrapping_add(1);
        let ascending = ram[SPRITE_PASS] & 1 != 0;
        let limit = ram[OAM_BOUNDARY];
        ram[OAM_Y + limit as usize] = 240;
        ram[SPRITE_CURSOR] = limit.wrapping_add(4);
        for i in 0..OBJECT_SLOTS {
            let slot = if ascending { i } else { OBJECT_SLOTS - 1 - i };
            let active = self.hw.ram[OBJ_ACTIVE + slot];
            if slot == 0 {
                if active & self.hw.ram[SLOT_ZERO_MASK] & 128 == 0 {
                    continue;
                }
            } else if active == 0 {
                continue;
            }
            let place = self.hw.screen_place(slot);
            self.hw.draw_slot_at(slot, place)?;
            if self.hw.ram[SPRITE_CURSOR] == limit {
                break;
            }
        }
        let mut cursor = self.hw.ram[SPRITE_CURSOR];
        if cursor != limit && self.hw.ram[HUD_HIDDEN] < 128 {
            cursor = self.hw.draw_hud(cursor, limit);
        }
        while cursor != limit {
            self.hw.ram[OAM_Y + cursor as usize] = 240;
            cursor = cursor.wrapping_add(4)
        }
        self.hw.ram[OAM_BOUNDARY] = limit.wrapping_add(48);
        Ok(())
    }

    pub(super) fn refresh_objects(&mut self) {
        self.load_enemies();
        let h = &mut self.hw;
        let (left, right) = h.view_edges();
        h.ram[GAME_TICK] = h.ram[GAME_TICK].wrapping_add(1);
        h.put_ptr(CULL_LEFT, left.wrapping_sub(64));
        h.put_ptr(CULL_RIGHT, right.wrapping_add(64));
        for slot in (1..OBJECT_SLOTS).rev() {
            if h.ram[OBJ_ACTIVE + slot] >= 128 {
                h.cull_object(slot);
            }
            if h.ram[OBJ_ACTIVE + slot] != 0 {
                let terrain = h.terrain_around(slot);
                h.move_object(slot);
                h.check_contacts(slot);
                h.object_gravity(slot);
                h.restore_terrain(terrain);
            }
        }
    }
}

impl Hardware {
    // Standard sprite cells form an 8 by 16 pixel grid. Preserve the scratch
    // coordinates because callers inspect them after a clipped or full list.
    fn emit_cells(&mut self, explicit_attrs: bool) -> u8 {
        let h = self;
        let mut cursor = h.ram[SPRITE_CURSOR];
        let mut x = h.ptr(SCREEN_X);
        let mut y = h.ptr(SCREEN_Y);
        let origin = h.ptr(SPRITE_ORIGIN);
        let wrapping = h.ram[VERTICAL_WRAP] != 0;
        let r = &mut h.ram;
        'rows: loop {
            loop {
                let base = 512 + cursor as usize;
                if x < 256 {
                    r[base + 3] = x as u8;
                    if wrapping || y < 240 {
                        let tile = r[SPRITE_TILE_BUFFER + r[TILE_INDEX] as usize];
                        if tile == 0 {
                            r[base] = 240
                        } else {
                            r[base] = y as u8;
                            if explicit_attrs {
                                r[base + 1] = tile;
                                r[base + 2] = r[SPRITE_ATTRIBUTE_BUFFER + r[TILE_INDEX] as usize];
                            } else {
                                r[base + 1] = tile | 1;
                                r[base + 2] = if tile & 1 == 0 {
                                    r[SPRITE_ATTRIBUTES]
                                } else {
                                    r[FLIP_ATTRIBUTES]
                                };
                            }
                            cursor = cursor.wrapping_add(4);
                            if cursor == r[OAM_BOUNDARY] {
                                break 'rows;
                            }
                        }
                    }
                }
                r[TILE_INDEX] = r[TILE_INDEX].wrapping_add(1);
                x = x.wrapping_add(8);
                r[COLUMNS_LEFT] = r[COLUMNS_LEFT].wrapping_sub(1);
                if r[COLUMNS_LEFT] == 0 {
                    break;
                }
            }
            x = origin;
            r[COLUMNS_LEFT] = r[SPRITE_WIDTH];
            y = y.wrapping_add(16);
            if wrapping && y as u8 >= 240 {
                y = y.wrapping_sub(240);
                if explicit_attrs {
                    y = y.wrapping_add(256)
                }
            }
            r[ROWS_LEFT] = r[ROWS_LEFT].wrapping_sub(1);
            if r[ROWS_LEFT] == 0 {
                break;
            }
        }
        h.put_ptr(SCREEN_X, x);
        h.put_ptr(SCREEN_Y, y);
        cursor
    }
}

impl Hardware {
    /// Where the upper left corner of an object is on the screen. The address of
    /// the sprite definitions must be in place.
    pub(super) fn screen_place(&mut self, slot: usize) -> (u16, u16) {
        let (world_x, world_y) = self.object_position(slot);
        let x = world_x.wrapping_sub(self.ptr(CAMERA_XLO));
        let camera = u16::from(self.ram[CAMERA_YLO]);
        let loops = self.ram[VERTICAL_WRAP] != 0;
        let kind = self.ram[OBJ_TYPE + slot];
        if kind >= 128 {
            let y = if loops {
                ((world_y & 255) + 240 - camera) % 240
            } else {
                world_y.wrapping_sub(camera)
            };
            return (x, y);
        }
        let def = self.word(self.ptr(SPRITE_TABLE_PTR).wrapping_add(2 * u16::from(kind)));
        let pair = self.ram[OBJ_POSE + slot].wrapping_mul(2);
        let dx = self.read(def + u16::from(pair.wrapping_add(0x7d)));
        let dy = if self.ram[OBJ_RENDER_FLAGS + slot] & 128 == 0 {
            self.read(def + u16::from(pair.wrapping_add(0x7e)))
        } else {
            0
        };
        let y = if loops {
            ((world_y & 255) + u16::from(dy) + 240 - camera) % 240
        } else {
            world_y.wrapping_add(dy.into())
        };
        (x.wrapping_add(dx.into()), y)
    }
}

/// Resolve a pose and its frame into a row-major grid of tile numbers.
/// High-bit object types use independent renderers in the fixed bank.
impl Hardware {
    /// Draw an object at any place of the screen.
    pub(super) fn draw_slot_at(&mut self, slot: usize, (x, y): (u16, u16)) -> Result<(), String> {
        let h = &mut *self;
        let kind = h.ram[OBJ_TYPE + slot];
        h.ram[OBJECT_SLOT] = slot as u8;
        h.ram[SPRITE_ATTRIBUTES] = 0;
        if kind >= 128 {
            return self.special_sprite(slot, kind, (x, y));
        }
        let def = h.word(h.ptr(SPRITE_TABLE_PTR).wrapping_add(2 * kind as u16));
        h.put_ptr(SPRITE_DEF_PTR, def);
        let flags = h.ram[OBJ_RENDER_FLAGS + slot];
        h.ram[FLIP_ATTRIBUTES] = flags;
        let flash = h.ram[OBJ_FLASH_COUNTER + slot].saturating_sub(1);
        h.ram[OBJ_FLASH_COUNTER + slot] = flash;
        let palette = if flash & 1 == 1 { 1 } else { h.read(def) & 3 };
        h.ram[OBJ_RENDER_FLAGS + slot] = (flags & 0xf0) | palette;
        h.ram[SPRITE_ATTRIBUTES] = if flags & 3 == 1 {
            flags
        } else {
            let attributes = if flash & 1 == 1 {
                h.data.flash[usize::from(kind)]
            } else {
                h.read(def + 1)
            };
            (flags & 0xc0) | attributes
        };
        let pose = h.ram[OBJ_POSE + slot];
        // Offsets into a definition are one byte and wrap. A defeated pose of
        // 128 therefore keeps the size and position of pose 0.
        let field = |start: u8, index: u8| def + u16::from(start.wrapping_add(index));
        let pair = pose.wrapping_mul(2);
        h.ram[ANIMATION_MASK + slot] = h.read(field(5, pose));
        let width = h.read(field(0x4d, pair));
        let height = h.read(field(0x4e, pair));
        let count = width as usize * height as usize;
        if count == 0 || count > 128 {
            return Err(format!(
                "Invalid sprite {kind:02X}/{pose} size {width}x{height}"
            ));
        }
        h.ram[SPRITE_WIDTH] = width;
        h.ram[SPRITE_HEIGHT] = height;
        h.ram[COLUMNS_LEFT] = width;
        h.ram[ROWS_LEFT] = height;
        h.ram[TILE_COUNT] = count as u8;
        h.put_ptr(SCREEN_X, x);
        h.put_ptr(SCREEN_Y, y);
        h.put_ptr(SPRITE_ORIGIN, x);
        // A defeated pose reads past the list of first frames.
        let first = if pose == DEFEATED {
            0xca
        } else {
            pose.wrapping_mul(8)
        };
        let frame = first.wrapping_add(h.ram[OBJ_FRAME + slot]);
        let sequence = h.read(field(13, frame));
        let table = def + 0xcd;
        let tiles = h.word(table + sequence.wrapping_mul(2) as u16);
        h.put_ptr(SEQUENCE_PTR, table);
        h.put_ptr(TILE_LIST_PTR, tiles);
        h.ram[TILE_INDEX] = 0;
        h.ram[SPRITE_BANK] = h.read(field(0x8d, frame));
        let (w, rows) = (width as usize, height as usize);
        for row in 0..rows {
            let sy = if flags & 128 == 0 {
                row
            } else {
                rows - 1 - row
            };
            for col in 0..w {
                let sx = if flags & 64 == 0 { col } else { w - 1 - col };
                h.ram[SPRITE_TILE_BUFFER + row * w + col] =
                    h.read(tiles.wrapping_add((sy * w + sx) as u16));
            }
        }
        let cursor = self.emit_cells(false);
        let r = &mut self.ram;
        let visible = cursor != r[SPRITE_CURSOR];
        if visible {
            r[SPRITE_CURSOR] = cursor;
            let bank = CHR_BANKS + 2 + (r[SPRITE_TILE_BUFFER] >> 6) as usize;
            if r[SPRITE_BANK] != 0 && r[SPRITE_BANK] != r[bank] {
                r[bank] = r[SPRITE_BANK];
                r[CHR_DIRTY] = 128
            }
        }
        r[VISIBLE + slot] = if visible || r[SPRITE_TILE_BUFFER] == 0 {
            128
        } else {
            0
        };
        if r[VISIBLE + slot] == 0
            && r[COLLISION_FLAGS + slot] & 64 != 0
            && r[OBJ_ACTIVE + slot] >= 128
        {
            r[VELOCITY_X + slot] = 0;
            r[VELOCITY_Y + slot] = 0;
        }
        Ok(())
    }

    fn special_sprite(&mut self, slot: usize, kind: u8, (x, y): (u16, u16)) -> Result<(), String> {
        let h = &mut *self;
        h.put_ptr(SCREEN_X, x);
        h.put_ptr(SPRITE_ORIGIN, x);
        h.put_ptr(SCREEN_Y, y);
        if kind == 0x80 {
            // A single tile that waits out its delay before it appears.
            let r = &mut h.ram;
            if r[OBJ_DELAY + slot] == 0 {
                r[VISIBLE + slot] = 128;
                if x < 256 && y < 256 {
                    let cursor = r[SPRITE_CURSOR];
                    let sprite = [y as u8, 0x15, r[OBJ_RENDER_FLAGS + slot] | 1, x as u8];
                    let start = 512 + usize::from(cursor);
                    for (i, byte) in sprite.into_iter().enumerate() {
                        r[start + i] = byte;
                    }
                    r[SPRITE_CURSOR] = cursor.wrapping_add(4);
                }
            }
            return Ok(());
        }
        if !matches!(kind, 0x83 | 0x89 | 0x8a) {
            self.draw_special(slot, kind);
            return Ok(());
        }
        let sequence = h
            .data
            .entry(tables::EFFECTS, h.ram[OBJ_STATE + slot].into());
        h.put_ptr(SPRITE_DEF_PTR, sequence);
        let frame = h.read(sequence + u16::from(h.ram[OBJ_PHASE + slot]));
        if frame >= 128 {
            // The final event either restores a saved object or launches it.
            if kind != 0x89 {
                self.end_effect(slot);
            } else {
                self.end_hatching(slot);
            }
            return Ok(());
        }
        let frames = &h.data.effect_frames;
        let picture = frames.get(usize::from(frame)).ok_or("Unknown effect")?;
        let [width, height] = picture.size;
        let count = picture.tiles.len();
        h.ram[SPRITE_TILE_BUFFER..SPRITE_TILE_BUFFER + count].copy_from_slice(&picture.tiles);
        h.ram[SPRITE_ATTRIBUTE_BUFFER..SPRITE_ATTRIBUTE_BUFFER + count]
            .copy_from_slice(&picture.attributes);
        h.ram[COLUMNS_LEFT..=TILE_COUNT].copy_from_slice(&[width, height, count as u8]);
        h.ram[SPRITE_WIDTH] = width;
        h.ram[SPRITE_HEIGHT] = height;
        h.ram[TILE_INDEX] = 0;
        self.ram[SPRITE_CURSOR] = self.emit_cells(true);
        Ok(())
    }
}
