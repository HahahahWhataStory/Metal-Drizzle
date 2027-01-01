//! Bosses that move through the whole screen.
use super::aim::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

const DEBRIS: u8 = 0x03;
const TOUCH: u8 = 1;

/// Two objects that fly as one. Each knows the slot of the other.
const PARTNER: usize = OBJ_TIMER;

// The walker drops bombs, which bounce off or sink into the ground.
const WALKER: u8 = 0x20;
const SINKING: u8 = 0x22;
const BOUNCING: u8 = 0x23;

// The jumper appears in a corner, rushes to another one, and disappears.
const JUMPS: usize = BOSS_WORK + 1;
const REST: usize = BOSS_WORK + 2;
const CURVE: usize = BOSS_WORK + 3;
const STEPS: usize = BOSS_WORK + 4;
const PACE: usize = BOSS_WORK + 5;
const CORNER: usize = BOSS_WORK + 6;
const NEXT_CORNER: usize = BOSS_WORK + 7;
/// The orb circles around this slot.
const JUMPER: usize = 21;

impl Hardware {
    /// Follow a list of speeds. The phase is the place in the list.
    pub(super) fn follow_path(&mut self, slot: usize) {
        let step = self.ram[OBJ_PHASE + slot].wrapping_add(1);
        self.ram[OBJ_PHASE + slot] = step;
        let path = u16::from(self.ram[OBJ_STATE + slot]);
        let speeds = self.data.entry(tables::MOVEMENTS, path) + u16::from(step.wrapping_mul(2));
        self.ram[VELOCITY_X + slot] = self.read(speeds);
        self.ram[VELOCITY_Y + slot] = self.read(speeds + 1);
    }
    /// Place the explosions of a large object. Each kind has a place of its own.
    fn place_debris(&mut self, slot: usize, kind: u16) {
        let (x, y) = self.object_position(slot);
        let dx = self.data.entry(tables::DEBRIS_X, kind);
        let dy = self.data.entry(tables::DEBRIS_Y, kind);
        self.put_ptr(SPAWN_X, x.wrapping_add(dx));
        self.put_ptr(SPAWN_Y, y.wrapping_add(dy));
    }

    pub(super) fn update_orb(&mut self, slot: usize) {
        const TURN: u8 = 160;
        let angle = self.ram[OBJ_STATE + slot];
        let dx = self.lookup(tables::ORB_CIRCLE, angle);
        let dy = self.table(tables::ORB_CIRCLE, u16::from(angle) + 40);
        for (field, offset) in [(OBJ_XLO, dx), (OBJ_YLO, dy)] {
            self.ram[field + slot] = self.ram[field + JUMPER]
                .wrapping_add(8)
                .wrapping_add(offset);
        }
        let pace = if self.ram[BOSS_ACTIVE] < 128 { 1 } else { 4 };
        let angle = angle.wrapping_add(pace);
        self.ram[OBJ_STATE + slot] = if angle >= TURN { 0 } else { angle };
    }

