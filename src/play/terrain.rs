//! Object terrain response. Actors probe three points along their leading
//! edge. Shots use two points from the projectile table and a weapon mask.
use super::movement::tile_boundary;
use super::physics::collision_address;
use crate::ram::*;
use crate::{machine::Hardware, routines::tables};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Axis {
    Horizontal,
    Vertical,
}

fn shift_row(y: u16, delta: i16, wrap: bool) -> u16 {
    if wrap {
        ((y & 255) as i16 + delta).rem_euclid(240) as u16
    } else {
        y.wrapping_add_signed(delta)
    }
}

fn stop_row(y: u16, speed: i8, wrap: bool) -> u16 {
    let edge = tile_boundary(y, speed);
    if wrap {
        edge.wrapping_add(240) % 240
    } else {
        edge
    }
}

impl Hardware {
    fn object_tile(&mut self, x: u16, y: u16) -> u8 {
        self.put_ptr(PROBE_X, x);
        self.put_ptr(PROBE_Y, y);
        let cell = collision_address(x, y as u8, self.ram[STAGE_END + 1]);
        self.put_ptr(COLLISION_CELL_PTR, cell);
        self.ram[cell as usize]
    }
    pub(super) fn resolve_terrain(&mut self, slot: usize, axis: Axis) {
        let flags = self.ram[COLLISION_FLAGS + slot];
        if flags & 64 != 0 {
            match axis {
                Axis::Horizontal => self.actor_wall(slot),
                Axis::Vertical => self.actor_floor(slot),
            }
        } else if flags & 8 != 0 {
            self.shot_terrain(slot, axis);
        }
    }
    fn actor_wall(&mut self, slot: usize) {
        self.ram[FILL_TILE] = 0;
        let dx = self.ram[VELOCITY_X + slot] as i8;
        if dx == 0 {
            return;
        }
        let x = self.ptr(if dx < 0 { PLAYER_LEFT } else { PLAYER_RIGHT });
        let top = self.ptr(PLAYER_TOP);
        let bottom = self.ptr(PLAYER_BOTTOM);
        let sum = top.wrapping_add(bottom);
        for (index, mut y) in [top, bottom, sum / 2].into_iter().enumerate() {
            if index == 2 {
                if sum >= 512 {
                    self.put_ptr(PROBE_Y, sum);
                    return;
                }
                if self.ram[VERTICAL_WRAP] != 0 && y >= 240 {
                    y -= 240;
                }
            }
            if self.object_tile(x, y) & 0xe0 != 0xe0 {
                continue;
            }
            let width = if dx > 0 { self.ram[BOX_WIDTH] } else { 0 };
            let left = tile_boundary(x, dx).wrapping_sub(width.into());
            self.put_ptr(PROBE_X, left);
            self.set_object_x(slot, left.wrapping_sub(self.ram[WORK7B].into()));
            self.ram[VELOCITY_X + slot] = 0;
            break;
        }
    }
    fn actor_floor(&mut self, slot: usize) {
        let dy = self.ram[VELOCITY_Y + slot] as i8;
        if dy == 0 {
            return;
        }
        let wrap = self.ram[VERTICAL_WRAP] != 0;
        let flipped = self.ram[OBJ_RENDER_FLAGS + slot] >= 128;
        let y = self.ptr(if dy < 0 { PLAYER_TOP } else { PLAYER_BOTTOM });
        let left = self.ptr(PLAYER_LEFT);
        let right = self.ptr(PLAYER_RIGHT);
        for x in [left, right, left.wrapping_add(right) / 2] {
            let tile = self.object_tile(x, y);
            let mut snapped = stop_row(y, dy, wrap);
            if self.ram[JUMP_TIME + slot] < 26 {
                let ceiling = if flipped { 64 } else { 32 };
                self.ram[CEILING_MASK] = ceiling;
                if tile & ceiling == 0 {
                    continue;
                }
                self.ram[JUMP_TIME + slot] = 30;
            } else {
                if tile < 128 {
                    continue;
                }
                if tile & 6 != 0 {
                    self.terrain_hazard(slot);
                }
                self.put_ptr(WORK72, y);
                if wrap {
                    self.ram[WORK74] = dy.unsigned_abs();
                }
                let delta = y.wrapping_sub(snapped) as u8;
                let reached = if wrap {
                    let distance = if dy < 0 {
                        snapped + 240 - y
                    } else {
                        y + 240 - snapped
                    };
                    distance % 240 <= u16::from(dy.unsigned_abs())
                } else if dy < 0 {
                    delta >= dy as u8
                } else {
                    delta <= dy as u8
                };
                if !reached {
                    continue;
                }
                self.ram[JUMP_TIME + slot] = 0;
            }
            if dy > 0 {
                snapped = shift_row(snapped, -i16::from(self.ram[BOX_HEIGHT]), wrap);
            }
            self.put_ptr(PROBE_Y, snapped);
            let origin = if flipped {
                snapped
            } else {
                shift_row(snapped, -i16::from(self.ram[BOX_DY]), wrap)
            };
            self.set_object_y(slot, origin);
            self.ram[VELOCITY_Y + slot] = 0;
            break;
        }
    }
    fn shot_terrain(&mut self, slot: usize, axis: Axis) {
        let (x, y) = self.object_position(slot);
        let kind = self.ram[OBJ_TYPE + slot] & 127;
        let mask = if self.ram[OBJ_POSE + slot] >= 128 {
            16
        } else {
            8
        };
        self.ram[WORK7B] = kind;
        self.ram[WORK7B + 1] = mask;
        let wrap = self.ram[VERTICAL_WRAP] != 0;
        let horizontal = axis == Axis::Horizontal;
        let speed = self.ram[if horizontal { VELOCITY_X } else { VELOCITY_Y } + slot] as i8;
        let probes = if horizontal {
            tables::WALL_PROBES
        } else {
            tables::FLOOR_PROBES
        };
        let kind = u16::from(kind);
        let leading = if speed < 0 { 0 } else { 4 };
        for sample in [0, 4] {
            let (ix, iy) = if horizontal {
                (leading, sample)
            } else {
                (sample, leading)
            };
            let col = x.wrapping_add(self.table(probes, kind + ix).into());
            let row = shift_row(y, self.table(probes, kind + 8 + iy).into(), wrap);
            if horizontal && (col >= 0x8000 || col >> 8 > u16::from(self.ram[STAGE_END + 1])) {
                self.put_ptr(PROBE_X, col);
                self.put_ptr(PROBE_Y, row);
                return;
            }
            if self.object_tile(col, row) & mask == 0 {
                continue;
            }
            self.ram[OBJ_STATE + slot] = 128;
            if horizontal {
                let edge = tile_boundary(col, speed);
                self.put_ptr(PROBE_X, edge);
                self.set_object_x(slot, edge.wrapping_sub(8));
                self.ram[VELOCITY_X + slot] = 0;
            } else {
                let edge = stop_row(row, speed, wrap);
                self.put_ptr(PROBE_Y, edge);
                self.set_object_y(slot, shift_row(edge, -8, wrap));
                self.ram[VELOCITY_Y + slot] = 0;
                if self.ram[WEAPON] < 128 {
                    self.set_object_x(slot, x.wrapping_sub(4));
                }
            }
            break;
        }
    }
}

