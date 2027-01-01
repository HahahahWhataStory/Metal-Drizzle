//! Enemies of the later stages: guns on lifts, riders on rails, guns with a
//! reach of their own, and what the three turrets release.
use super::aim::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

const FLIP_X: u8 = 0x40;
const FLIP_Y: u8 = 0x80;
const WAITING: u8 = 0x40;
const LIFTED_GUN: u8 = 0x70;
const LIFTED_SHOT: u8 = 0x47;
const LONG_SHOT: u8 = 0x59;
const LONG_GUNS: std::ops::Range<u8> = 0x58..0x5b;
const MINE_SHOT: u8 = 0x5c;
/// The bit of a cell that belongs to a rail.
const RAIL: u8 = 1;

impl Hardware {
    /// One enemy less. Others may already have brought the count to 0.
    fn count_out(&mut self) {
        let left = self.ram[LIVE_ENEMIES].wrapping_sub(1);
        self.ram[LIVE_ENEMIES] = if left < 128 { left } else { 0 };
    }
    fn on_rail(&mut self, slot: usize, offsets: Table) -> bool {
        let direction = self.ram[OBJ_STATE + slot];
        let (x, y) = self.object_position(slot);
        let dx = self.lookup(offsets, direction);
        let dy = self.lookup(offsets, direction.wrapping_add(4));
        let cell = self.cell_at(x.wrapping_add(dx.into()), y.wrapping_add(dy.into()));
        cell & RAIL != 0
    }
    /// Keep to the rail. At its end turn to either side, or leave.
    fn ride_rail(&mut self, slot: usize) {
        if self.on_rail(slot, tables::RAIL_AHEAD) {
            return;
        }
        let direction = self.ram[OBJ_STATE + slot];
        let turn = if self.on_rail(slot, tables::RAIL_FIRST_SIDE) {
            direction
        } else if self.on_rail(slot, tables::RAIL_SECOND_SIDE) {
            direction.wrapping_add(4)
        } else {
            self.remove_object(slot);
            return self.count_out();
        };
        let direction = self.lookup(tables::RAIL_TURNS, turn);
        let other = direction.wrapping_add(4);
        self.ram[OBJ_STATE + slot] = direction;
        self.ram[OBJ_POSE + slot] = self.lookup(tables::RAIL_RIDER_POSES, direction);
        self.set_flip(slot, self.lookup(tables::RAIL_RIDER_POSES, other));
        self.ram[VELOCITY_X + slot] = self.lookup(tables::RAIL_RIDER_SPEEDS, direction);
        self.ram[VELOCITY_Y + slot] = self.lookup(tables::RAIL_RIDER_SPEEDS, other);
    }

    /// A lift that comes down with a gun, hands it over and folds up.
    pub(super) fn update_lift(&mut self, slot: usize) {
        self.stop_object(slot);
        let frame = self.ram[OBJ_FRAME + slot];
        let gun = usize::from(self.ram[OBJ_STATE + slot]);
        match self.ram[OBJ_POSE + slot] {
            0 if self.ram[OBJ_YLO + slot] != 0xfa => self.ram[VELOCITY_Y + slot] = 2,
            pose @ (0 | 1) => {
                if pose == 0 {
                    self.ram[OBJ_YLO + slot] = 0xf8;
                    self.ram[OBJ_POSE + slot] = 1;
                    self.ram[OBJ_POSE + gun] = 1;
                    self.ram[OBJ_TYPE + gun] = LIFTED_GUN;
                }
                let collision = &mut self.ram[COLLISION_FLAGS + gun];
                *collision = *collision & 0xf8 | 2;
            }
            2 if frame == 7 => {
                self.ram[OBJ_FRAME + slot] = 0;
                self.ram[OBJ_POSE + slot] = 3;
            }
            2 => {}
            _ if frame >= 6 => self.unload_object(slot),
            _ => {}
        }
    }
    pub(super) fn update_rising_lift(&mut self, slot: usize) {
        self.stop_object(slot);
        if self.ram[OBJ_POSE + slot] != 0 || self.ram[OBJ_YLO + slot] == 0x86 {
            self.unload_object(slot);
        } else {
            self.ram[VELOCITY_Y + slot] = 254;
        }
    }