    pub(super) fn update_jumper(&mut self, slot: usize) {
        if self.ram[MODE] == mode::LOST_LIFE {
            // It cannot lose together with the player.
            if self.ram[OBJ_POSE + slot] >= DEFEATED {
                self.ram[OBJ_POSE + slot] = self.ram[OBJ_DELAY + slot];
                self.ram[HEALTH + slot] = self.ram[OBJ_TIMER + slot];
            }
            self.ram[ATTACKER] = 0;
        } else if self.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.defeat_boss();
        }
        let r = &mut self.ram;
        r[OBJ_TIMER + slot] = r[HEALTH + slot];
        if r[REST] != 0 {
            r[REST] -= 1;
            if r[REST] == 0 {
                r[COLLISION_FLAGS + slot] |= TOUCH;
                if r[JUMPS] >= 5 || r[BOSS_WORK] >= 4 {
                    self.hurry_jumper();
                }
                self.show_jumper(slot);
            }
            return;
        }
        let (pose, frame) = (r[OBJ_POSE + slot] & 3, r[OBJ_FRAME + slot]);
        match pose {
            2 => self.move_jumper(slot),
            3 if frame < 6 => {}
            0 | 1 if frame < 4 => {}
            _ => {
                let pose = self.next_jumper_pose(slot, (pose + 1) & 3);
                if pose == 0 {
                    // Gone. It cannot be hit until it returns.
                    let rest = self.lookup(tables::JUMPER_RESTS, self.ram[JUMPS]);
                    self.ram[COLLISION_FLAGS + slot] &= !TOUCH;
                    self.ram[REST] = rest;
                    self.ram[PRIORITY_SOUND] = 0x17;
                }
            }
        }
    }
    fn next_jumper_pose(&mut self, slot: usize, pose: u8) -> u8 {
        let kept = self.ram[OBJ_POSE + slot] & 4;
        self.ram[OBJ_FRAME + slot] = 0;
        self.ram[OBJ_POSE + slot] = pose | kept;
        self.ram[OBJ_DELAY + slot] = pose | kept;
        pose
    }
    fn hurry_jumper(&mut self) {
        let armed = u8::from(self.ram[BOSS_ACTIVE] >= 128);
        if self.ram[PACE] != self.lookup(tables::JUMPER_POSES, armed) {
            self.ram[PACE] = self.ram[PACE].wrapping_add(1);
        }
        for field in [BOSS_WORK, JUMPS, CURVE, STEPS] {
            self.ram[field] = 0;
        }
    }
    /// Aim at the quarter of the screen where the player is.
    fn show_jumper(&mut self, slot: usize) {
        let below = u8::from(self.ram[OBJ_YLO] >= 0x68);
        let right = u8::from(self.ram[OBJ_XLO] >= 0x70);
        let goal = below * 2 + right;
        let way = self.ram[CORNER].wrapping_mul(4).wrapping_add(goal);
        let pose = self.table(tables::JUMPER_POSES, u16::from(way) + 2);
        self.ram[OBJ_POSE + slot] = pose;
        self.ram[OBJ_DELAY + slot] = pose;
        self.ram[OBJ_FRAME + slot] = 0;
        self.ram[JUMPS] = self.ram[JUMPS].wrapping_add(1);
        self.ram[CORNER] = goal;
        self.ram[NEXT_CORNER] = self.lookup(tables::JUMPER_CORNERS, way);
    }
    /// Advance along a curve, several steps at a time.
    fn move_jumper(&mut self, slot: usize) {
        self.ram[STEPS] = self.ram[STEPS].wrapping_add(1);
        let pace = self.ram[PACE].wrapping_mul(2) + (self.ram[STEPS] & 1);
        let steps = self.lookup(tables::JUMPER_STEPS, pace);
        let way = self.ram[NEXT_CORNER];
        if way >= 128 {
            return self.stop_jumper(slot);
        }
        for (speed, curves, distances) in [
            (
                VELOCITY_X,
                tables::JUMPER_SPEED_X,
                tables::JUMPER_DISTANCE_X,
            ),
            (
                VELOCITY_Y,
                tables::JUMPER_SPEED_Y,
                tables::JUMPER_DISTANCE_Y,
            ),
        ] {
            let mut place = self.lookup(curves, way) | self.ram[CURVE];
            let mut distance = 0u8;
            for _ in 0..steps {
                distance = distance.wrapping_add(self.lookup(distances, place));
                place = self.lookup(tables::JUMPER_NEXT_PLACES, place);
            }
            self.ram[speed + slot] = distance;
            if speed == VELOCITY_Y {
                self.ram[CURVE] = place & 15;
            }
        }
        let (x, y) = (self.ram[OBJ_XLO + slot], self.ram[OBJ_YLO + slot]);
        if !(0x38..0xa9).contains(&x) || !(0x3e..0x93).contains(&y) {
            self.stop_jumper(slot);
        }
    }
    fn stop_jumper(&mut self, slot: usize) {
        let corner = self.ram[CORNER];
        self.ram[OBJ_XLO + slot] = self.lookup(tables::JUMPER_CORNER_PLACES, corner);
        self.ram[OBJ_YLO + slot] = self.table(tables::JUMPER_CORNER_PLACES, u16::from(corner) + 4);
        self.stop_object(slot);
        self.ram[OBJ_FRAME + slot] = 0;
        let pose = self.ram[OBJ_POSE + slot].wrapping_add(1);
        self.ram[OBJ_POSE + slot] = pose;
        self.ram[OBJ_DELAY + slot] = pose;
    }

    /// The bombs of the walker swing until they fall.
    pub(super) fn update_sinking_bomb(&mut self, slot: usize) {
        self.ram[VELOCITY_Y + slot] = 252;
        let time = match self.ram[OBJ_STATE + slot].wrapping_sub(1) {
            0 => 4,
            time => time,
        };
        self.ram[OBJ_STATE + slot] = time;
        self.animate_bomb(slot, time);
    }
    pub(super) fn update_bouncing_bomb(&mut self, slot: usize) {
        let time = self.ram[OBJ_STATE + slot].checked_sub(1).unwrap_or(15);
        self.ram[OBJ_STATE + slot] = time;
        self.animate_bomb(slot, time);
        if self.ram[OBJ_POSE + slot] == 3 {
            self.ram[VELOCITY_Y + slot] = 4;
            return;
        }
        let y = self.object_position(slot).1;
        let dy = self.data.entry(tables::BOUNCE_HEIGHTS, time.into());
        self.set_object_y(slot, y.wrapping_add(dy));
        self.ram[VELOCITY_Y + slot] = 0;
    }
    fn animate_bomb(&mut self, slot: usize, time: u8) {
        if time & 1 == 0 {
            let frame = self.ram[OBJ_FRAME + slot].wrapping_add(1) & 7;
            self.ram[OBJ_FRAME + slot] = frame;
            if frame == 0 {
                let pose = self.ram[OBJ_POSE + slot].wrapping_add(1);
                self.ram[OBJ_POSE + slot] = pose.min(3);
            }
        }
        let owner = usize::from(self.ram[OBJ_TIMER + slot]);
        if self.ram[OBJ_TYPE + owner] != WALKER {
            self.remove_object(slot);
        } else {
            self.ram[OBJ_XLO + slot] = self.ram[OBJ_XLO + owner].wrapping_add(16);
        }
    }

    /// Both parts have the same health, and the gun follows the flash.
    fn join_pair(&mut self, slot: usize) {
        let partner = usize::from(self.ram[PARTNER + slot]);
        let r = &mut self.ram;
        let health = r[HEALTH + slot].min(r[HEALTH + partner]);
        r[HEALTH + slot] = health;
        r[HEALTH + partner] = health;
        if r[OBJ_RENDER_FLAGS + slot] & 3 == 1 {
            r[OBJ_RENDER_FLAGS + partner] = r[OBJ_RENDER_FLAGS + slot] ^ 128;
        }
        if r[SPRITE_PASS] & 1 == 0 {
            self.shift_x(slot, 1);
        }
        self.ram[VELOCITY_X + slot] = 255;
    }
}

