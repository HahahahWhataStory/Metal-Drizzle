//! After a boss: explosions, the robot leaves, and the remaining time turns
//! into score.
use super::lost_life::BLANK;
use super::screens::{BONUS, SHOW_PASSWORD};
use super::stage_start::Gameplay;
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

/// Later stages continue without a bonus and a password.
const LAST_STAGES: u8 = 0x13;
/// Points for the time that is left: minutes, tens of seconds and seconds.
const TIME_POINTS: [(usize, u32); 3] = [
    (TIME_BONUS + 2, 5000),
    (TIME_BONUS + 1, 500),
    (TIME_BONUS, 50),
];
/// The robot in the ending flies to this place, and the picture follows.
const FLIGHT: usize = BOSS_WORK + 7;
const ROBOT: usize = 23;
const DIGITS: u8 = 0xe0;

/// Steps of [`mode::STAGE_CLEAR`]. The first two come in three groups.
pub(super) mod step {
    pub const EXPLODE: u8 = 0;
    pub const EXPLODE_LAST: u8 = 3;
    pub const START_ENDING: u8 = 6;
    pub const SHOW_BONUS: u8 = 0x0b;
    pub const EXPLODE_PATH: u8 = 0x0e;
    pub const RETURN: u8 = 0x11;
    pub const WAIT: u8 = 0x12;
}

/// What happens while the player can still move after the fight.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Clearing {
    /// The colors of the boss disappear between the explosions.
    Explode,
    Settle,
    /// The stage fades, and then the bonus is counted.
    ShowBonus,
    /// It fades and the next stage follows, in the last ones without a bonus.
    Leave,
    /// The next stage follows on a path without a break.
    Continue,
}

impl Hardware {
    /// Start the explosions of a boss. Each boss has a pattern and a place.
    pub(super) fn start_explosions(&mut self, boss: u8) {
        let r = &self.ram;
        let part = |slot: usize| [r[OBJ_XLO + slot], r[OBJ_YLO + slot]];
        let (pattern, [x, y]) = match boss {
            0 => (0, [0, 0]),
            1 => (1, [0xc0, 0]),
            3 => (1, [r[OBJ_XLO + 23], 0]),
            6 => (2, part(21)),
            7 => (2, [r[BOSS_WORK + 3], r[BOSS_WORK + 4]]),
            _ => (3, [0, 0]),
        };
        let last = self.stage() >= LAST_STAGES;
        let r = &mut self.ram;
        r[SUBMODE] = match boss {
            2 | 3 => step::EXPLODE_PATH,
            _ if last => step::EXPLODE_LAST,
            _ => step::EXPLODE,
        };
        if matches!(boss, 2 | 3) {
            r[PATH_ACTIVE] = 0;
        }
        if boss == 6 {
            r[STAGE_CONTINUES] = 128;
        }
        for (place, value) in [
            (EXPLOSION_PATTERN, pattern),
            (EXPLOSION_X, x),
            (EXPLOSION_Y, y),
            (CLEAR_COUNTER, 0),
            (STAGE_CLOCK_RUNNING, 0),
            (MODE, mode::STAGE_CLEAR),
            (GRAVITY_ATTACK_ACTIVE, 128),
            (MUSIC_REQUEST, 0x12),
            (OBJ_XLO + 2, 255),
            (OBJ_XLO + 3, 255),
            (VELOCITY_X + 2, 0),
            (VELOCITY_X + 3, 0),
        ] {
            r[place] = value;
        }
        r[BONUS_SUM..SECOND_SCORE].fill(0);
        // The text names the boss by the order in which they appear.
        let number = match boss {
            0 | 1 => boss + 1,
            4 => 4,
            5 => 6,
            6 => 3,
            7 => 5,
            _ => r[DEFEATED_BOSS],
        };
        r[DEFEATED_BOSS] = number;
        for (window, bank) in [(2, 0x1a), (4, 0x1b), (5, 0x1c)] {
            self.use_tiles(window, bank);
        }
        for slot in 1..OBJECT_SLOTS {
            self.unload_object(slot);
        }
    }
    /// The last boss is defeated. The ending follows.
    pub(super) fn win_game(&mut self) {
        self.ram[SUBMODE] = step::START_ENDING;
        self.ram[MODE] = mode::STAGE_CLEAR;
        self.ram[FADE_THROUGH_WHITE] = 128;
        self.make_password();
    }
    /// The time for the last escape is over.
    pub(super) fn fail_escape(&mut self) {
        self.ram[MODE] = mode::LOST_LIFE;
        self.ram[SUBMODE] = 4;
        self.ram[FADE_THROUGH_WHITE] = 0;
        self.ram[SKIP_SPRITE_BUILD] = 128;
        self.leave_through_fade();
    }

