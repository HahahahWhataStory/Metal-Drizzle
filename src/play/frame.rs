use crate::ram::*;
use crate::{
    machine::Machine,
    routines::{at, tables},
};

pub(super) const MODE_RETURN: u16 = at::COMMON_FD35;
impl Machine {
    pub(crate) fn start(&mut self) -> Result<(), String> {
        self.reg.sp = 255;
        for (addr, v) in [(0x4017, 0xc0), (0x4015, 15), (0x4010, 0)] {
            self.hw.write(addr, v)
        }
        self.clear_ram();
        self.hw.ram[TITLE_PALETTE_DELAY] = 120;
        self.hw.ram[BACKDROP_COLOR] = 15;
        self.call(at::INIT_VIDEO_BANKED, at::COMMON_FC5A)?;
        self.hw.ram[MODE] = mode::TITLE;
        self.hw.ram[GRAVITY_CONTROL_INVERSE] = 128;
        self.hw.ram[HUD_HIDDEN] = 128;
        self.hw.ram[SKIP_SPRITE_BUILD] = 128;
        self.hw.ram[ACTIVE_GROUP] = 1;
        self.reg.a = 1;
        self.reg.x = 1;
        self.call(at::CALL_BANKED, at::COMMON_FCA5)?;
        self.hw.ram[FADE_COUNTDOWN] = 1;
        self.hw.ram[LIVES] = 2;
        self.hw.ram[PPU_MASK_SHADOW] = 0x18;
        self.hw.ram[PPU_CTRL_SHADOW] = 0xa8;
        self.hw.video.write(0, 0xa8);
        Ok(())
    }
    pub(super) fn clear_ram(&mut self) {
        self.hw.ram[..STACK].fill(0);
        self.hw.ram[OAM_Y..COLLISION_GRID].fill(240);
        self.hw.ram[COLLISION_GRID..].fill(0);
        self.reg.x = self.reg.nz(0);
        self.reg.a = 240;
    }
    pub(super) fn random(&mut self) {
        let seed = &mut self.hw.ram[RANDOM_SEED];
        *seed = seed.wrapping_mul(5).wrapping_add(1);
        self.reg.a = self.reg.nz(*seed);
    }
    pub(super) fn read_pad(&mut self) {
        self.hw.ram[PAD1] = self.hw.pad;
        self.hw.ram[PAD2] = 0;
        self.reg.a = 0;
        self.reg.x = self.reg.nz(0);
    }
    fn mode_handler(&mut self) -> u16 {
        let h = &mut self.hw;
        let mode = h.ram[MODE];
        let submode = h.ram[SUBMODE];
        // The ending runs from a second set of modes.
        let modes = tables::MODES[usize::from(h.ram[MODE_GROUP] != 0)];
        let steps = modes.get(usize::from(mode));
        let handler = steps.and_then(|s| s.get(usize::from(submode)));
        let handler = handler.copied().unwrap_or(at::NOWHERE);
        h.put_ptr(HANDLER_PTR, handler);
        self.reg.y = submode * 2 + 1;
        self.reg.a = self.reg.nz((handler >> 8) as u8);
        self.reg.carry = false;
        handler
    }
    // Controls are sampled at the end. Game logic consumes the previous frame.
    pub fn frame(&mut self, pad: u8) -> Result<(), String> {
        self.hw.pad = pad;
        let saved = self.reg;
        let bank_call = self.hw.ptr(BANK_CALL_PTR);
        if self.pending.is_none() {
            self.outer_call = bank_call;
        }
        self.reg.sp = self.reg.sp.wrapping_sub(8);
        self.present()?;
        if self.hw.ram[SKIP_AUDIO] < 128 {
            self.call(at::TICK_AUDIO_BANKED, at::COMMON_FD27)?
        }
        self.random();
        if let Some(resume) = self.pending.take() {
            // The nested video/audio update returns before the suspended game
            // logic finishes. Both frame callbacks increment the counter.
            self.hw.ram[NMI_COUNT] = self.hw.ram[NMI_COUNT].wrapping_add(1);
            self.hw.put_ptr(BANK_CALL_PTR, bank_call);
            self.reg = saved;
            self.run(resume, MODE_RETURN)?;
        } else {
            self.start_selected_stage();
            self.hw.apply_cheats();
            self.reg.x = 0;
            self.reg.y = 14;
            self.hw.ram[FRAME_BUSY] |= 128;
            let handler = self.mode_handler();
            self.call(handler, MODE_RETURN)?;
        }
        if std::mem::take(&mut self.restart) {
            self.pending = None;
            return self.start();
        }
        if self.pending.is_some() {
            return Ok(());
        }
        if self.hw.ram[SKIP_SPRITE_BUILD] < 128 {
            self.build_sprite_lists()?
        }
        self.read_pad();
        self.hw.ram[FRAME_BUSY] = 0;
        self.hw.ram[SKIP_VIDEO] = 0;
        self.hw.ram[NMI_COUNT] = self.hw.ram[NMI_COUNT].wrapping_add(1);
        self.hw.put_ptr(BANK_CALL_PTR, self.outer_call);
        self.reg = super::Locals {
            sp: 255,
            ..Default::default()
        };
        Ok(())
    }
}
