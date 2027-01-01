use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

impl Hardware {
    fn clear_ram(&mut self) {
        self.ram[..STACK].fill(0);
        self.hide_sprites();
        self.ram[COLLISION_GRID..].fill(0);
    }
    /// Start with a dark picture.
    fn prepare_video(&mut self) {
        self.blacken_palettes();
        self.ram[FADE_THROUGH_WHITE] = 0;
        self.ram[CAMERA_END] = 0;
        self.video.horizontal = false;
        for i in 0..6 {
            let bank = self.lookup(tables::INIT_VIDEO_BUFFERS_TILE_BANKS, i);
            self.use_tiles(i.into(), bank);
        }
        self.ram[QUEUE_READ] = self.ram[QUEUE_READ].wrapping_add(1);
    }
    pub(super) fn advance_random(&mut self) {
        let seed = &mut self.ram[RANDOM_SEED];
        *seed = seed.wrapping_mul(5).wrapping_add(1);
    }
    fn count_frame(&mut self) {
        self.ram[NMI_COUNT] = self.ram[NMI_COUNT].wrapping_add(1);
    }
}

impl Machine {
    pub(crate) fn start(&mut self) -> Result<(), String> {
        for (addr, v) in [(0x4017, 0xc0), (0x4015, 15), (0x4010, 0)] {
            self.hw.write(addr, v)
        }
        self.hw.extra = Default::default();
        self.hw.clear_ram();
        for (place, value) in [
            (TITLE_PALETTE_DELAY, 120),
            (BACKDROP_COLOR, 15),
            (MODE, mode::TITLE),
            (GRAVITY_CONTROL_INVERSE, 128),
            (HUD_HIDDEN, 128),
            (SKIP_SPRITE_BUILD, 128),
        ] {
            self.hw.ram[place] = value;
        }
        self.hw.prepare_video();
        self.send_palette();
        self.hw.start_scenes();
        for (place, value) in [
            (FADE_COUNTDOWN, 1),
            (LIVES, 2),
            (PPU_MASK_SHADOW, 0x18),
            (PPU_CTRL_SHADOW, 0xa8),
        ] {
            self.hw.ram[place] = value;
        }
        self.hw.video.write(0, 0xa8);
        self.failure.take().map_or(Ok(()), Err)
    }
    // Controls are sampled at the end. Game logic consumes the previous frame.
    pub fn frame(&mut self, pad: u8) -> Result<(), String> {
        self.advance([pad, 0], false)
    }
    pub fn frame_two(&mut self, pads: [u8; 2]) -> Result<(), String> {
        self.advance(pads, true)
    }

    // Only the interactive renderer shows Extra. Headless cartridge replays
    // have the original two title choices.
    fn advance(&mut self, pads: [u8; 2], interactive: bool) -> Result<(), String> {
        self.present();
        if self.hw.ram[SKIP_AUDIO] < 128 {
            self.hw.sound_frame()?;
        }
        self.hw.advance_random();
        if self.hw.battle_frame(pads) {
            return Ok(());
        }
        if let Some(pause) = self.pending.take() {
            // The console counts the picture it waited for, and then this one.
            self.hw.count_frame();
            self.resume(pause);
        } else {
            self.start_selected_stage();
            self.hw.apply_cheats();
            self.hw.time_fight();
            self.hw.ram[FRAME_BUSY] |= 128;
            if !interactive || !self.hw.extra_input() {
                self.run_step();
            }
        }
        if let Some(error) = self.failure.take() {
            return Err(error);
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
        self.hw.ram[PAD1] = self.hw.screen_input(pads[0]);
        self.hw.ram[PAD2] = 0;
        self.hw.ram[FRAME_BUSY] = 0;
        self.hw.ram[SKIP_VIDEO] = 0;
        self.hw.count_frame();
        Ok(())
    }
}
