//! Aiming at the player, and what happens to an object that is destroyed.
//! Directions are sixteenths of a circle.
use super::spawn::wrap_row;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

pub(super) const DEFEATED: u8 = 128;
/// Speeds for each direction.
pub(super) const MEDIUM: [Table; 2] = [tables::AIM_MEDIUM_X, tables::AIM_MEDIUM_Y];
pub(super) const ROUND: [Table; 2] = [tables::AIM_ROUND_X, tables::AIM_ROUND_Y];
pub(super) const FAST: [Table; 2] = [tables::AIM_FAST_X, tables::AIM_FAST_Y];
/// The kind of most enemy shots.
pub(super) const SHOT: u8 = 0x0f;

impl Hardware {
    /// The direction from an object to the middle of the player.
    pub(super) fn aim(&self, slot: usize) -> u8 {
        let (x, y) = self.object_position(slot);
        let (px, py) = self.object_position(0);
        let (px, y) = (px.wrapping_add(12), y as u8);
        let left = x < 0x8000 && x >= px;
        let dx = if left {
            x.wrapping_sub(px)
        } else {
            px.wrapping_sub(x)
        };
        let py = (py as u8).wrapping_add(16);
        let loops = self.ram[VERTICAL_WRAP] != 0;
        let py = if loops && py >= 240 { py - 240 } else { py };
        // In a looping stage the camera row tells which of the two is higher.
        let camera = self.ram[CAMERA_YLO];
        let (up, dy) = if loops && y < camera && py >= camera {
            (true, y.wrapping_sub(py).wrapping_sub(16))
        } else if loops && y >= camera && py < camera {
            (false, py.wrapping_sub(y).wrapping_sub(16))
        } else {
            (y >= py, y.abs_diff(py))
        };
        let quarter = u16::from(left) | u16::from(up) << 1;
        let distance = u16::from(dy & 0xf0) | (dx & 511) >> 4;
        let directions = self.data.entry(tables::AIM_ROOT, 0);
        self.data.byte(directions + quarter * 256 + distance)
    }
    /// Choose the shorter way to turn towards the player.
    pub(super) fn aim_turn(&mut self, slot: usize) {
        let goal = self.aim(slot);
        let r = &mut self.ram;
        r[OBJ_PHASE + slot] = goal;
        let pair = goal << 4 | r[OBJ_STATE + slot];
        self.ram[OBJ_DELAY + slot] = self.lookup(tables::TURN_DELAYS, pair);
    }
    /// Turn one step towards the goal that was chosen before.
    pub(super) fn turn(&mut self, slot: usize) {
        let r = &mut self.ram;
        if r[OBJ_STATE + slot] != r[OBJ_PHASE + slot] {
            r[OBJ_STATE + slot] = r[OBJ_STATE + slot].wrapping_add(r[OBJ_DELAY + slot]) & 15;
        }
    }
    /// Look for the player and show the direction.
    pub(super) fn face_player(&mut self, slot: usize) {
        self.aim_turn(slot);
        let direction = self.ram[OBJ_STATE + slot];
        self.ram[OBJ_POSE + slot] = self.lookup(tables::GUN_POSES, direction);
        self.set_flip(slot, self.lookup(tables::GUN_FLIPS, direction));
    }
    pub(super) fn turn_to_player(&mut self, slot: usize) {
        self.turn(slot);
        self.face_player(slot);
    }

    /// Return from the corner of an explosion to the corner of its object.
    pub(super) fn leave_effect(&mut self, slot: usize) {
        let kind = self.ram[OBJ_TYPE + slot];
        let dx = i16::from(self.lookup(tables::EXPLOSION_X, kind));
        let dy = self.lookup(tables::EXPLOSION_Y, kind);
        self.shift_x(slot, 8 - dx);
        if self.ram[VERTICAL_WRAP] < 128 {
            self.shift_y(slot, 8 - i16::from(dy));
            return;
        }
        let mut y = self.ram[OBJ_YLO + slot].wrapping_add(8);
        if y >= 240 {
            y -= 240;
        }
        y = match y.checked_sub(dy) {
            Some(y) => y,
            None => y.wrapping_sub(dy).wrapping_add(16),
        };
        // The original corrects by 16 rows, which is not quite one turn.
        self.ram[OBJ_YLO + slot] = wrap_row(y.into());
    }
    /// The stage ends here. Each boss leads to a scene of its own.
    pub(super) fn defeat_boss(&mut self) {
        self.ram[MODE] = mode::BOSS_DEFEAT;
        self.ram[SUBMODE] = self.ram[STAGE_INDEX];
    }
}

impl Machine {
    pub(super) fn destroy(&mut self, slot: usize) {
        self.hw.ram[PRIORITY_SOUND] = 14;
        self.explode(slot);
    }
    /// Replace an object by an explosion, and add its points.
    pub(super) fn explode(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.ram[OBJ_POSE + slot] = 0;
        h.ram[OBJ_TIMER + slot] = 0;
        let points = u16::from(h.ram[OBJ_VARIANT + slot] << 3);
        for i in 0..6 {
            let digit = h.table(tables::POINTS, points + 5 - i);
            h.ram[DIGIT_SCRATCH + usize::from(i)] = digit;
        }
        self.hw.add_score(SCORE_DIGITS);
        self.hw.add_score(SECOND_SCORE);
        let h = &mut self.hw;
        let kind = h.ram[OBJ_TYPE + slot] & 127;
        h.ram[OBJ_TYPE + slot] = 0x83;
        h.ram[COLLISION_FLAGS + slot] = h.ram[COLLISION_FLAGS + slot] & 16 | 5;
        h.shift_x(slot, h.lookup(tables::EXPLOSION_X, kind).into());
        let dy = h.lookup(tables::EXPLOSION_Y, kind);
        if h.ram[VERTICAL_WRAP] < 128 {
            h.shift_y(slot, dy.into());
        } else {
            let y = h.ram[OBJ_YLO + slot].wrapping_add(dy);
            h.ram[OBJ_YLO + slot] = wrap_row(y.into());
        }
    }
    /// Release a shot towards the player or in a given direction.
    pub(super) fn shoot(
        &mut self,
        slot: usize,
        setup: impl FnOnce(&mut Hardware, usize),
    ) -> Result<usize, usize> {
        self.release(slot, |h, shot| {
            h.ram[OBJ_TYPE + shot] = SHOT;
            setup(h, shot);
        })
    }
}