impl Machine {
    /// The upper part of the pair also fires in the second loop.
    pub(super) fn update_armed_half(&mut self, slot: usize) {
        let r = &mut self.hw.ram;
        if r[BOSS_ACTIVE] >= 128 && r[SPRITE_PASS] & 1 == 0 {
            r[OBJ_PHASE + slot] = r[OBJ_PHASE + slot].wrapping_sub(1);
            if r[OBJ_PHASE + slot] == 0 {
                r[OBJ_PHASE + slot] = 45;
                let _ = self.shoot(slot, |h, shot| {
                    let high = h.ram[OBJ_RENDER_FLAGS] >= 128;
                    h.place_on_screen(shot, slot, 0, if high { 8 } else { 40 });
                    h.ram[VELOCITY_X + shot] = 254;
                });
            }
        }
        self.update_half(slot);
    }
    /// One half of the pair. Both explode together.
    pub(super) fn update_half(&mut self, slot: usize) {
        /// Another explosion is still spreading over an earlier place.
        const FREE: u8 = 128;
        if self.hw.ram[OBJ_POSE + slot] < DEFEATED {
            return self.hw.join_pair(slot);
        }
        let h = &mut self.hw;
        h.ram[BOSS_WORK] = 128;
        h.ram[OBJ_DELAY + slot] = DEBRIS;
        h.ram[HEALTH + slot] = 5;
        let partner = usize::from(h.ram[PARTNER + slot]);
        h.place_debris(slot, 1);
        self.destroy(slot);
        let h = &mut self.hw;
        h.ram[PRIORITY_SOUND] = 15;
        h.ram[OBJ_TIMER + slot] = FREE;
        h.ram[OBJ_VARIANT + slot] = 0;
        for (field, value) in [
            (OBJ_STATE, 2),
            (OBJ_PHASE, 0),
            (OBJ_TYPE, DEBRIS),
            (OBJ_DELAY, DEBRIS),
            (HEALTH, 7),
            (OBJ_TIMER, FREE),
            (OBJ_VARIANT, 0),
        ] {
            h.ram[field + partner] = value;
        }
        if h.ram[SPAWN_X + 1] >= 128 {
            let low = h.ram[OBJ_YLO + partner] >= 0xb0;
            h.place_debris(partner, low.into());
        }
    }

