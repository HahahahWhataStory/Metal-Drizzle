//! Title menu and the recorded demonstrations that follow it.
use super::stage_start::{Gameplay, Redraw};
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

impl Hardware {
    /// The gravity emblem rolls through six poses toward the chosen option.
    fn roll_emblem(&mut self) {
        let tilt = self.ram[TITLE_TILT];
        self.ram[TITLE_TILT] = match self.ram[TITLE_CURSOR] {
            128.. if tilt != 5 => tilt.wrapping_add(1),
            ..=127 if tilt != 0 => tilt - 1,
            _ => return,
        };
        let first = self.table(tables::HIGH_NIBBLES, self.ram[TITLE_TILT].into());
        for i in 0..16 {
            let tile = self.table(tables::TITLE_ANIMATION, first.wrapping_add(i).into());
            self.ram[OAM_TILE + 4 * usize::from(i)] = tile;
        }
    }
    fn choose(&mut self, cursor: u8) {
        self.ram[TITLE_CURSOR] = cursor;
        self.ram[TITLE_IDLE..=TITLE_IDLE + 1].fill(0);
    }
    /// Returns true when the colors of the menu appear.
    fn title_menu(&mut self) -> bool {
        self.roll_emblem();
        let pad = self.ram[PAD1];
        let ready = self.ram[TITLE_PALETTE_DELAY] == 0;
        if pad & START != 0 && ready {
            let r = &mut self.ram;
            r[TITLE_PALETTE_DELAY] = 1;
            r[SUBMODE] = r[SUBMODE].wrapping_add(1);
            r[LIVES] = 2;
            r[SHOWN_SCORE..OBJ_XLO].fill(0);
            for a in [LEVEL, HEALTH, WEAPON, SHIELD, GRAVITY_ATTACK] {
                r[a] = 0;
            }
            self.leave_through_fade();
            return false;
        }
        if pad & (START | SELECT) == 0 {
            self.ram[BUTTON_LATCH] &= !SELECT;
            if pad & DOWN != 0 {
                self.choose(128);
                return false;
            }
            if pad & UP != 0 {
                self.choose(0);
                return false;
            }
        } else if ready {
            if self.ram[BUTTON_LATCH] & SELECT == 0 {
                self.ram[BUTTON_LATCH] |= SELECT;
                self.choose(self.ram[TITLE_CURSOR] ^ 128);
            }
            return false;
        }
        if ready {
            return false;
        }
        self.ram[TITLE_PALETTE_DELAY] -= 1;
        if self.ram[TITLE_PALETTE_DELAY] != 0 {
            return false;
        }
        for i in 0..4 {
            self.ram[PALETTE_BUFFER + 12 + i] = self.table(tables::TITLE_PALETTE, i as u16);
        }
        true
    }
    /// True after eight wraps of the idle counter, when a demo should start.
    pub(super) fn title_idle(&mut self) -> bool {
        let r = &mut self.ram;
        r[TITLE_IDLE] = r[TITLE_IDLE].wrapping_add(1);
        if r[TITLE_IDLE] != 0 {
            return false;
        }
        r[TITLE_IDLE + 1] = r[TITLE_IDLE + 1].wrapping_add(1);
        if r[TITLE_IDLE + 1] < 8 {
            return false;
        }
        r[DEMO_NUMBER] = r[DEMO_NUMBER].wrapping_add(1);
        r[MODE] = mode::TITLE;
        r[SUBMODE] = 2;
        r[TITLE_PALETTE_DELAY] = 1;
        true
    }
    /// Advance the recording. Returns false when it ends or is interrupted.
    fn demo_tick(&mut self) -> bool {
        let r = &mut self.ram;
        if r[PAD1] & (START | SELECT) != 0 {
            r[MODE] = mode::TITLE;
            return false;
        }
        let time = u16::from_le_bytes([r[DEMO_TIME], r[DEMO_TIME + 1]]).wrapping_add(1);
        r[DEMO_TIME..DEMO_TIME + 2].copy_from_slice(&time.to_le_bytes());
        if time == 0x800 {
            return false;
        }
        r[OBJECT_SLOT] = (time >> 11) as u8;
        true
    }
}

