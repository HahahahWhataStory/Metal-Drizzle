//! Start any stage from the port menu. This follows the cartridge's own route
//! after a lost life: set the stage number, then fade into the stage intro.
use crate::machine::{Hardware, Machine};
use crate::ram::button::*;
use crate::ram::*;

/// Entries in the stage table. Each boss follows the part that leads to it.
pub const STAGES: u8 = 33;
const DEMO: u8 = 3;

impl Hardware {
    /// The number shown before the stage, with its boss marked.
    pub fn stage_name(&self, level: u8) -> String {
        // Boss entries hold a boss number and part 0 in place of a stage.
        match self.data.stage(level).number {
            [_, 0] if level > 0 => format!("{} BOSS", self.stage_name(level - 1)),
            [stage, part] => format!("{stage}-{part}"),
        }
    }
    /// The stage being played, if any, so that the menu can start there.
    pub fn current_stage(&self) -> Option<u8> {
        let level = self.ram[LEVEL] % STAGES;
        (self.ram[MODE] != mode::TITLE).then_some(level)
    }
    pub(super) fn begin_stage(&mut self, level: u8) {
        let r = &mut self.ram;
        if r[MODE] == mode::TITLE {
            if r[MODE + 1] == DEMO {
                // Demos replace the gravity control setting while they run.
                r[GRAVITY_CONTROL] = r[SAVED_GRAVITY_CONTROL];
                r[GRAVITY_CONTROL_INVERSE] = r[GRAVITY_CONTROL] ^ 128;
            }
            // A new game: two spare gunners, no score and no power-ups.
            r[LIVES] = 2;
            r[SCORE_DIGITS..DIGIT_SCRATCH].fill(0);
            r[SHOWN_SCORE..OBJ_XLO].fill(0);
            for a in [HEALTH, WEAPON, SHIELD, GRAVITY_ATTACK] {
                r[a] = 0;
            }
        }
        r[LEVEL] = level;
        // Drop anything still in progress: attacks, invulnerability, scripted
        // motion, freeze items, explosions and the stage clock.
        for a in [
            OBJ_TYPE,
            GRAVITY,
            TITLE_TILT,
            CAMERA_YLO,
            TURNING,
            GRAVITY_ATTACK_ACTIVE,
            OBJ_PHASE,
            OBJ_DELAY,
            OBJ_TIMER,
            FLIPPING_GRAVITY,
            BLINK_TIME,
            DEFEAT_CAUSE,
            FREEZE,
            FREEZE_TIME,
            FREEZE_TIME + 1,
            PALETTE_UPLOAD,
            SKIP_AUDIO,
            FADE_THROUGH_WHITE,
            STAGE_CONTINUES,
            SCREEN_NUMBER,
            SOUND_COMMAND,
            HALF_SECOND_TICK,
        ] {
            r[a] = 0;
        }
        r[TIMER_DIGITS..BANK_WRITE_BUSY].fill(0);
        r[STAGE_CLOCK..OBJ_XLO].fill(0);
        r[FACING] = RIGHT;
        r[SKIP_SPRITE_BUILD] = 128;
        r[TIMER_PAUSED] = 128;
        r[PRIORITY_SOUND] = 1;
        r[MUSIC_REQUEST] = 1;
        r[FADE_COUNTDOWN] = 1;
        r[MODE] = mode::INTRO;
        r[MODE + 1] = 0;
        self.enter_fade_mode();
        self.ram[MODE + 1] = 1;
    }
}

