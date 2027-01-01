//! A password is ten digits of five bits: the stage, the score, the lives and
//! the equipment, two check digits and a key that disguises the others.
use super::screens::ENTER_PASSWORD;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

const CHECKS: [usize; 2] = [PASSWORD, PASSWORD + 4];
const KEY: usize = PASSWORD + 9;
const FIVE_BITS: u8 = 31;
const BLANK: u8 = 0xd2;
/// The places of the parts of the score, from the lowest five bits up.
const SCORE: [usize; 4] = [PASSWORD + 8, PASSWORD + 6, PASSWORD + 1, PASSWORD + 2];
const STAGE: usize = PASSWORD + 3;
/// The higher bits of the lives.
const LIFE_BITS: usize = PASSWORD + 5;
/// The weapon, two bits of the lives, the shield and the gravity attack.
const EQUIPMENT: usize = PASSWORD + 7;

fn flag(bit: u8) -> u8 {
    if bit != 0 { 128 } else { 0 }
}

impl Hardware {
    fn checks(&self) -> [u8; 2] {
        let sum = |digits: &[usize]| {
            let digits = digits.iter().map(|digit| self.ram[PASSWORD + digit]);
            digits.fold(0u8, u8::wrapping_add) & FIVE_BITS
        };
        [sum(&[9, 5, 8, 1]), sum(&[2, 6, 3, 7, 9])]
    }
    /// Whether the password in memory is a right one, as after a game.
    fn password_valid(&mut self) -> bool {
        let checks = self.checks();
        self.ram[PASSWORD_CHECK..PASSWORD_CHECK + 2].copy_from_slice(&checks);
        checks == CHECKS.map(|place| self.ram[place])
    }
    /// What the key adds to each digit but itself.
    fn disguise(&self, digit: usize) -> u8 {
        let first = self.lookup(tables::PASSWORD_KEY_STARTS, self.ram[KEY] & 7);
        self.lookup(
            tables::PASSWORD_KEY_VALUES,
            first.wrapping_add(8 - digit as u8),
        )
    }
    fn show_password(&mut self) {
        for i in 0..9 {
            let digit = self.ram[PASSWORD + i].wrapping_add(self.disguise(i));
            self.ram[COLLISION_GRID + i] = digit & FIVE_BITS;
        }
        self.ram[COLLISION_GRID + 9] = self.ram[KEY] & FIVE_BITS;
    }
    /// Make the password that leads to the current stage.
    pub(super) fn make_password(&mut self) {
        self.ram[PASSWORD..PASSWORD + 16].fill(0);
        let digits = self.ram[SCORE_DIGITS..SCORE_DIGITS + 6].iter().rev();
        let mut score = digits.fold(0u32, |sum, &digit| sum * 10 + u32::from(digit));
        for place in SCORE {
            self.ram[place] = score as u8 & FIVE_BITS;
            score >>= 5;
        }
        let r = &self.ram;
        let (lives, armor) = (r[LIVES], r[HEALTH] >> 7);
        let equipment =
            r[WEAPON] >> 7 << 4 | (lives & 3) << 2 | r[SHIELD] >> 7 << 1 | r[GRAVITY_ATTACK] >> 7;
        let stage = self.lookup(tables::PASSWORD_STAGE_CODES, r[LEVEL]) & 15;
        self.ram[LIFE_BITS] = lives >> 2 & FIVE_BITS;
        self.ram[EQUIPMENT] = equipment;
        self.ram[STAGE] = stage << 1 | armor;
        self.ram[KEY] = self.ram[RANDOM_SEED] & FIVE_BITS;
        for (place, check) in CHECKS.into_iter().zip(self.checks()) {
            self.ram[place] = check;
        }
        self.show_password();
    }
    /// Start with the password that was entered, unless it is wrong.
    fn accept_password(&mut self) {
        let disguise: [u8; 9] = std::array::from_fn(|i| self.disguise(i));
        for (i, disguise) in disguise.into_iter().enumerate() {
            let digit = self.ram[COLLISION_GRID + i] | 0x20;
            self.ram[PASSWORD + i] = digit.wrapping_sub(disguise) & FIVE_BITS;
        }
        self.ram[KEY] = self.ram[COLLISION_GRID + 9] & FIVE_BITS;
        self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
        if self.checks() != CHECKS.map(|place| self.ram[place]) {
            return;
        }
        let equipment = self.ram[EQUIPMENT];
        let stage = self.ram[STAGE];
        let score = SCORE.iter().rev();
        let mut score = score.fold(0, |sum, &place| sum << 5 | u32::from(self.ram[place]));
        for (place, value) in [
            (SUBMODE, self.ram[SUBMODE].wrapping_add(1)),
            (WEAPON, flag(equipment & 16)),
            (SHIELD, flag(equipment & 2)),
            (GRAVITY_ATTACK, flag(equipment & 1)),
            (LIVES, self.ram[LIFE_BITS] << 2 | equipment >> 2 & 3),
            (HEALTH, flag(stage & 1)),
            (LEVEL, self.lookup(tables::PASSWORD_LEVELS, stage >> 1)),
        ] {
            self.ram[place] = value;
        }
        for (i, place) in [1, 10, 100, 1000, 10000, 100_000]
            .into_iter()
            .enumerate()
            .rev()
        {
            self.ram[SCORE_DIGITS + i] = (score / place) as u8;
            score %= place;
        }
    }

