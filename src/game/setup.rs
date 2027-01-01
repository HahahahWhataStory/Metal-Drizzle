//! What each kind of object does as it comes into play, before its first frame.
use super::spawn::wrap_row;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

const FLIP_X: u8 = 0x40;
const FLIP_Y: u8 = 0x80;
/// Present, but neither culled nor able to touch the player's weapons.
const WAITING: u8 = 0x40;

impl Hardware {
    /// The second loop of the game gives enemies more health.
    fn harden(&mut self, slot: usize, level: u8) {
        if self.ram[BOSS_ACTIVE] >= 128 {
            let more = self.lookup(tables::EXTRA_HEALTH, level);
            self.ram[HEALTH + slot] = self.ram[HEALTH + slot].wrapping_add(more);
        }
    }
    fn hide(&mut self, slot: usize) {
        self.ram[VISIBLE + slot] = 0;
    }
    fn wait(&mut self, slot: usize) {
        self.ram[OBJ_ACTIVE + slot] = WAITING;
        self.hide(slot);
    }
    /// Place an object at a height of the screen in a looping stage.
    pub(super) fn set_screen_row(&mut self, slot: usize, row: u8) {
        self.ram[OBJ_YLO + slot] = wrap_row(u16::from(self.ram[CAMERA_YLO]) + u16::from(row));
    }
    /// A gate closes one side of the screen, depending on gravity.
    fn prepare_gate(&mut self, slot: usize, number: u8) {
        let gravity = self.ram[GRAVITY];
        let side = if gravity < 128 {
            number
        } else {
            number.wrapping_add(6)
        };
        let pose = self.lookup(tables::GATE_POSES, side);
        self.ram[OBJ_POSE + slot] = pose;
        self.ram[OBJ_DELAY + slot] = pose;
        self.ram[OBJ_PHASE + slot] = gravity;
        self.set_flip(slot, self.lookup(tables::GATE_FLIPS, side));
        let (_, y) = self.object_position(slot);
        if self.ram[VERTICAL_WRAP] == 0 {
            self.set_object_y(slot, y.wrapping_sub(48));
        } else {
            let y = y as u8;
            let above = y.checked_sub(48).unwrap_or(y.wrapping_add(192));
            self.ram[OBJ_YLO + slot] = wrap_row(above.into());
        }
    }
    /// Blocks that grow out of a wall remember their column, so that each one
    /// exists only once.
    fn prepare_block(&mut self, slot: usize) {
        let column = (self.object_position(slot).0 >> 4) as u8;
        let taken = &mut self.ram[BOSS_WORK..BOSS_WORK + 8];
        if taken.contains(&column) {
            self.remove_object(slot);
            return;
        }
        let number = taken.iter().rposition(|&t| t == 0).unwrap_or(0);
        taken[number] = column;
        self.ram[OBJ_TIMER + slot] = number as u8;
        self.wait(slot);
    }
    /// Enemies of a formation start at fixed places around the camera.
    fn prepare_formation(&mut self, slot: usize) {
        let place = self.ram[OBJ_STATE + slot];
        let x = self.data.entry(tables::FORMATION_X, place.into());
        self.set_object_x(slot, self.ptr(CAMERA_XLO).wrapping_add(x));
        let y = self.lookup(tables::FORMATION_Y, place.wrapping_mul(2));
        let y = self.ram[CAMERA_YLO].wrapping_add(y);
        self.set_object_y(slot, y.into());
        self.ram[OBJ_RENDER_FLAGS + slot] = self.lookup(tables::FORMATION_FLIPS, place);
        self.ram[OBJ_PHASE + slot] = self.lookup(tables::FORMATION_STEPS, place);
    }
}