    /// The shot of a gun that waits for it to leave before it fires again.
    pub(super) fn update_long_shot(&mut self, slot: usize) {
        let r = &mut self.ram;
        if r[VISIBLE + slot] >= 128 {
            if r[OBJ_PHASE + slot] != r[SPRITE_PASS] {
                r[VELOCITY_Y + slot] = r[OBJ_TIMER + slot];
                r[VELOCITY_X + slot] = r[OBJ_DELAY + slot];
                r[OBJ_POSE + slot] &= 1;
            }
            return;
        }
        r[COLLISION_FLAGS + slot] = 128;
        let gun = usize::from(r[OBJ_STATE + slot]);
        self.remove_object(slot);
        if LONG_GUNS.contains(&self.ram[OBJ_TYPE + gun]) {
            self.ram[OBJ_STATE + gun] = 0;
        }
    }
    /// Turn a gun to the side of the player. Bit 0 of its pose: it turns.
    fn turn_long_gun(&mut self, slot: usize) {
        let pose = self.ram[OBJ_POSE + slot];
        let flags = self.ram[OBJ_RENDER_FLAGS + slot];
        if pose & 1 != 0 {
            match self.ram[OBJ_FRAME + slot] {
                7 => self.ram[OBJ_POSE + slot] = pose & 2,
                4 => {
                    self.ram[OBJ_RENDER_FLAGS + slot] = flags ^ (FLIP_X | FLIP_Y);
                    self.ram[OBJ_FRAME + slot] = 5;
                }
                _ => {}
            }
            return;
        }
        let (x, y) = self.object_position(slot);
        let (px, py) = self.object_position(0);
        let (beyond, flip, turning) = if pose & 2 == 0 {
            let y = (y as u8).wrapping_sub(8);
            (py < 0x8000 && py > y.into(), FLIP_Y, 1)
        } else {
            (px > x.wrapping_sub(6), FLIP_X, 3)
        };
        if beyond != (flags & flip != 0) {
            self.ram[OBJ_POSE + slot] = turning;
            self.ram[OBJ_FRAME + slot] = 0;
        }
    }

    /// A missile of the three turrets. It unfolds first.
    pub(super) fn update_turret_missile(&mut self, slot: usize) {
        let r = &mut self.ram;
        if r[OBJ_POSE + slot] != 7 {
            r[OBJ_FRAME + slot] = 0;
            r[ANIMATING + slot] = 0;
            r[OBJ_POSE + slot] = r[OBJ_POSE + slot].wrapping_add(1);
        } else if r[OBJ_FRAME + slot] == 0 {
            r[OBJ_FRAME + slot] = 1;
        } else {
            r[VELOCITY_X + slot] = if r[BOSS_ACTIVE] >= 128 { 252 } else { 254 };
        }
    }
    /// A bomb that flies ahead until it is above or below the player, and opens
    /// at the next of certain places.
    pub(super) fn update_turret_bomb(&mut self, slot: usize) {
        const OPEN: u8 = 4;
        const PLACES: u8 = 14;
        if self.ram[BOSS_ACTIVE] < 128 && self.ram[SPRITE_PASS] & 1 == 0 {
            return self.stop_object(slot);
        }
        let mut goal = self.ram[OBJ_XLO].wrapping_add(0x1c);
        if self.ram[OBJ_STATE + slot] >= 128 {
            goal = goal.wrapping_sub(0x10);
        }
        let x = self.ram[OBJ_XLO + slot];
        if x < goal {
            self.ram[OBJ_PHASE + slot] = 128;
        }
        let arrived = self.ram[OBJ_PHASE + slot] >= 128
            && (0..PLACES).any(|i| x == self.lookup(tables::TURRET_BOMB_PLACES, i));
        let r = &mut self.ram;
        if !arrived {
            r[VELOCITY_X + slot] = 252;
        } else if r[OBJ_POSE + slot] != OPEN {
            r[OBJ_POSE + slot] = r[OBJ_POSE + slot].wrapping_add(1);
            r[VELOCITY_X + slot] = 0;
        } else {
            let flipped = r[OBJ_RENDER_FLAGS + slot] >= 128;
            r[VELOCITY_Y + slot] = if flipped { 4 } else { 252 };
        }
    }
    /// A shot of the three turrets that runs between the two walls.
    pub(super) fn update_zigzag(&mut self, slot: usize) {
        if self.ram[OBJ_YHI + slot] != 0 {
            return self.remove_object(slot);
        }
        let r = &mut self.ram;
        if matches!(r[OBJ_YLO + slot], 0x20 | 0xc0) {
            r[OBJ_POSE + slot] = r[OBJ_POSE + slot].wrapping_add(1);
        }
        r[OBJ_STATE + slot] = r[OBJ_STATE + slot].wrapping_add(1);
        let odd = r[OBJ_STATE + slot] & 1 != 0;
        r[VELOCITY_X + slot] = if odd { 252 } else { 0 };
        let mut runs = odd && r[OBJ_POSE + slot] == 0;
        if r[OBJ_POSE + slot] == 7 {
            // It has turned around at a wall.
            r[OBJ_XLO + slot] = r[OBJ_XLO + slot].wrapping_add(4);
            r[VELOCITY_X + slot] = 252;
            r[OBJ_POSE + slot] = 0;
            runs = true;
        } else if r[OBJ_POSE + slot] == 5 {
            r[OBJ_RENDER_FLAGS + slot] ^= FLIP_Y;
        }
        r[VELOCITY_Y + slot] = match (runs, r[OBJ_RENDER_FLAGS + slot] >= 128) {
            (false, _) => 0,
            (true, false) => 8,
            (true, true) => 248,
        };
    }
}