impl Hardware {
    pub(super) fn cull_object(&mut self, slot: usize) {
        let (x, y) = self.object_position(slot);
        let left = self.ptr(CULL_LEFT) as i16;
        let right = self.ptr(CULL_RIGHT) as i16;
        // Nothing left of the stage counts as visible, even near its start.
        let in_view = (left.max(0)..right).contains(&(x as i16))
            && (self.ram[VERTICAL_WRAP] != 0 || (-64..320).contains(&(y as i16)));

        if in_view || self.ram[VISIBLE + slot] >= 128 {
            return;
        }
        self.ram[OBJ_ACTIVE + slot] = 0;
        self.ram[OBJ_XHI + slot] = 128;
        self.ram[CONTACT + slot] = 128;
        let kind = self.ram[OBJ_TYPE + slot];
        if kind < 128 && self.table(tables::OBJECT_IGNORES_TERRAIN, kind.into()) != 0 {
            self.ram[LIVE_ENEMIES] = self.ram[LIVE_ENEMIES].wrapping_sub(1);
        }
        for base in [VELOCITY_X, VELOCITY_Y, VISIBLE] {
            self.ram[base + slot] = 0;
        }
    }
    fn support_tiles(&mut self, slot: usize) {
        let flipped = self.ram[OBJ_RENDER_FLAGS + slot] >= 128;
        let y = if flipped {
            self.ptr(PLAYER_TOP)
        } else {
            self.ptr(PLAYER_BOTTOM)
        };
        let row = shift_row(
            y,
            if flipped { -1 } else { 1 },
            self.ram[VERTICAL_WRAP] != 0,
        );
        let left = self.ptr(PLAYER_LEFT);
        let right = self.ptr(PLAYER_RIGHT);
        let mut flags = 0;
        self.ram[SUPPORT_TILES] = 0;
        for x in [left, right, left.wrapping_add(right) / 2] {
            let tile = self.object_tile(x, row);
            self.ram[SUPPORT_TILES] += tile >> 7;
            flags |= tile;
        }
        if flags & 6 != 0 {
            self.terrain_hazard(slot);
            self.ram[VELOCITY_Y + slot] = 0;
        }
        if self.ram[SUPPORT_TILES] == 0 {
            self.ram[JUMP_TIME + slot] = 26;
        }
    }
    fn terrain_hazard(&mut self, slot: usize) {
        self.ram[OBJ_RENDER_FLAGS + slot] = (self.ram[OBJ_RENDER_FLAGS + slot] & 0xf0) | 1;
        self.ram[OBJ_POSE + slot] = 128;
        self.ram[OBJ_STATE + slot] = 1;
        for base in [OBJ_PHASE, COLLISION_FLAGS, VELOCITY_X] {
            self.ram[base + slot] = 0;
        }
    }
}

impl crate::machine::Machine {
    pub(super) fn object_gravity(&mut self, slot: usize) {
        let r = &self.hw.ram;
        if r[VISIBLE + slot] < 128 || r[COLLISION_FLAGS + slot] < 128 || r[FREEZE] >= 128 {
            return;
        }
        if r[JUMP_TIME + slot] == 0 {
            self.update_bounds();
            self.hw.support_tiles(slot);
            self.reg.y = 0;
        }
        let age = self.hw.ram[JUMP_TIME + slot];
        if age != 0 {
            let next = if age == 50 { age } else { age.wrapping_add(1) };
            self.hw.ram[JUMP_TIME + slot] = next;
            let table = if self.hw.ram[OBJ_RENDER_FLAGS + slot] >= 128 {
                tables::JUMP_HEIGHTS_FLIPPED
            } else {
                tables::JUMP_HEIGHTS
            };
            self.hw.ram[VELOCITY_Y + slot] = self.hw.table(table, next.into());
            self.reg.y = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_edges_wrap_only_in_looping_stages() {
        assert_eq!(stop_row(0, 1, true), 239);
        assert_eq!(stop_row(239, -1, true), 0);
        assert_eq!(stop_row(239, -1, false), 240);
        assert_eq!(shift_row(2, -8, true), 234);
    }
}