    pub(super) fn update_walker(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[MODE] == mode::LOST_LIFE {
            h.ram[ATTACKER] = 0;
        } else if h.ram[OBJ_POSE + slot] >= DEFEATED {
            h.ram[OBJ_DELAY + slot] = DEBRIS;
            h.ram[HEALTH + slot] = 5;
            h.place_debris(slot, 3);
            self.destroy(slot);
            self.hw.ram[OBJ_VARIANT + slot] = 0;
            return;
        }
        const LEFT: u8 = 255;
        const RIGHT: u8 = 1;
        let time = h.ram[OBJ_TIMER + slot].wrapping_sub(1);
        h.ram[OBJ_TIMER + slot] = time;
        if time == 0 {
            // It pauses in every second step.
            let step = match h.ram[OBJ_STATE + slot].wrapping_add(1) {
                10.. => 0,
                step => step,
            };
            h.ram[OBJ_STATE + slot] = step;
            h.ram[OBJ_TIMER + slot] = h.lookup(tables::WALKER_STEP_TIMES, step);
            let middle = h.object_position(slot).0.wrapping_add(8);
            h.ram[VELOCITY_X + slot] = if step & 1 != 0 {
                0
            } else if middle >= 0x8000 || middle < h.object_position(0).0 {
                RIGHT
            } else {
                LEFT
            };
        } else {
            match h.ram[OBJ_XLO + slot] {
                0xd8.. => h.ram[VELOCITY_X + slot] = LEFT,
                0..2 => h.ram[VELOCITY_X + slot] = RIGHT,
                _ => {}
            }
        }
        let time = h.ram[OBJ_DELAY + slot].wrapping_sub(1);
        h.ram[OBJ_DELAY + slot] = time;
        if time == 8 {
            h.ram[OBJ_POSE + slot] = 1;
            h.ram[OBJ_FRAME + slot] = 0;
        } else if time == 0 {
            let number = match h.ram[OBJ_PHASE + slot].wrapping_add(1) {
                4.. => 0,
                number => number,
            };
            h.ram[OBJ_PHASE + slot] = number;
            h.ram[OBJ_DELAY + slot] = h.lookup(tables::WALKER_ATTACK_TIMES, number);
            h.ram[OBJ_POSE + slot] = 0;
            self.drop_bomb(slot);
        }
    }
    fn drop_bomb(&mut self, slot: usize) {
        let bomb = self.release(slot, |h, bomb| {
            h.ram[OBJ_TIMER + bomb] = slot as u8;
            h.ram[OBJ_XLO + bomb] = h.ram[OBJ_XLO + slot].wrapping_add(16);
            let (kind, state, dy) = if h.ram[OBJ_RENDER_FLAGS + slot] >= 128 {
                (SINKING, 4, 248)
            } else {
                h.ram[OBJ_YHI + bomb] = 255;
                (BOUNCING, 0, 232)
            };
            h.ram[OBJ_TYPE + bomb] = kind;
            h.ram[OBJ_STATE + bomb] = state;
            h.ram[OBJ_YLO + bomb] = h.ram[OBJ_YLO + slot].wrapping_add(dy);
            h.ram[ANIMATING + bomb] = 0;
        });
        if bomb.is_ok() {
            self.hw.ram[PRIORITY_SOUND] = 0x16;
        }
    }