impl Machine {
    pub(super) fn update_rail_rider(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            h.count_out();
            self.destroy(slot);
        } else if h.ram[VISIBLE + slot] == 0 && h.object_position(slot).0 < h.ptr(CAMERA_XLO) {
            h.remove_object(slot);
            h.count_out();
        } else {
            h.ride_rail(slot);
        }
    }

    /// The gun of a lift. It shoots in twelve directions, one after another.
    pub(super) fn update_lifted_gun(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.stop_object(slot);
        match h.ram[OBJ_POSE + slot] {
            DEFEATED.. => {
                let lift = usize::from(h.ram[OBJ_TIMER + slot]);
                h.ram[OBJ_POSE + lift] = 2;
                h.ram[COLLISION_FLAGS + lift] = 5;
                return self.destroy(slot);
            }
            0 => return,
            _ => {}
        }
        if h.ram[OBJ_DELAY + slot] != 0 {
            h.ram[OBJ_DELAY + slot] -= 1;
            return;
        }
        let variant = h.ram[OBJ_STATE + slot];
        h.ram[OBJ_DELAY + slot] = h.lookup(tables::LIFTED_GUN_DELAYS, variant);
        let place = h.ram[OBJ_PHASE + slot];
        let shot = self.release(slot, |h, shot| {
            h.ram[OBJ_TYPE + shot] = LIFTED_SHOT;
            h.ram[OBJ_PHASE + slot] = match place.wrapping_add(1) {
                12 => 0,
                next => next,
            };
            h.ram[OBJ_YLO + shot] = h.ram[OBJ_YLO + slot].wrapping_add(8);
            let x = h.object_position(slot).0.wrapping_add(8);
            h.set_object_x(shot, x);
        });
        let Ok(shot) = shot else {
            return;
        };
        let h = &mut self.hw;
        let directions = if h.object_position(shot).0 >= h.object_position(0).0 {
            tables::LIFTED_GUN_AIM_LEFT
        } else {
            h.ram[OBJ_RENDER_FLAGS + shot] |= FLIP_X;
            tables::LIFTED_GUN_AIM_RIGHT
        };
        let direction = h.lookup(directions, place);
        h.ram[OBJ_POSE + shot] = h.lookup(tables::LIFTED_GUN_SHOT_POSES, place);
        let flip = h.lookup(tables::LIFTED_GUN_SHOT_FLIPS, place);
        let flags = &mut h.ram[OBJ_RENDER_FLAGS + shot];
        *flags = *flags & !FLIP_Y | flip;
        h.ram[DEFEAT_CAUSE] = shot as u8;
        h.launch(shot, direction, FAST);
    }

    pub(super) fn update_long_gun(&mut self, slot: usize) {
        let r = &self.hw.ram;
        if r[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        let ready = r[OBJ_STATE + slot] == 0 && r[SPAWN_PHASE] >= 128;
        if ready && r[VISIBLE + slot] >= 128 {
            // Without space the original turns the slot where its search ended.
            if let Err(other) = self.fire_long_gun(slot) {
                return self.hw.turn_long_gun(other);
            }
        }
        self.hw.turn_long_gun(slot);
    }
    fn fire_long_gun(&mut self, slot: usize) -> Result<usize, usize> {
        self.release(slot, |h, shot| {
            if h.ram[PRIORITY_SOUND] == 0 {
                h.ram[PRIORITY_SOUND] = 0x2f;
            }
            h.ram[OBJ_STATE + slot] = shot as u8;
            h.ram[OBJ_PHASE + shot] = h.ram[SPRITE_PASS];
            h.ram[OBJ_TYPE + shot] = LONG_SHOT;
            h.ram[OBJ_ACTIVE + shot] = WAITING;
            h.ram[OBJ_STATE + shot] = slot as u8;
            let flags = h.ram[OBJ_RENDER_FLAGS + slot];
            let upright = h.ram[OBJ_POSE + slot] & 2 == 0;
            // Its first step is as long as the shot itself.
            let forward = flags & if upright { FLIP_Y } else { FLIP_X } != 0;
            let (distance, speed) = if forward { (16, 48) } else { (-48, 208) };
            if upright {
                h.place_at(shot, slot, 8, distance);
                h.ram[OBJ_POSE + shot] = 2;
                h.ram[OBJ_TIMER + shot] = speed;
                h.ram[OBJ_DELAY + shot] = 0;
            } else {
                h.place_at(shot, slot, distance, 8);
                h.ram[OBJ_POSE + shot] = 3;
                h.ram[OBJ_DELAY + shot] = speed;
                h.ram[OBJ_TIMER + shot] = 0;
            }
        })
    }

    /// A mine that bursts towards the player when it comes into the picture,
    /// or when it is hit.
    pub(super) fn update_mine(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] < DEFEATED {
            if h.ptr(CAMERA_XLO).wrapping_add(16) < h.object_position(slot).0 {
                return;
            }
            h.ram[OBJ_STATE + slot] = 1;
            h.ram[OBJ_PHASE + slot] = 0;
            h.ram[OBJ_DELAY + slot] = 0;
            h.stop_object(slot);
        }
        h.ram[LIVE_ENEMIES] = h.ram[LIVE_ENEMIES].wrapping_sub(1);
        let mut side = 0;
        let shot = self.release(slot, |h, shot| {
            h.ram[OBJ_TYPE + shot] = MINE_SHOT;
            h.place_at(shot, slot, 0, 0);
            h.ram[DEFEAT_CAUSE] = shot as u8;
            side = h.lookup(tables::MINE_SIDES, h.aim(shot));
            let speeds = tables::MINE_SHOT_SPEEDS;
            h.ram[VELOCITY_X + shot] = h.lookup(speeds, side);
            h.ram[VELOCITY_Y + shot] = h.lookup(speeds, side.wrapping_add(4));
            h.ram[OBJ_POSE + shot] = if side & 1 != 0 { 0 } else { 4 };
            let offset = |table: Table, i: u8| {
                i16::from_le_bytes([h.lookup(table, i), h.lookup(table, i.wrapping_add(1))])
            };
            let i = side.wrapping_mul(2);
            let dx = offset(tables::MINE_SHOT_FLIPS, i.wrapping_add(4));
            let dy = offset(tables::MINE_SHOT_Y, i);
            h.place_at(shot, slot, dx, dy);
        });
        if let Ok(shot) = shot {
            let flip = self.hw.lookup(tables::MINE_SHOT_FLIPS, side);
            self.hw.set_flip(shot, flip);
            self.destroy(slot);
        }
    }
}
