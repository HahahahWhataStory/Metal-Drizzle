//! Shots, explosions and other objects that draw themselves instead of using
//! the poses of a kind.
use crate::ram::*;
use crate::{machine::Hardware, tables};

const FLIP_X: u8 = 0x40;
const FLIP_Y: u8 = 0x80;

/// The sprites of one object. The list has room up to its boundary.
struct Pen {
    next: u8,
    x: u16,
    y: u16,
    full: bool,
}
impl Pen {
    /// Add a sprite, if this place is on the screen and the list has room.
    fn put(&mut self, r: &mut [u8], dx: u16, dy: u16, tile: u8, attributes: u8) {
        let (x, y) = (self.x.wrapping_add(dx), self.y.wrapping_add(dy));
        if x < 256 && y < 256 {
            self.put_anywhere(r, x as u8, y as u8, tile, attributes);
        }
    }
    fn put_anywhere(&mut self, r: &mut [u8], x: u8, y: u8, tile: u8, attributes: u8) {
        if self.full {
            return;
        }
        for (i, byte) in [y, tile, attributes, x].into_iter().enumerate() {
            r[OAM_Y + usize::from(self.next) + i] = byte;
        }
        self.next = self.next.wrapping_add(4);
        self.full = self.next == r[OAM_BOUNDARY];
    }
}

impl Hardware {
    fn pen(&self) -> Pen {
        Pen {
            next: self.ram[SPRITE_CURSOR],
            x: self.ptr(SCREEN_X),
            y: self.ptr(SCREEN_Y),
            full: false,
        }
    }
    /// Rows of sprites with consecutive tiles, each with a palette.
    fn draw_grid(&mut self, tile: u8, rows: &[&[u8]]) {
        let mut pen = self.pen();
        let mut tile = tile;
        let (x, mut y) = (pen.x as u8, pen.y as u8);
        for row in rows {
            let mut x = x;
            for &palette in *row {
                pen.put_anywhere(&mut self.ram, x, y, tile, 0x20 | palette);
                x = x.wrapping_add(8);
                tile += 2;
            }
            y = y.wrapping_add(16);
        }
        self.ram[SPRITE_CURSOR] = pen.next;
    }
    /// A spinning bonus with five frames, shown forwards and backwards.
    fn draw_spinner(&mut self, slot: usize) {
        let r = &mut self.ram;
        if r[GAME_TICK] & 3 == 0 && r[MODE] == mode::PLAY {
            let time = r[OBJ_TIMER + slot].wrapping_add(1);
            r[OBJ_TIMER + slot] = if time >= 10 { 0 } else { time };
        }
        let time = r[OBJ_TIMER + slot];
        let frame = self.lookup(tables::SPINNER_SHOT_FRAMES, time);
        let mut pen = self.pen();
        for side in 0..2 {
            let tile = self.lookup(
                tables::SPINNER_SHOT_TILES,
                frame.wrapping_mul(2).wrapping_add(side),
            );
            let x = (pen.x as u8).wrapping_add(8 * side);
            let y = pen.y as u8;
            pen.put_anywhere(&mut self.ram, x, y, tile, 0x23);
        }
        self.ram[SPRITE_CURSOR] = pen.next;
    }
    /// The long beam of the strongest weapon.
    fn draw_beam(&mut self, slot: usize) {
        let mut pen = self.pen();
        let r = &mut self.ram;
        r[VISIBLE + slot] = 128;
        let flags = r[OBJ_RENDER_FLAGS + slot];
        if r[OBJ_POSE + slot] != 0 {
            pen.put(r, 0, 0, 0x1d, flags & 0xb8 | 1);
            pen.put(r, 8, 0, 0x1f, flags & 0xb8 | 1);
            pen.put(r, 16, 0, 0x1d, flags | FLIP_X | 1);
        } else {
            // The lower end wraps around in a looping stage.
            let wraps = r[VERTICAL_WRAP] != 0 && pen.y < 256;
            let below = if wraps && pen.y >= 224 {
                16u16.wrapping_sub(240)
            } else {
                16
            };
            pen.put(r, 0, 0, 0x1b, flags & 0x70 | 1);
            let below = if pen.y < 256 {
                pen.y.wrapping_add(below)
            } else {
                pen.y & 255
            };
            if pen.x < 256 && below < 256 {
                let attributes = flags | FLIP_Y | 1;
                pen.put_anywhere(r, pen.x as u8, below as u8, 0x1b, attributes);
            }
        }
        r[SPRITE_CURSOR] = pen.next;
    }
    /// A shot is one sprite sideways, or the two halves of a vertical one.
    fn draw_shot(&mut self, slot: usize, half: u8, palette: u8) {
        let mut pen = self.pen();
        let r = &mut self.ram;
        if pen.x >= 256 || pen.y >= 256 {
            return;
        }
        let flags = r[OBJ_RENDER_FLAGS + slot];
        pen.put(r, 0, 0, half, flags & 0xb0 | palette);
        pen.put(r, 8, 0, half, flags | FLIP_X | palette);
        self.finish_shot(slot, &pen);
    }
    fn finish_shot(&mut self, slot: usize, pen: &Pen) {
        let drawn = pen.next != self.ram[SPRITE_CURSOR];
        self.ram[VISIBLE + slot] = if drawn { 128 } else { 0 };
        self.ram[SPRITE_CURSOR] = pen.next;
    }
    fn draw_spread_shot(&mut self, slot: usize) {
        if self.ram[OBJ_DELAY + slot] != 0 {
            return;
        }
        self.ram[VISIBLE + slot] = 128;
        if self.ram[VELOCITY_X + slot] == 0 {
            self.draw_shot(slot, 0x7f, 1);
            return;
        }
        let mut pen = self.pen();
        if pen.x < 256 && pen.y < 256 {
            let flags = self.ram[OBJ_RENDER_FLAGS + slot];
            pen.put(&mut self.ram, 0, 0, 0x5f, flags | 1);
            self.finish_shot(slot, &pen);
        }
    }