impl Machine {
    /// Queue a stage. It starts once no interrupted upload is waiting.
    pub fn select_stage(&mut self, level: u8) {
        self.hw.leave_arena();
        self.hw.extra.reset_run();
        self.next_stage = Some(level);
    }
    pub(super) fn start_selected_stage(&mut self) {
        if let Some(mut level) = self.next_stage.take() {
            // The second quest repeats the table. Players stay in their quest.
            let ram = &self.hw.ram;
            if ram[MODE] != mode::TITLE && (STAGES..2 * STAGES).contains(&ram[LEVEL]) {
                level = level % STAGES + STAGES;
            }
            // The ending scenes run from a second set of modes.
            self.hw.ram[MODE_GROUP] = 0;
            self.hw.begin_stage(level);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cheat;

    fn game() -> Machine {
        Machine::load(&std::fs::read("../Metal Storm (USA).nes").unwrap()).unwrap()
    }
    fn wait_for_play(game: &mut Machine, level: u8) -> u32 {
        for f in 1..900 {
            game.frame(0)
                .unwrap_or_else(|e| panic!("entry {level}: {e}"));
            if f > 30 && game.hw.ram[MODE] == 0 && game.pending.is_none() {
                assert_eq!(game.hw.ram[LEVEL], level);
                return f;
            }
        }
        panic!(
            "entry {level} stuck in mode {:?}",
            &game.hw.ram[MODE..MODE + 2]
        );
    }
    /// Mostly move right while firing, jumping and flipping gravity.
    fn random_pad(f: u32, offset: u32, seed: u32) -> u8 {
        let roll = (f / 12 + offset).wrapping_mul(seed) >> 9;
        (roll & 0x31) as u8 | if roll & 0x700 == 0 { 64 } else { 128 } | 2
    }
    /// Play every stage and boss with random input, entered from the previous one.
    fn tour(seed: u32, cheats: bool, step: usize) {
        let mut game = game();
        for _ in 0..40 {
            game.frame(0).unwrap();
        }
        if cheats {
            for cheat in [Cheat::Invincible, Cheat::FullPower, Cheat::StopTimer] {
                game.hw.cheats.toggle(cheat);
            }
        }
        for level in (0..STAGES).cycle().step_by(step).take(STAGES.into()) {
            game.select_stage(level);
            wait_for_play(&mut game, level);
            for f in 0..3600u32 {
                game.frame(random_pad(f, 977 * u32::from(level), seed))
                    .unwrap_or_else(|e| panic!("{} frame {f}: {e}", game.hw.stage_name(level)));
            }
        }
    }
    /// A stage starts the same way from the title, a demo, another stage, a boss
    /// or the ending as it does from a fresh title screen.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn starts_from_anywhere() {
        let start = |from: Option<u8>, frames: u32, level: u8| {
            let mut game = game();
            for _ in 0..40 {
                game.frame(0).unwrap();
            }
            let cheats = [Cheat::Invincible, Cheat::StopTimer];
            if let Some(from) = from {
                cheats.iter().for_each(|&c| game.hw.cheats.toggle(c));
                game.select_stage(from);
                wait_for_play(&mut game, from);
            }
            for f in 0..frames {
                let pad = from.map_or(0, |_| random_pad(f, 977, 2345999));
                game.frame(pad).unwrap();
            }
            if from.is_some() {
                cheats.iter().for_each(|&c| game.hw.cheats.toggle(c));
            }
            game.select_stage(level);
            wait_for_play(&mut game, level);
            game
        };
        // The mode table, play state, player, lives and boss work area.
        let fixed = [
            MODE_GROUP..MODE_GROUP + 1,
            MODE..SUBMODE + 1,
            VERTICAL_WRAP..FIRST_DIGIT,
            STAGE_CLOCK..OBJ_XLO,
            OBJ_POSE..OBJ_POSE + 1,
            OBJ_ACTIVE..OBJ_ACTIVE + 1,
            OBJ_TYPE..OBJ_TYPE + 1,
            OBJ_RENDER_FLAGS..OBJ_RENDER_FLAGS + 1,
            HEALTH..HEALTH + 1,
            VISIBLE..VISIBLE + 1,
            TIMER_PAUSED..SPAWN_PHASE,
            HALF_SECOND_TICK..HALF_SECONDS,
            SKIP_SPRITE_BUILD..FILL_TILE,
            HUD_HIDDEN..RANDOM_SEED,
        ];
        for level in [0, 7, 8, 12, 20, 32] {
            let fresh = start(None, 0, level);
            for (from, frames) in [
                (None, 3000),
                (Some(0), 500),
                (Some(3), 2000),
                (Some(8), 1000),
                (Some(31), 3500),
                (Some(32), 900),
                (Some(32), 2500),
                (Some(32), 12000),
            ] {
                let other = start(from, frames, level);
                let name = format!("entry {level} from {from:?} after {frames} frames");
                for a in fixed.iter().cloned().flatten() {
                    assert_eq!(other.hw.ram[a], fresh.hw.ram[a], "{name}: {a:#x}");
                }
                assert_eq!(
                    other.hw.video.banks[..4],
                    fresh.hw.video.banks[..4],
                    "{name}"
                );
                assert_eq!(
                    other.hw.video.horizontal, fresh.hw.video.horizontal,
                    "{name}"
                );
                assert_eq!(other.hw.video.ctrl, fresh.hw.video.ctrl, "{name}");
            }
        }
    }
    /// The first ending leads to the second quest, and the second back to the start.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn both_endings_play() {
        for (last, next) in [(32, 33), (65, 0)] {
            let mut game = game();
            for _ in 0..40 {
                game.frame(0).unwrap();
            }
            for cheat in [Cheat::Invincible, Cheat::FullPower, Cheat::StopTimer] {
                game.hw.cheats.toggle(cheat);
            }
            game.select_stage(last);
            wait_for_play(&mut game, last);
            let mut scenes = 0;
            for f in 0..20000 {
                let scene = game.hw.ram[MODE_GROUP] != 0;
                scenes += u32::from(scene);
                let pad = match scene {
                    true if f % 64 == 0 => 8,
                    true => 0,
                    false => random_pad(f, 977, 7919),
                };
                game.frame(pad)
                    .unwrap_or_else(|e| panic!("after entry {last}, frame {f}: {e}"));
                if scenes > 0 && game.hw.ram[LEVEL] == next {
                    break;
                }
            }
            assert!(scenes > 1000, "after entry {last}: {scenes} scene frames");
            assert_eq!(game.hw.ram[LEVEL], next);
            if next == STAGES {
                wait_for_play(&mut game, next);
                game.select_stage(8);
                wait_for_play(&mut game, STAGES + 8);
            }
        }
    }
    macro_rules! tours {
        ($($name:ident: $seed:expr, $cheats:expr, $step:expr,)*) => {$(
            #[test]
            #[ignore = "requires local US cartridge"]
            fn $name() {
                tour($seed, $cheats, $step);
            }
        )*};
    }
    tours! {
        every_stage_a: 2345999, false, 1,
        every_stage_b: 7919, true, 1,
        every_stage_c: 104729, false, 2,
        every_stage_d: 611953, true, 2,
        every_stage_e: 15485863, true, 5,
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn every_demo_plays() {
        for demo in 0..8 {
            let mut game = game();
            for _ in 0..40 {
                game.frame(0).unwrap();
            }
            game.hw.ram[DEMO_NUMBER] = demo * 2 - u8::from(demo > 0);
            let mut played = 0;
            for f in 0..6000 {
                game.frame(0)
                    .unwrap_or_else(|e| panic!("demo {demo} frame {f}: {e}"));
                played += u32::from(game.hw.ram[MODE..MODE + 2] == [mode::TITLE, DEMO]);
            }
            assert!(played > 200, "demo {demo} ran for {played} frames");
        }
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn names_follow_the_cartridge() {
        let h = game().hw;
        let name = |level| h.stage_name(level);
        assert_eq!([name(0), name(1), name(2)], ["1-1", "1-2", "1-2 BOSS"]);
        assert_eq!([name(8), name(10)], ["3-2 BOSS", "4-1 BOSS"]);
        assert_eq!([name(31), name(32)], ["7-7", "7-7 BOSS"]);
    }
}
