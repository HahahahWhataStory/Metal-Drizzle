//! Each picture runs one step of the current mode.
use super::stage_clear::Clearing;
use super::stage_start::{Gameplay, Redraw};
use crate::machine::Machine;
use crate::ram::*;

impl Machine {
    pub(super) fn run_step(&mut self) {
        let (mode, step) = (self.hw.ram[MODE], self.hw.ram[SUBMODE]);
        // The title sequence and the ending have modes of their own.
        let known = if self.hw.ram[MODE_GROUP] != 0 {
            self.run_scene_step(mode, step)
        } else {
            self.run_game_step(mode, step)
        };
        if !known {
            self.failure = Some(format!("The game has no mode {mode}:{step}"));
        }
    }
    fn run_scene_step(&mut self, mode: u8, step: u8) -> bool {
        match (mode, step) {
            (0..=2, 0) => self.scene_script(),
            (0..=2, 1) => self.scene_frame(false),
            (0..=2, 2) => self.scene_frame(true),
            (mode::FADE, 0) => self.fade_frame(true),
            (mode::FADE, 1) => self.fade_frame(false),
            _ => return false,
        }
        true
    }
    fn run_game_step(&mut self, mode: u8, step: u8) -> bool {
        let h = &mut self.hw;
        match (mode, step) {
            (mode::PLAY, 0) => self.gameplay(Gameplay::Play),
            (mode::PLAY, 1) => self.leave_stage(),
            (mode::PLAY, 2) => self.walk_out(),
            (mode::PLAY, 3) => {
                self.leave_stage();
                self.hw.ram[STAGE_CONTINUES] = 0;
            }
            (mode::PLAY, 4 | 6) => {
                h.leave_for_intro();
                self.reset_stage();
            }
            (mode::PLAY, 5) => self.leave_path(),

            (mode::PAUSE, 0) => self.pause_menu(true),
            (mode::PAUSE, 1) => self.pause_menu(false),

            (mode::LOST_LIFE, 0) => self.take_hit(),
            (mode::LOST_LIFE, 1) => h.explode_player(),
            (mode::LOST_LIFE, 2) => h.animate_explosion(),
            (mode::LOST_LIFE, 3) => h.finish_explosion(),
            (mode::LOST_LIFE, 4) => h.start_game_over(),
            (mode::LOST_LIFE, 5) => self.wait_on_score(),
            (mode::LOST_LIFE, 6) => self.prepare_game_over(),
            (mode::LOST_LIFE, 7) => self.fade_game_over_in(),
            (mode::LOST_LIFE, 8) => self.game_over_menu(),

            (mode::FADE, 0) => self.fade_frame(true),
            (mode::FADE, 1) => self.fade_frame(false),

            (mode::SCREEN, 0) => self.run_screen(),
            (mode::SCREEN, 1) => h.wait_on_screen(),

            (mode::INTRO, 0) => self.start_intro(),
            (mode::INTRO, 1 | 3) => self.draw_stage(Redraw::Intro),
            (mode::INTRO, 2) => self.scroll_stage_in(),
            (mode::INTRO, 4) => self.fade_stage_in(),

            (mode::BOSS_DEFEAT, boss @ 0..=7) => h.start_explosions(boss),
            (mode::BOSS_DEFEAT, 8) => h.win_game(),
            (mode::BOSS_DEFEAT, 9) => h.fail_escape(),

            // The last stages and the paths use steps of their own.
            (mode::STAGE_CLEAR, 2 | 5 | 0x10) if h.extra.rush => h.enter_supply(),
            (mode::SUPPLY, 0) => h.supply_frame(),
            (mode::RESULTS, 0) => self.results_frame(),
            (mode::ARENA, 0) => h.enter_arena(),
            (mode::STAGE_CLEAR, 0 | 3 | 0x0e) => self.play_cleared(Clearing::Explode),
            (mode::STAGE_CLEAR, 1 | 4 | 0x0f) => self.play_cleared(Clearing::Settle),
            (mode::STAGE_CLEAR, 2) => self.play_cleared(Clearing::ShowBonus),
            (mode::STAGE_CLEAR, 5) => self.play_cleared(Clearing::Leave),
            (mode::STAGE_CLEAR, 6) => self.fade_to_white(),
            (mode::STAGE_CLEAR, 7) if h.extra.rush => h.show_results(),
            (mode::STAGE_CLEAR, 7) => h.start_ending(),
            (mode::STAGE_CLEAR, 8) => h.fly_in(),
            (mode::STAGE_CLEAR, 9) => self.fly_out(),
            (mode::STAGE_CLEAR, 0x0a) => {
                if h.wait_for_next_step() {
                    h.fail_escape();
                }
            }
            (mode::STAGE_CLEAR, 0x0b) => h.roll_score(),
            (mode::STAGE_CLEAR, 0x0c) => self.wait_on_score(),
            (mode::STAGE_CLEAR, 0x0d) => self.leave_bonus(),
            (mode::STAGE_CLEAR, 0x10) => self.play_cleared(Clearing::Continue),
            (mode::STAGE_CLEAR, 0x11) => h.finish_ending(),
            (mode::STAGE_CLEAR, 0x12) => {
                if h.wait_for_next_step() {
                    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
                    h.leave_through_fade();
                }
            }
            (mode::STAGE_CLEAR, 0x13) => self.leave_explosions(),

            (mode::PASSWORD, 0) => h.start_password(),
            (mode::PASSWORD, 1) => h.enter_password(),
            (mode::PASSWORD, 2) => self.reject_password(),
            (mode::PASSWORD, 3) => h.leave_password(),

            (mode::TITLE, 0) => self.title_frame(),
            (mode::TITLE, 1) => h.leave_title(),
            (mode::TITLE, 2) => self.prepare_demo(),
            (mode::TITLE, 3) => self.demo_frame(),
            _ => return false,
        }
        true
    }
    fn fade_frame(&mut self, entering: bool) {
        self.fade_step(entering);
        self.hw.finish_fade();
    }
}