    /// The effect was hiding an object, which returns now, or it is over.
    pub(super) fn end_effect(&mut self, slot: usize) {
        let r = &mut self.ram;
        let kind = r[OBJ_DELAY + slot];
        if kind == 0 {
            self.unload_object(slot);
            self.ram[VISIBLE + slot] = 0;
            return;
        }
        r[OBJ_TYPE + slot] = kind;
        r[OBJ_POSE + slot] = r[OBJ_TIMER + slot];
        r[OBJ_TIMER + slot] = 0;
        self.leave_effect(slot);
    }
    /// A hatched enemy runs towards the player.
    pub(super) fn end_hatching(&mut self, slot: usize) {
        let ahead = self.object_position(0).0 >= self.object_position(slot).0;
        let r = &mut self.ram;
        r[OBJ_TYPE + slot] = 0x43;
        r[OBJ_STATE + slot] = 0;
        r[OBJ_PHASE + slot] = 0;
        if ahead {
            r[OBJ_RENDER_FLAGS + slot] |= FLIP_X;
            r[OBJ_TIMER + slot] = 128;
        }
        r[VELOCITY_X + slot] = if ahead { 2 } else { 254 };
        r[COLLISION_FLAGS + slot] = 0xc2;
        self.shift_x(slot, 4);
    }
}

impl Hardware {
    /// Draw an object whose kind has a handler of its own.
    pub(super) fn draw_special(&mut self, slot: usize, kind: u8) {
        let h = self;
        match kind {
            0x81 => h.draw_spread_shot(slot),
            0x82 => h.draw_beam(slot),
            0x84 => h.draw_shot(slot, 0x3f, 3),
            0x85 => h.draw_grid(0x81, &[&[3, 2], &[3, 2]]),
            0x86 => h.draw_grid(0x89, &[&[2, 3], &[2, 3]]),
            0x87 => h.draw_grid(0x91, &[&[2; 4], &[3; 4]]),
            0x88 => h.draw_spinner(slot),
            _ => {}
        }
    }
}
