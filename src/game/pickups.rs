//! What the items do when the player collects them.
use crate::machine::Hardware;
use crate::ram::*;

pub(super) const EQUIPPED: u8 = 10;
const COLLECTED: u8 = 11;

/// Collecting equipment also ends a pose that only the old equipment has.
fn equipped(r: &mut [u8]) {
    if r[OBJ_POSE] == 5 {
        r[OBJ_POSE] = 4;
    } else {
        r[PRIORITY_SOUND] = EQUIPPED;
    }
}
fn add_time(r: &mut [u8]) {
    r[TIMER_DIGITS + 1] += 2;
    if r[TIMER_DIGITS + 1] >= 10 {
        r[TIMER_DIGITS + 1] -= 10;
        r[TIMER_DIGITS + 2] += 1;
    }
    r[TIMER_DIGITS + 2] += 1;
    if r[TIMER_DIGITS + 2] >= 10 {
        r[TIMER_DIGITS..=TIMER_DIGITS + 2].fill(9);
    }
}
fn destroy_enemies(r: &mut [u8]) {
    for slot in 4..OBJECT_SLOTS {
        if r[OBJ_ACTIVE + slot] >= 128 && r[COLLISION_FLAGS + slot] & 1 == 0 {
            r[OBJ_POSE + slot] = 128;
            r[OBJ_STATE + slot] = 1;
            for field in [OBJ_PHASE, OBJ_DELAY, VELOCITY_X, VELOCITY_Y] {
                r[field + slot] = 0;
            }
        }
    }
}

impl Hardware {
    /// Equipment replaces the previous one, except that a boss rush collects it.
    pub(super) fn use_pickup(&mut self, item: u8) {
        const KEPT: [usize; 5] = [WEAPON, GRAVITY_ATTACK, SHIELD, OBJ_XHI + 1, OBJ_ACTIVE + 1];
        let before = KEPT.map(|a| self.ram[a]);
        self.replace_pickup(item);
        if !self.extra.rush {
            return;
        }
        self.extra.run.add_item(item);
        let shielded = before[2] >= 128;
        for (i, (a, old)) in KEPT.into_iter().zip(before).enumerate() {
            if i < 3 && old >= 128 || i >= 3 && shielded {
                self.ram[a] = old;
            }
        }
    }
    fn replace_pickup(&mut self, item: u8) {
        let r = &mut self.ram;
        match item {
            0x00 => {
                r[WEAPON] = 128;
                r[SHIELD] = 0;
                r[GRAVITY_ATTACK] = 0;
                r[OBJ_XHI + 1] = 128;
                r[OBJ_ACTIVE + 1] = 0;
                equipped(r);
            }
            0x01 => {
                r[SHIELD] = 128;
                r[SHIELD_DIRECTION] = r[FACING];
                r[SHIELD_TURN_DELAY] = 2;
                r[GRAVITY_ATTACK] = 0;
                r[WEAPON] = 0;
                equipped(r);
            }
            0x02 => {
                r[GRAVITY_ATTACK] = 128;
                r[SHIELD] = 0;
                r[WEAPON] = 0;
                r[OBJ_XHI + 1] = 128;
                r[OBJ_ACTIVE + 1] = 0;
                r[PRIORITY_SOUND] = EQUIPPED;
            }
            0x03 => {
                add_time(r);
                r[PRIORITY_SOUND] = COLLECTED;
            }
            0x04 => {
                // 4000 points. The digits share their place with speeds.
                let speed = r[TARGET_DX];
                r[DIGIT_SCRATCH..DIGIT_SCRATCH + 6].fill(0);
                r[DIGIT_SCRATCH + 3] = 4;
                self.add_score(SCORE_DIGITS);
                self.add_score(SECOND_SCORE);
                let r = &mut self.ram;
                r[TARGET_DX] = speed;
                r[PRIORITY_SOUND] = COLLECTED;
            }
            0x05 => {
                r[LIVES] = r[LIVES].wrapping_add(1).min(100);
                r[PRIORITY_SOUND] = 12;
            }
            0x06 => {
                // Three seconds without damage.
                r[OBJ_DELAY] = 128;
                r[OBJ_ACTIVE] = 128;
                r[SLOT_ZERO_MASK] = 0;
                r[BLINK_TIME] = 180;
                r[PRIORITY_SOUND] = COLLECTED;
            }
            0x07 => {
                // The time counts up to zero.
                r[FREEZE] = 128;
                r[FREEZE_TIME..=FREEZE_TIME + 1].copy_from_slice(&(-600i16).to_le_bytes());
                r[PRIORITY_SOUND] = EQUIPPED;
            }
            0x08 => {
                destroy_enemies(r);
                r[PRIORITY_SOUND] = COLLECTED;
            }
            0x09 => {
                // The armored robot is a kind of its own.
                r[HEALTH] = 128;
                r[OBJ_TYPE] = 0x30;
                r[PRIORITY_SOUND] = EQUIPPED;
            }
            _ => {}
        }
    }
}