    /// A ball that bounces off the edges of the screen.
    pub(super) fn update_bouncer(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            h.defeat_boss();
            return self.destroy(slot);
        }
        let mut shape = None;
        if h.ram[OBJ_POSE + slot] != 0 && h.ram[OBJ_FRAME + slot] >= 4 {
            shape = Some(0);
        }
        let r = &mut h.ram;
        if !(0x10..0xd0).contains(&r[OBJ_XLO + slot]) {
            r[VELOCITY_X + slot] = r[VELOCITY_X + slot].wrapping_neg();
            r[PRIORITY_SOUND] = 0x18;
            shape = Some(1);
        }
        if !(0x40..0x90).contains(&r[OBJ_YLO + slot]) {
            r[VELOCITY_Y + slot] = r[VELOCITY_Y + slot].wrapping_neg();
            shape = Some(1);
        }
        if let Some(pose) = shape {
            r[OBJ_POSE + slot] = pose;
            r[OBJ_FRAME + slot] = 0;
        }
    }

    /// One of three riders that follow the same paths.
    pub(super) fn update_rider(&mut self, slot: usize) {
        const END: u8 = 128;
        const WRECK: u8 = 0x3f;
        let h = &mut self.hw;
        h.follow_path(slot);
        if h.ram[VELOCITY_X + slot] == END {
            let path = h.ram[OBJ_STATE + slot].wrapping_add(1);
            h.ram[OBJ_STATE + slot] = if path == 25 { 21 } else { path };
            h.ram[OBJ_PHASE + slot] = 0;
            h.follow_path(slot);
        }
        let (pose, frame) = (h.ram[OBJ_POSE + slot], h.ram[OBJ_FRAME + slot]);
        match pose {
            DEFEATED.. => {
                h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
                if h.ram[BOSS_WORK] == 3 {
                    h.defeat_boss();
                    h.ram[PALETTE_BUFFER + 16..=PALETTE_BUFFER + 18].fill(15);
                }
                self.destroy(slot);
            }
            0 => {
                // Closed until the time is over, which has two bytes.
                let r = &mut h.ram;
                let (low, borrow) = r[OBJ_DELAY + slot].overflowing_sub(1);
                r[OBJ_DELAY + slot] = low;
                if !borrow {
                    return;
                }
                r[OBJ_TIMER + slot] = r[OBJ_TIMER + slot].wrapping_sub(1);
                if r[OBJ_TIMER + slot] < 128 {
                    return;
                }
                if frame & 3 != 0 {
                    r[OBJ_DELAY + slot] = 0;
                    r[OBJ_TIMER + slot] = 0;
                } else {
                    r[OBJ_POSE + slot] = if frame & 4 == 0 { 1 } else { 2 };
                    r[OBJ_FRAME + slot] = 0;
                }
            }
            3 => {
                let r = &mut h.ram;
                if r[HEALTH + slot] == r[PREVIOUS_HEALTH + slot] {
                    return;
                }
                r[PREVIOUS_HEALTH + slot] = r[HEALTH + slot];
                r[COLLISION_FLAGS + slot] |= TOUCH;
                // The time until it opens again.
                r[OBJ_TIMER + slot] = 1;
                r[OBJ_DELAY + slot] = 104;
                r[OBJ_POSE + slot] = if frame & 4 == 0 { 4 } else { 5 };
                r[OBJ_FRAME + slot] = frame & 3;
                if r[HEALTH + slot] == 0 {
                    r[OBJ_TYPE + slot] = WRECK;
                }
            }
            _ if frame == 7 => {
                h.ram[OBJ_POSE + slot] = h.lookup(tables::RIDER_POSES, pose);
                h.ram[OBJ_FRAME + slot] = h.lookup(tables::RIDER_FRAMES, pose);
                if pose < 3 {
                    h.ram[COLLISION_FLAGS + slot] &= !TOUCH;
                }
            }
            _ => {}
        }
    }
}
