//! Optional cheats, switched from the port menu. They act only on normal
//! gameplay: recorded demos need the original rules to play back correctly.
use crate::machine::Hardware;
use crate::ram::*;

const ARMORED_KIND: u8 = 0x30;
/// Power beam, shield, gravity attack and armor.
const POWERS: [usize; 4] = [WEAPON, SHIELD, GRAVITY_ATTACK, HEALTH];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cheat {
    Invincible,
    FullPower,
    Lives,
    StopTimer,
}

#[derive(Default)]
pub struct Cheats {
    on: [bool; 4],
    /// The player's own power-ups, kept while full power replaces them.
    earned: Option<[u8; 4]>,
}

impl Cheats {
    pub fn is_on(&self, cheat: Cheat) -> bool {
        self.on[cheat as usize]
    }
    pub fn bits(&self) -> u8 {
        (0..4).map(|i| u8::from(self.on[i]) << i).sum()
    }
    pub fn set_bits(&mut self, bits: u8) {
        self.on = std::array::from_fn(|i| bits >> i & 1 != 0);
    }
    pub fn toggle(&mut self, cheat: Cheat) {
        self.on[cheat as usize] ^= true;
    }
}

impl Hardware {
    pub(super) fn cheating(&self, cheat: Cheat) -> bool {
        self.cheats.is_on(cheat) && self.ram[MODE] == 0
    }
    pub(super) fn apply_cheats(&mut self) {
        if self.ram[MODE] != 0 {
            return;
        }
        if self.cheating(Cheat::Lives) {
            self.ram[LIVES] = self.ram[LIVES].max(2);
        }
        let r = &mut self.ram;
        if self.cheats.is_on(Cheat::FullPower) {
            self.cheats
                .earned
                .get_or_insert_with(|| POWERS.map(|a| r[a]));
            if r[SHIELD] < 128 {
                // A shield pickup starts from the direction the player faces.
                r[SHIELD_DIRECTION] = r[FACING];
                r[SHIELD_TURN_DELAY] = 2;
            }
            // Pickups allow one weapon at a time. The game accepts them all.
            for a in POWERS {
                r[a] = 128;
            }
            if r[OBJ_TYPE] == 0 {
                r[OBJ_TYPE] = ARMORED_KIND;
            }
        } else if let Some(earned) = self.cheats.earned.take() {
            for (a, v) in POWERS.into_iter().zip(earned) {
                r[a] = v;
            }
            if r[SHIELD] < 128 {
                r[OBJ_XHI + 1] = 128;
                r[OBJ_ACTIVE + 1] = 0;
            }
            if earned[3] == 0 && r[OBJ_TYPE] == ARMORED_KIND {
                r[OBJ_TYPE] = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Machine;

    /// Long runs with every cheat on reach power-up combinations that the
    /// cartridge never allows, so this also looks for missing routines.
    fn marathon(seed: u32) {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        let mut game = Machine::load(&rom).unwrap();
        for cheat in [
            Cheat::Invincible,
            Cheat::FullPower,
            Cheat::Lives,
            Cheat::StopTimer,
        ] {
            game.hw.cheats.toggle(cheat);
        }
        let mut samples = [0.; 800];
        let mut played = 0;
        let mut timer = None;
        let mut complete = true;
        for f in 1..=20_000u32 {
            let pad = match f {
                30 | 250 => 8,
                ..=500 => 0,
                _ => {
                    let roll = (f / 16).wrapping_mul(seed) >> 9;
                    130 | (roll & 49) as u8
                }
            };
            game.frame(pad).unwrap_or_else(|e| panic!("frame {f}: {e}"));
            game.hw.mix(48000, &mut samples);
            let r = &game.hw.ram;
            if r[MODE] == 0 && f > 500 {
                played += 1;
                // Pickups drop the other weapons, and terrain hazards break the
                // armor. Both come back on the next gameplay frame.
                let powers = POWERS.map(|a| r[a]);
                if powers != [128; 4] {
                    assert!(complete, "frame {f} stayed at {powers:?}");
                }
                complete = powers == [128; 4];
                assert!(r[LIVES] >= 2);
                let now = [r[TIMER_DIGITS], r[TIMER_DIGITS + 1], r[TIMER_DIGITS + 2]];
                if played > 1 && r[STAGE_EXIT] == 0 && timer.is_some() {
                    assert_eq!(timer, Some(now), "frame {f}");
                }
                timer = Some(now);
            } else {
                timer = None;
            }
        }
        println!(
            "seed {seed}: {played} gameplay frames, stage {}",
            game.hw.ram[LEVEL]
        );
        assert!(played > 1000);
    }
    macro_rules! marathons {
        ($($name:ident: $seed:expr,)*) => {$(
            #[test]
            #[ignore = "requires local US cartridge"]
            fn $name() {
                marathon($seed);
            }
        )*};
    }
    marathons! {
        every_cheat_a: 2345999,
        every_cheat_b: 7919,
        every_cheat_c: 104729,
        every_cheat_d: 611953,
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn full_power_returns_the_earned_loadout() {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        let mut h = Machine::load(&rom).unwrap().hw;
        h.ram[MODE] = mode::TITLE;
        h.ram[SHIELD] = 128;
        h.cheats.toggle(Cheat::FullPower);
        h.apply_cheats();
        assert_eq!(POWERS.map(|a| h.ram[a]), [0, 128, 0, 0], "demo");
        h.ram[MODE] = mode::PLAY;
        h.apply_cheats();
        assert_eq!(POWERS.map(|a| h.ram[a]), [128; 4]);
        assert_eq!(h.ram[OBJ_TYPE], ARMORED_KIND);
        h.cheats.toggle(Cheat::FullPower);
        h.apply_cheats();
        assert_eq!(POWERS.map(|a| h.ram[a]), [0, 128, 0, 0]);
        assert_eq!(h.ram[OBJ_TYPE], 0);
    }
}