    /// The player's shots and shield disappear after the boss.
    fn remove_shots(&mut self) {
        for slot in 1..4 {
            self.remove_object(slot);
        }
    }
    fn protect_player(&mut self) {
        self.ram[BLINK_TIME] = 128;
        self.ram[OBJ_DELAY] = 128;
    }
    /// Keep the first palettes, which the explosions change, over a fade.
    fn save_colors(&mut self) {
        self.ram
            .copy_within(PALETTE_BUFFER..PALETTE_BUFFER + 8, SAVED_COLORS);
    }
    fn load_saved_colors(&mut self) {
        self.ram
            .copy_within(SAVED_COLORS..SAVED_COLORS + 8, PALETTE_BUFFER);
    }

    /// The robot flies into the picture, and then through it.
    pub(super) fn fly_in(&mut self) {
        self.fly();
        if self.ram[FLIGHT] == 0x27 {
            self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
            self.ram[FADE_THROUGH_WHITE] = 128;
            self.ram[CLEAR_COUNTER] = 60;
        }
        self.ram[SCROLL_X] = self.ram[FLIGHT];
    }
    fn fly(&mut self) {
        self.ram[FLIGHT] = self.ram[FLIGHT].wrapping_sub(1);
        self.shift_x(ROBOT, 1);
    }
    pub(super) fn wait_for_next_step(&mut self) -> bool {
        self.ram[CLEAR_COUNTER] = self.ram[CLEAR_COUNTER].wrapping_sub(1);
        self.ram[CLEAR_COUNTER] == 0
    }

    /// Start the ending. The second loop leads back to the first stage.
    pub(super) fn start_ending(&mut self) {
        if self.ram[BOSS_ACTIVE] >= 128 {
            self.ram[LEVEL] = 255;
        }
        self.ram[SUBMODE] = step::RETURN;
        self.ram[SCREEN_NUMBER] = 1;
        // The scenes use the place of the score.
        self.ram
            .copy_within(SCORE_DIGITS..SCORE_DIGITS + 7, BONUS_SUM);
        self.start_scenes();
    }
    pub(super) fn finish_ending(&mut self) {
        let r = &mut self.ram;
        r[MODE] = mode::INTRO;
        for place in [SUBMODE, GRAVITY_ATTACK_ACTIVE, BLINK_TIME, OBJ_DELAY] {
            r[place] = 0;
        }
        r.copy_within(BONUS_SUM..BONUS_SUM + 8, SCORE_DIGITS);
        r[LEVEL] = r[LEVEL].wrapping_add(1);
        r[SECOND_SCORE..SECOND_SCORE + 6].fill(0);
    }

    /// Turn the time that is left and the speed into score.
    fn count_bonus(&mut self) {
        let r = &mut self.ram;
        let mut sum = u32::from_le_bytes([r[BONUS_SUM], r[BONUS_SUM + 1], r[BONUS_SUM + 2], 0]);
        for (time, points) in TIME_POINTS {
            sum += u32::from(std::mem::take(&mut r[time])) * points;
        }
        let digits = [1, 10, 100, 1000, 10000].map(|place| (sum / place % 10) as u8);
        r[SCORE_LINE..SCORE_LINE + 5].copy_from_slice(&digits);
        self.count_speed_bonus();

        // The sum is shown next to the score, which the additions start from.
        let score = SCORE_DIGITS..SCORE_DIGITS + 6;
        let r = &mut self.ram;
        r.copy_within(score.clone(), SHOWN_SCORE);
        r.copy_within(SECOND_SCORE..SECOND_SCORE + 6, SCORE_DIGITS);
        self.add_line(BONUS_LINE);
        self.add_line(SCORE_LINE);
        let r = &mut self.ram;
        r.copy_within(score, BONUS_SUM);
        r.copy_within(SHOWN_SCORE..SHOWN_SCORE + 6, SCORE_DIGITS);
        self.add_line(BONUS_LINE);
        self.add_line(SCORE_LINE);
    }
    fn add_line(&mut self, line: usize) {
        self.ram.copy_within(line..line + 5, DIGIT_SCRATCH);
        self.ram[DIGIT_SCRATCH + 5] = 0;
        self.add_score(SCORE_DIGITS);
    }
    /// A quick victory over the boss is worth more. The clock counts down.
    fn count_speed_bonus(&mut self) {
        let left = self.ptr(STAGE_CLOCK_SECONDS);
        // The original compares with an unrelated place here.
        let odd = self.ram[VRAM_QUEUE + 43];
        let r = &mut self.ram[SPEED_BONUS..SPEED_BONUS + 3];
        let seconds = left as u8;
        match left >> 8 {
            128.. => {}
            1.. => match seconds {
                0 => r[1] = 8,
                35.. => r[2] = 3,
                30.. => r[2] = 2,
                25.. => r[1..].copy_from_slice(&[5, 1]),
                _ => r[2] = 1,
            },
            0 => match seconds {
                241.. => r[1] = 5,
                221.. => r[1] = 3,
                201.. => r[1] = 2,
                _ if seconds >= odd => r[1] = 1,
                101.. => r[0] = 5,
                _ => {}
            },
        }
    }
    /// The score turns digit by digit into the random ones before it.
    pub(super) fn roll_score(&mut self) {
        if self.ram[SPRITE_PASS] & 15 == 0 {
            self.ram[CLEAR_COUNTER] = self.ram[CLEAR_COUNTER].wrapping_sub(1);
        }
        self.queue(&[4, 0x22, 0x12, 6]);
        let rolling = self.ram[CLEAR_COUNTER];
        let mut random = self.ram[RANDOM_SEED] & 7;
        for i in (0..6).rev() {
            let digit = self.ram[SCORE_DIGITS + usize::from(i)];
            if rolling < 6 && i <= rolling {
                self.queue(&[DIGITS | random]);
                random = (random + 7) % 10;
            } else if digit < 128 {
                self.queue(&[DIGITS.wrapping_add(digit)]);
            } else {
                self.queue(&[0x72]);
            }
        }
        self.close_queue();
        if rolling >= 128 {
            self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
            self.ram[PRIORITY_SOUND] = 1;
            self.show_screen(SHOW_PASSWORD);
        }
    }
}