    /// Prepare the password screen. It starts with the last right password.
    pub(super) fn start_password(&mut self) {
        self.ram[HUD_HIDDEN] = 128;
        self.ram[SKIP_SPRITE_BUILD] = 128;
        self.show_password();
        if !self.password_valid() {
            self.ram[COLLISION_GRID..COLLISION_GRID + 10].fill(BLANK);
            self.ram[COLLISION_GRID] = 10;
        }
        self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
        self.ram[PASSWORD_KEY..PASSWORD_KEY + 16].fill(0);
        self.ram[PASSWORD_CURSOR_TILES..PASSWORD_CURSOR_TILES + 3]
            .copy_from_slice(&[0x31, 0x39, 0x3b]);
        self.select_character();
        self.show_screen(ENTER_PASSWORD);
    }
    pub(super) fn enter_password(&mut self) {
        if self.password_input() {
            self.hide_cursor();
            self.ram[PASSWORD_INTRO_STEP] = 0;
            self.accept_password();
        }
    }
    pub(super) fn leave_password(&mut self) {
        self.ram[MODE] = mode::INTRO;
        self.ram[SUBMODE] = 0;
        self.leave_through_fade();
    }
    /// A and B together choose Continue on the title if there is a password.
    pub(super) fn suggest_password(&mut self) {
        if self.password_valid() {
            self.ram[PAD1] |= button::DOWN;
        }
    }
}

impl Machine {
    /// Shake the digits of a wrong password, and then let the player edit it.
    pub(super) fn reject_password(&mut self) {
        self.hw.ram[PALETTE_BUFFER + 29..=PALETTE_BUFFER + 30].fill(15);
        self.send_palette();
        self.hw.password_intro();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires local US cartridge"]
    fn passwords_restore_the_game() {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        let mut h = Machine::load(&rom).unwrap().hw;
        for (key, lives) in [(0, 2), (7, 99), (200, 31)] {
            let kept = [
                (LIVES, lives),
                (WEAPON, 128),
                (SHIELD, 0),
                (GRAVITY_ATTACK, 128),
                (HEALTH, 128),
                (LEVEL, 0),
            ];
            for (place, value) in kept {
                h.ram[place] = value;
            }
            h.ram[RANDOM_SEED] = key;
            h.ram[SCORE_DIGITS..SCORE_DIGITS + 6].copy_from_slice(&[0, 5, 9, 1, 7, 3]);
            h.make_password();
            assert!(h.password_valid());
            for (place, _) in kept {
                h.ram[place] = 1;
            }
            h.ram[SCORE_DIGITS..SCORE_DIGITS + 6].fill(0);
            h.ram[SUBMODE] = 0;
            h.accept_password();
            assert_eq!(h.ram[SUBMODE], 2);
            assert_eq!(h.ram[SCORE_DIGITS..SCORE_DIGITS + 6], [0, 5, 9, 1, 7, 3]);
            for (place, value) in kept {
                assert_eq!(h.ram[place], value, "{place:#x}");
            }
            h.ram[COLLISION_GRID + 2] ^= 1;
            h.ram[SUBMODE] = 0;
            h.accept_password();
            assert_eq!(h.ram[SUBMODE], 1);
        }
    }
}
