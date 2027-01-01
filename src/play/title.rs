//! Title menu and the recorded demonstrations that follow it.
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::{at, tables},
};

pub(super) enum Menu {
    Wait,
    Upload,
    Leave,
}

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
    pub(super) fn title_menu(&mut self) -> Menu {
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
            return Menu::Leave;
        }
        if pad & (START | SELECT) == 0 {
            self.ram[BUTTON_LATCH] &= !SELECT;
            if pad & DOWN != 0 {
                self.choose(128);
                return Menu::Wait;
            }
            if pad & UP != 0 {
                self.choose(0);
                return Menu::Wait;
            }
        } else if ready {
            if self.ram[BUTTON_LATCH] & SELECT == 0 {
                self.ram[BUTTON_LATCH] |= SELECT;
                self.choose(self.ram[TITLE_CURSOR] ^ 128);
            }
            return Menu::Wait;
        }
        if ready {
            return Menu::Wait;
        }
        self.ram[TITLE_PALETTE_DELAY] -= 1;
        if self.ram[TITLE_PALETTE_DELAY] != 0 {
            return Menu::Wait;
        }
        for i in 0..4 {
            self.ram[PALETTE_BUFFER + 12 + i] = self.table(tables::TITLE_PALETTE, i as u16);
        }
        Menu::Upload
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
        // The recording holds one controller byte for every eight frames.
        r[WORK5F..=OBJECT_SLOT].copy_from_slice(&(time >> 3).to_le_bytes());
        true
    }
}

impl Machine {
    pub(super) fn demo_frame(&mut self) -> u16 {
        if !self.hw.demo_tick() {
            return self.end_demo();
        }
        let h = &mut self.hw;
        let demo = usize::from((h.ram[DEMO_NUMBER] >> 1) & 7);
        let step = usize::from(h.ram[WORK5F]);
        h.ram[PAD1] = h.data.demos[demo].get(step).copied().unwrap_or(0);
        at::MODES_BD74
    }
    pub(super) fn end_demo(&mut self) -> u16 {
        let r = &mut self.hw.ram;
        r[SUBMODE] = 0;
        r[DEMO_TIME..DEMO_TIME + 2].fill(0);
        r[GRAVITY_CONTROL] = r[SAVED_GRAVITY_CONTROL];
        r[GRAVITY_CONTROL_INVERSE] = r[GRAVITY_CONTROL] ^ 128;
        self.restart_title()
    }
    pub(super) fn restart_title(&mut self) -> u16 {
        let r = &mut self.hw.ram;
        r[TITLE_CURSOR] = 0;
        r[TITLE_TILT] = 0;
        r[SCREEN_NUMBER] = 2;
        self.reg.a = 1;
        self.reg.x = 1;
        self.service_entry(false)
    }
}