impl Machine {
    pub(super) fn prepare_object(&mut self, slot: usize) {
        let kind = self.hw.ram[OBJ_TYPE + slot] & 127;
        let h = &mut self.hw;
        match kind {
            0x06 => self.prepare_pair(slot),
            0x08 => self.prepare_wall_turret(slot),
            0x09 | 0x11 => {
                // Walkers use the player's gravity, or the opposite one.
                let opposite = if kind == 0x11 { FLIP_Y } else { 0 };
                let gravity = (h.ram[OBJ_RENDER_FLAGS] ^ opposite) & FLIP_Y;
                let flags = &mut h.ram[OBJ_RENDER_FLAGS + slot];
                *flags = *flags & !FLIP_Y | gravity;
                self.link_object(slot);
                self.hw.harden(slot, 0);
            }
            0x0d | 0x13 => {
                if kind == 0x13 {
                    h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_Y;
                }
                h.ram[OBJ_TIMER + slot] = 45;
                h.harden(slot, 1);
            }
            0x0e => {
                h.harden(slot, 1);
                h.shift_x(slot, 4);
                h.ram[OBJ_TIMER + slot] = 45;
            }
            0x12 => {
                // The other side of a wall turret becomes the same kind.
                let y = &mut h.ram[OBJ_YLO + slot];
                *y = y.wrapping_sub(7);
                h.ram[OBJ_STATE + slot] = 1;
                h.ram[OBJ_TYPE + slot] = 0x08;
                h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_X | FLIP_Y;
                self.prepare_wall_turret(slot);
            }
            0x14 => h.wait(slot),
            0x16 | 0x25..=0x27 => self.prepare_orbit(slot),
            0x17 => {
                h.ram[OBJ_TIMER + slot] = 45;
                h.harden(slot, 2);
            }
            0x1b => {
                h.prepare_formation(slot);
                h.harden(slot, 0);
            }
            0x1d | 0x28 => {
                h.ram[OBJ_POSE + slot] = 5;
                h.harden(slot, 2);
            }
            0x20 => {
                h.ram[OBJ_TIMER + slot] = 12;
                h.harden(slot, 5);
            }
            0x21 | 0x55 => h.harden(slot, 4),
            0x24 | 0x68 => h.prepare_block(slot),
            0x29 | 0x69 => {
                if kind == 0x69 {
                    h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_X;
                }
                h.use_tiles(4, 0xcb);
                h.use_tiles(5, 0xcd);
                h.ram[OBJ_STATE + slot] = 90;
                h.harden(slot, 1);
            }
            0x2c | 0x2e | 0x6c | 0x6e => h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_X,
            0x2f => {
                // No stage uses this one. Its routine is missing.
                h.use_tiles(4, 0xdb);
                h.use_tiles(5, 0xdd);
            }
            0x31 => self.prepare_boss_cover(slot),
            0x37 => {
                h.ram[OBJ_PHASE + slot] = 59;
                h.harden(slot, 1);
            }
            0x39 => {
                h.set_screen_row(slot, 16);
                h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_Y;
            }
            0x3a => h.set_screen_row(slot, 192),
            0x41 | 0x42 => {
                h.ram[VELOCITY_X + slot] = 254;
                h.ram[VELOCITY_Y + slot] = 0;
                if h.ram[OBJ_XHI] == 0 {
                    h.ram[PALETTE_UPLOAD] = 128;
                }
                h.harden(slot, 0);
            }
            0x44 => {
                h.use_tiles(4, 0x11);
                h.use_tiles(5, 0x12);
                if h.ram[GRAVITY] < 128 {
                    h.ram[OBJ_PHASE + slot] = 6;
                }
                h.harden(slot, 3);
            }
            0x48..=0x4d => {
                h.use_tiles(4, 0x10);
                h.prepare_gate(slot, kind - 0x48);
            }
            0x4e..=0x53 => {
                h.use_tiles(5, 0x10);
                h.prepare_gate(slot, kind - 0x4e);
            }
            0x58 | 0x5a => {
                if kind == 0x5a {
                    h.ram[OBJ_POSE + slot] = 2;
                }
                h.hide(slot);
                h.harden(slot, 3);
            }
            0x64 => h.harden(slot, 3),
            _ => {}
        }
    }
    fn prepare_wall_turret(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.ram[COLLISION_FLAGS + slot] |= 128;
        h.hide(slot);
        self.link_object(slot);
        self.hw.harden(slot, 0);
    }
    /// A flyer carries a gun, which is an object of its own.
    fn prepare_pair(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.ram[OBJ_PHASE + slot] = 30;
        h.ram[OBJ_ACTIVE + slot] = WAITING;
        h.harden(slot, 2);
        h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_Y;
        let Ok(gun) = h.free_object() else {
            return;
        };
        self.release_into(gun, gun, |h, gun| {
            h.ram[OBJ_TIMER + gun] = slot as u8;
            h.ram[OBJ_TIMER + slot] = gun as u8;
            h.ram[OBJ_TYPE + gun] = 0x07;
            h.place_on_screen(gun, slot, 0, 0);
        });
        self.hw.ram[OBJ_ACTIVE + gun] = WAITING;
        self.hw.harden(gun, 3);
    }
    /// Satellites circle around a center that stays hidden.
    fn prepare_orbit(&mut self, slot: usize) {
        let center = match self.hw.free_object() {
            Ok(center) => center,
            Err(last) => {
                self.hw.remove_object(last);
                return;
            }
        };
        self.release_into(center, center, |h, center| {
            h.ram[OBJ_STATE + center] = slot as u8;
            h.ram[OBJ_TYPE + center] = 0x15;
        });
        let h = &mut self.hw;
        h.ram[PARENT_SLOT] = slot as u8;
        h.ram[OBJ_STATE + slot] = center as u8;
        h.harden(slot, 1);
    }
    /// The first boss hides behind a cover, which takes the hits.
    fn prepare_boss_cover(&mut self, slot: usize) {
        const COVER: usize = 21;
        const BOSS: usize = 23;
        self.release_into(COVER, slot, |h, cover| {
            h.place_on_screen(cover, BOSS, 0, 0);
            h.ram[OBJ_TYPE + cover] = 0x40;
            h.ram[OBJ_ACTIVE + cover] = WAITING;
            h.ram[OBJ_STATE + cover] = 16;
        });
        self.hw.ram[OBJ_TIMER + COVER] = self.hw.ram[HEALTH + COVER];
    }

    /// Connect an object with the others around it once it has a place.
    pub(super) fn link_object(&mut self, slot: usize) {
        let h = &mut self.hw;
        match h.ram[OBJ_TYPE + slot] & 127 {
            0x08 | 0x09 => h.ram[OBJ_PHASE + slot] = 120,
            0x14 => h.shift_x(slot, 4),
            0x16 | 0x25..=0x27 => {
                let center = usize::from(h.ram[OBJ_STATE + slot]);
                h.place_at(center, slot, 0, 0);
                h.ram[OBJ_ACTIVE + slot] = WAITING;
            }
            _ => {}
        }
    }
}
