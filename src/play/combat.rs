//! Resolve one overlap. A deflected projectile leaves the remaining player
//! slots eligible to hit the same enemy during this frame.
use super::cheats::Cheat;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::{at, tables},
};

const ARMORED: u8 = 1;
const TOUCH: u8 = 2;
const PASS_THROUGH: u8 = 4;

#[derive(Debug, PartialEq)]
pub(super) enum Hit {
    Continue,
    Stop,
    Pickup,
}

fn flash(r: &mut [u8], slot: usize) {
    r[OBJ_RENDER_FLAGS + slot] = (r[OBJ_RENDER_FLAGS + slot] & 0xf0) | 1;
}

fn defeat(r: &mut [u8], slot: usize) {
    r[OBJ_POSE + slot] = 128;
    r[OBJ_STATE + slot] = 1;
    for base in [OBJ_PHASE, OBJ_DELAY, VELOCITY_X, VELOCITY_Y, JUMP_TIME] {
        r[base + slot] = 0;
    }
}

fn damage(r: &mut [u8], enemy: usize, slam: bool) {
    if slam || r[PRIORITY_SOUND] == 0 || r[PRIORITY_SOUND] >= 128 {
        r[PRIORITY_SOUND] = 13;
    }
    let amount = if slam {
        4
    } else if r[WEAPON] >= 128 {
        2
    } else {
        1
    };
    // Health zero is the final live state. Underflow starts the death pose.
    r[HEALTH + enemy] = r[HEALTH + enemy].wrapping_sub(amount);
    if r[HEALTH + enemy] >= 128 {
        if !slam {
            r[PRIORITY_SOUND] = 14;
        }
        defeat(r, enemy);
    }
    r[OBJ_FLASH_COUNTER + enemy] = 6;
}

fn weapon_hit(r: &mut [u8], enemy: usize, slot: usize) -> Hit {
    let armored = r[COLLISION_FLAGS + enemy] & ARMORED != 0;
    let recovering = r[OBJ_FLASH_COUNTER + enemy] >= 2;
    if slot == 1 {
        if armored || recovering {
            return Hit::Continue;
        }
        flash(r, enemy);
    } else {
        if r[COLLISION_FLAGS + enemy] & PASS_THROUGH != 0 {
            return Hit::Continue;
        }
        if armored {
            if r[OBJ_TYPE + slot] != 0x83 {
                r[VELOCITY_X + slot] = 0;
                r[VELOCITY_Y + slot] = 0;
                r[OBJ_STATE + slot] = 0x84;
            }
            return Hit::Continue;
        }
        r[OBJ_ACTIVE + slot] = 0;
        r[OBJ_XHI + slot] = 128;
        if recovering {
            return Hit::Stop;
        }
    }
    damage(r, enemy, false);
    Hit::Stop
}

fn player_hit(r: &mut [u8], enemy: usize, properties: u8) -> Hit {
    let armored = r[COLLISION_FLAGS + enemy] & ARMORED != 0;
    let fatal = properties >= 128;
    if r[OBJ_PHASE] >= 128 {
        if !armored && r[OBJ_FLASH_COUNTER + enemy] < 2 {
            flash(r, enemy);
            damage(r, enemy, true);
            return Hit::Stop;
        }
        if !fatal {
            return Hit::Stop;
        }
    } else if r[OBJ_DELAY] >= 128 {
        return Hit::Continue;
    } else if r[OBJ_TIMER] >= 128 {
        flash(r, 0);
        return Hit::Stop;
    }

    r[ATTACKER] = enemy as u8;
    if r[HEALTH] != 0 && !fatal {
        r[OBJ_DELAY] = 128;
        r[OBJ_ACTIVE] = 128;
        r[SLOT_ZERO_MASK] = 0;
        if !armored && properties == 0 {
            defeat(r, enemy);
            r[HEALTH + enemy] = 255;
            flash(r, enemy);
        }
        r.copy_within(MODE..HANDLER_PTR, SAVED_MODE);
        r[SOUND_COMMAND] = 0;
        if properties & 64 != 0 {
            r[ATTACKER] = 3;
        }
    } else {
        r[HEALTH] = 0;
    }
    r[MODE] = mode::LOST_LIFE;
    r[SUBMODE] = 0;
    r[NMI_COUNT] = 0;
    r[PRIORITY_SOUND] = 8;
    Hit::Stop
}