impl Machine {
    /// Enter the next stage without its intro.
    pub(super) fn continue_to_next_stage(&mut self) {
        self.hw.ram[LEVEL] = self.hw.ram[LEVEL].wrapping_add(1);
        for digit in &mut self.hw.ram[SCORE_DIGITS..SCORE_DIGITS + 6] {
            if *digit == BLANK {
                *digit = 0;
            }
        }
        self.enter_next_stage();
        self.hw.ram[MODE] = mode::PLAY;
        self.hw.ram[SUBMODE] = 3;
    }
    pub(super) fn leave_bonus(&mut self) {
        self.hw.blacken_palettes();
        self.continue_to_next_stage();
        self.hw.ram[SECOND_SCORE..SECOND_SCORE + 6].fill(0);
        self.hw.ram[MODE] = mode::INTRO;
        self.hw.ram[SUBMODE] = 0;
    }
    pub(super) fn leave_explosions(&mut self) {
        self.continue_to_next_stage();
        self.hw.ram[SECOND_SCORE..SECOND_SCORE + 6].fill(0);
        self.hw.ram[PALETTE_BACKUP..PALETTE_BACKUP + 32].fill(15);
    }
    /// Add the next explosion of the pattern when its time has come.
    fn add_explosion(&mut self) {
        let h = &mut self.hw;
        if h.ram[EXPLOSION_DELAY] == 0 {
            let number = h.ram[EXPLOSION_NUMBER].wrapping_add(1) & 15;
            h.ram[EXPLOSION_NUMBER] = number;
            let pattern = h.lookup(tables::HIGH_NIBBLES, h.ram[EXPLOSION_PATTERN]);
            let place = pattern.wrapping_add(number);
            h.ram[EXPLOSION_DELAY] = h.lookup(tables::BOSS_EXPLOSION_DELAYS, place);
            self.create(0x5d, |h, slot| {
                let (dx, dy) = (
                    h.lookup(tables::BOSS_EXPLOSION_X, place),
                    h.lookup(tables::BOSS_EXPLOSION_Y, place),
                );
                h.ram[OBJ_XLO + slot] = h.ram[EXPLOSION_X].wrapping_add(dx);
                h.ram[OBJ_YLO + slot] = h.ram[EXPLOSION_Y].wrapping_add(dy);
                h.ram[SKIP_ENEMIES] = 128;
            });
        }
        let delay = &mut self.hw.ram[EXPLOSION_DELAY];
        *delay = delay.wrapping_sub(1);
    }
    /// Steps in which the player can still move between the explosions.
    pub(super) fn play_cleared(&mut self, clearing: Clearing) {
        if clearing == Clearing::Explode {
            self.fade_boss();
        }
        self.add_explosion();
        let r = &mut self.hw.ram;
        match clearing {
            Clearing::Explode if r[PALETTE_PENDING] >= 128 => {}
            Clearing::Explode => r[PALETTE_UPLOAD] = 128,
            Clearing::Settle => {}
            _ => r[CLEAR_COUNTER] = r[CLEAR_COUNTER].wrapping_add(1),
        }
        // The game cannot be paused now.
        r[BUTTON_LATCH] |= START;
        r[OBJ_ACTIVE + 2] = 0x40;
        r[OBJ_ACTIVE + 3] = 0x40;
        self.gameplay(Gameplay::Cleared(clearing));
    }
    pub(super) fn finish_cleared(&mut self, clearing: Clearing) {
        self.hw.remove_shots();
        match clearing {
            Clearing::Explode => self.hw.protect_player(),
            Clearing::Settle => {
                let h = &mut self.hw;
                h.protect_player();
                h.ram[CLEAR_DELAY] = h.ram[CLEAR_DELAY].wrapping_sub(1);
                if h.ram[CLEAR_DELAY] == 0 {
                    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
                    h.save_colors();
                }
            }
            _ => self.fade_cleared_stage(clearing),
        }
    }
    /// The colors of the boss disappear between the explosions.
    fn fade_boss(&mut self) {
        let time = self.hw.ram[CLEAR_COUNTER].wrapping_add(1);
        self.hw.ram[CLEAR_COUNTER] = time;
        if time < 120 {
            return;
        }
        if time & 3 == 0 {
            self.fade_step(false);
            if time >= 248 {
                let r = &mut self.hw.ram;
                r[SUBMODE] = r[SUBMODE].wrapping_add(1);
                r[CLEAR_DELAY] = 120;
                r[CLEAR_COUNTER] = 0;
            }
        }
        let h = &mut self.hw;
        h.restore_colors(0..16);
        h.ram[BACKDROP_COLOR] = 15;
        h.apply_backdrop(PALETTE_BUFFER);
        h.apply_backdrop(PALETTE_BACKUP);
    }
    /// Everything fades except the explosions, and the stage is over.
    fn fade_cleared_stage(&mut self, clearing: Clearing) {
        let h = &mut self.hw;
        h.load_saved_colors();
        h.ram[OBJ_ACTIVE] = 128;
        h.ram[SLOT_ZERO_MASK] = 128;
        let time = h.ram[CLEAR_COUNTER];
        if time & 3 != 0 {
            return;
        }
        self.fade_step(false);
        let h = &mut self.hw;
        if clearing == Clearing::Leave {
            h.restore_colors(12..16);
        }
        h.save_colors();
        if time < 128 {
            return;
        }
        match clearing {
            Clearing::ShowBonus => {
                for (place, value) in [
                    (OBJ_YLO, 0),
                    (GRAVITY, 0),
                    (STAGE_CONTINUES, 0),
                    (FACING, 128),
                    (GRAVITY_ATTACK_ACTIVE, 0),
                    (BLINK_TIME, 0),
                    (OBJ_DELAY, 0),
                    (SUBMODE, step::SHOW_BONUS),
                ] {
                    h.ram[place] = value;
                }
                // The original means the player's flags, but misses them.
                h.ram[OBJ_RENDER_FLAGS + 255] &= 0x3f;
                h.count_bonus();
                h.make_password();
                h.blank_zeros(SCORE_DIGITS, 6);
                h.blank_zeros(SECOND_SCORE, 6);
                h.blank_zeros(BONUS_SUM, 6);
                h.blank_zeros(SCORE_LINE, 5);
                h.blank_zeros(BONUS_LINE, 5);
                h.ram[CLEAR_COUNTER] = 5;
                h.show_screen(BONUS);
            }
            Clearing::Leave => {
                h.ram[CLEAR_COUNTER] = 60;
                h.ram[SUBMODE] = step::WAIT;
                for slot in 4..OBJECT_SLOTS {
                    h.remove_object(slot);
                }
            }
            _ => {
                h.blacken_palettes();
                self.continue_to_next_stage();
                // The first step of the next stage counts it again.
                self.hw.ram[LEVEL] = self.hw.ram[LEVEL].wrapping_sub(1);
            }
        }
    }
    pub(super) fn fly_out(&mut self) {
        if self.hw.ram[FLIGHT] != 0 {
            self.hw.fly();
        }
        self.hw.ram[SCROLL_X] = self.hw.ram[FLIGHT];
        self.fade_to_white();
    }
    pub(super) fn fade_to_white(&mut self) {
        let r = &mut self.hw.ram;
        r[CLEAR_COUNTER] = r[CLEAR_COUNTER].wrapping_add(1);
        if r[CLEAR_COUNTER] & 1 != 0 {
            return;
        }
        self.fade_step(false);
        let r = &mut self.hw.ram;
        if r[FADE_CHANGED] == 0 {
            r[SUBMODE] = r[SUBMODE].wrapping_add(1);
            r[FADE_THROUGH_WHITE] = 0;
        }
    }
}