impl Hardware {
    /// Start a game or the password screen, as chosen in the menu.
    pub(super) fn leave_title(&mut self) {
        self.hide_sprites();
        let r = &mut self.ram;
        r[SUBMODE] = 0;
        r[SCORE_DIGITS..SCORE_DIGITS + 14].fill(0);
        r[LEVEL] = 0;
        r[MODE] = if r[TITLE_CURSOR] >= 128 {
            mode::PASSWORD
        } else {
            mode::INTRO
        };
    }
    fn end_demo(&mut self) {
        let r = &mut self.ram;
        r[SUBMODE] = 0;
        r[DEMO_TIME..DEMO_TIME + 2].fill(0);
        r[GRAVITY_CONTROL] = r[SAVED_GRAVITY_CONTROL];
        r[GRAVITY_CONTROL_INVERSE] = r[GRAVITY_CONTROL] ^ 128;
        self.restart_title();
    }
    /// Play the scenes before the title again.
    pub(super) fn restart_title(&mut self) {
        let r = &mut self.ram;
        self.extra = Default::default();
        r[TITLE_CURSOR] = 0;
        r[TITLE_TILT] = 0;
        r[SCREEN_NUMBER] = 2;
        self.start_scenes();
    }
}

impl Machine {
    pub(super) fn title_frame(&mut self) {
        if self.hw.ram[PAD1] == A | B {
            self.hw.suggest_password();
        }
        if self.hw.title_menu() {
            self.send_palette();
        }
        if self.hw.title_idle() {
            self.hw.leave_through_fade();
        }
    }
    /// Set up the stage of the next recording.
    pub(super) fn prepare_demo(&mut self) {
        let h = &mut self.hw;
        let demo = h.ram[DEMO_NUMBER] >> 1 & 7;
        h.ram[LEVEL] = h.lookup(tables::DEMO_LEVELS, demo);
        for place in [
            STAGE_CONTINUES,
            DEMO_TIME,
            DEMO_TIME + 1,
            HEALTH,
            WEAPON,
            SHIELD,
            GRAVITY_ATTACK,
        ] {
            h.ram[place] = 0;
        }
        h.ram[OBJ_ACTIVE + 1..OBJ_ACTIVE + OBJECT_SLOTS].fill(0);
        self.load_stage();
        self.draw_stage(Redraw::Demo);
    }
    /// The stage is drawn. Recordings expect the original gravity control.
    pub(super) fn start_demo(&mut self) {
        let h = &mut self.hw;
        h.load_text_colors();
        h.load_stage_colors();
        h.load_player_colors();
        for place in [TIMER_PAUSED, HUD_HIDDEN, FACING, TURNING, OBJ_ACTIVE] {
            h.ram[place] = 128;
        }
        h.set_stage_end();
        h.ram[SAVED_GRAVITY_CONTROL] = h.ram[GRAVITY_CONTROL];
        h.ram[GRAVITY_CONTROL] = 128;
        h.ram[GRAVITY_CONTROL_INVERSE] = 0;
        h.ram[OBJ_POSE] = 7;
        h.ram[OBJ_FRAME] = 2;
        h.ram[SUBMODE] = 3;
        h.enter_fade_mode();
    }
    pub(super) fn demo_frame(&mut self) {
        if !self.hw.demo_tick() {
            return self.hw.end_demo();
        }
        let h = &mut self.hw;
        let demo = usize::from((h.ram[DEMO_NUMBER] >> 1) & 7);
        // The recording holds one controller byte for every eight frames.
        let step = usize::from(h.ptr(DEMO_TIME) >> 3);
        h.ram[PAD1] = h.data.demos[demo].get(step).copied().unwrap_or(0);
        self.gameplay(Gameplay::Demo);
    }
    pub(super) fn finish_demo_frame(&mut self) {
        // Losing the demo ends it, like any other mode change.
        if self.hw.ram[MODE] != mode::TITLE {
            self.hw.ram[MODE] = mode::TITLE;
            self.hw.end_demo();
        }
    }
}