impl Hardware {
    pub(super) fn resolve_hit(&mut self, enemy: usize, slot: usize) -> Hit {
        if slot != 0 {
            return weapon_hit(&mut self.ram, enemy, slot);
        }
        if self.ram[COLLISION_FLAGS + enemy] & TOUCH == 0 {
            return Hit::Continue;
        }
        let kind = self.ram[OBJ_TYPE + enemy];
        if matches!(kind, 0x24 | 0x68) {
            return Hit::Pickup;
        }
        // Gravity attacks still land, since the player is the one hitting.
        let slamming = self.ram[OBJ_PHASE] >= 128
            && self.ram[COLLISION_FLAGS + enemy] & ARMORED == 0
            && self.ram[OBJ_FLASH_COUNTER + enemy] < 2;
        if self.cheating(Cheat::Invincible) && !slamming {
            return Hit::Continue;
        }
        let properties = self.table(tables::OBJECT_PROPERTIES, kind.into());
        player_hit(&mut self.ram, enemy, properties)
    }
}

impl Machine {
    pub(super) fn collect_pickup(&mut self, slot: usize) -> Result<(), String> {
        let r = &mut self.hw.ram;
        r[OBJ_ACTIVE + slot] = 0;
        r[OBJ_XHI + slot] = 128;
        r[DIGIT_SCRATCH..VERTICAL_WRAP].fill(0);
        r[DIGIT_SCRATCH + 3] = 1;
        self.add_score(SCORE_DIGITS);
        self.add_score(SECOND_SCORE);
        let r = &self.hw.ram;
        let item = (r[OBJ_POSE + slot] & 1) * 8 + r[OBJ_FRAME + slot];
        let handler = self.hw.data.entry(tables::PICKUP_EFFECTS, item.into());
        self.hw.put_ptr(HANDLER_PTR, handler);
        self.reg.x = slot as u8;
        self.reg.y = item * 2;
        self.reg.a = self.reg.nz((handler >> 8) as u8);
        self.call(handler, at::COMMON_E799)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn armor_stops_a_shot_without_ending_the_scan() {
        let mut r = [0; RAM_SIZE];
        r[COLLISION_FLAGS + 4] = ARMORED;
        r[VELOCITY_X + 2] = 12;
        assert_eq!(weapon_hit(&mut r, 4, 2), Hit::Continue);
        assert_eq!(r[VELOCITY_X + 2], 0);
        assert_eq!(r[OBJ_STATE + 2], 0x84);
        assert_eq!(r[OBJ_FLASH_COUNTER + 4], 0);
    }
    #[test]
    fn zero_health_survives_until_the_next_hit() {
        let mut r = [0; RAM_SIZE];
        r[HEALTH + 4] = 1;
        weapon_hit(&mut r, 4, 3);
        assert_eq!(r[HEALTH + 4], 0);
        assert_eq!(r[OBJ_POSE + 4], 0);
        weapon_hit(&mut r, 4, 2);
        assert_eq!(r[HEALTH + 4], 0);
        r[OBJ_FLASH_COUNTER + 4] = 1;
        weapon_hit(&mut r, 4, 2);
        assert_eq!(r[OBJ_POSE + 4], 128);
        assert_eq!(r[PRIORITY_SOUND], 14);
    }
    #[test]
    fn gravity_attack_has_priority_over_contact_damage() {
        let mut r = [0; RAM_SIZE];
        r[OBJ_PHASE] = 128;
        r[HEALTH + 4] = 4;
        assert_eq!(player_hit(&mut r, 4, 0), Hit::Stop);
        assert_eq!(r[HEALTH + 4], 0);
        assert_eq!(r[MODE], mode::PLAY);
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn invincibility_keeps_items_and_attacks() {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        let mut h = Machine::load(&rom).unwrap().hw;
        h.ram[MODE] = mode::PLAY;
        h.ram[COLLISION_FLAGS + 4] = TOUCH;
        h.ram[HEALTH + 4] = 9;
        h.cheats.toggle(Cheat::Invincible);
        assert_eq!(h.resolve_hit(4, 0), Hit::Continue);
        assert_eq!(h.ram[MODE], mode::PLAY);
        h.ram[OBJ_PHASE] = 128;
        assert_eq!(h.resolve_hit(4, 0), Hit::Stop);
        assert_eq!(h.ram[HEALTH + 4], 5);
        assert_eq!(h.ram[MODE], mode::PLAY);
        h.ram[OBJ_PHASE] = 0;
        h.ram[OBJ_TYPE + 4] = 0x24;
        assert_eq!(h.resolve_hit(4, 0), Hit::Pickup);
        h.ram[OBJ_TYPE + 4] = 0;
        h.cheats.toggle(Cheat::Invincible);
        assert_eq!(h.resolve_hit(4, 0), Hit::Stop);
        assert_eq!(h.ram[MODE], mode::LOST_LIFE);
    }
}
