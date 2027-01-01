use crate::ram::*;
use crate::{machine::Machine, routines::at};

impl Machine {
    pub(super) fn waiting_for_upload(&self, entry: u16) -> bool {
        let r = &self.hw.ram;
        match entry {
            // A full stage redraw spans two vblanks in the original runtime.
            // Yield between columns with rendering disabled. Resume at the
            // next block so no work is duplicated.
            at::MODES_9357 | at::MODES_97F4 => r[WORK7B] == 15,
            at::MODES_931A => r[QUEUE_WRITE] != 0,
            at::MODES_BA86 => r[QUEUE_READ] == 0,
            at::QUEUE_PALETTE => r[PALETTE_PENDING] >= 128 || r[QUEUE_READ] == 0,
            _ => false,
        }
    }
    pub(super) fn present(&mut self) -> Result<(), String> {
        if self.hw.ram[SKIP_VIDEO] < 128 {
            self.hw.write(0x2003, 0);
            self.hw.write(0x4014, 2);
            self.hw.ram[PPU_MASK_SHADOW] = (self.hw.ram[PPU_MASK_SHADOW] & 7) | 24;
            self.hw.video.write(1, self.hw.ram[PPU_MASK_SHADOW]);
            self.hw.video.read(2);
            if self.hw.ram[QUEUE_READ] == 0 {
                self.upload_queue()?
            }
        }
        self.apply_scroll();
        if self.hw.ram[CHR_DIRTY] != 0 {
            self.hw.select_bank(0);
            for i in 0..6 {
                self.hw.video.banks[i] = self.hw.ram[CHR_BANKS + i];
            }
            self.hw.video.backdrop = self.hw.video.next_backdrop;
            self.hw.ram[CHR_DIRTY] = 0;
        }
        Ok(())
    }
    pub(super) fn scroll_camera(&mut self) -> Result<(), String> {
        self.hw.ram[SCROLL_X] = self.hw.ram[CAMERA_XLO];
        match self.hw.ram[VERTICAL_WRAP] {
            0 => self.hw.ram[CAMERA_YLO] = 0,
            128.. => self.hw.vertical_camera(),
            _ => {}
        }
        let y = self.hw.ram[CAMERA_YLO];
        self.reg.x = if y == 0 { 239 } else { y - 1 };
        self.hw.ram[SCROLL_Y] = self.reg.x;
        self.reg.a = self.hw.ram[CAMERA_XHI] >> 1;
        self.hw.ram[PPU_CTRL_SHADOW] = self
            .reg
            .nz((self.hw.ram[PPU_CTRL_SHADOW] & !1) | (self.hw.ram[CAMERA_XHI] & 1));
        self.reg.carry = false;
        Ok(())
    }
    /// Animate background tiles by stepping a pattern bank with the camera.
    pub(super) fn scroll_effect(&mut self) -> Result<(), String> {
        // The wide view stops at the ends of a stage before the camera does.
        // Its background has to stop too, so it gets a position of its own.
        let mut wide = None;
        if let Some(center) = self.hw.wide_center() {
            let saved = (self.hw.ram, self.reg);
            self.hw.ram[SCROLL_X] = center as u8;
            self.step_background()?;
            wide = Some(self.hw.ram[CHR_BANKS + 1]);
            (self.hw.ram, self.reg) = saved;
        }
        self.step_background()?;
        let bank = self.hw.ram[CHR_BANKS + 1];
        self.hw.video.next_backdrop = [bank, wide.unwrap_or(bank)];
        Ok(())
    }
    fn step_background(&mut self) -> Result<(), String> {
        let r = &mut self.hw.ram;
        let bank = match u16::from_le_bytes([r[SCROLL_HANDLER_PTR], r[SCROLL_HANDLER_PTR + 1]]) {
            at::SCROLL_EFFECTS_00 => 0x80 | (r[SCROLL_X] & 0x3e),
            at::SCROLL_EFFECTS_05 => 0xc0 | (r[SCROLL_Y] & 0x1e),
            at::SCROLL_EFFECTS_0D => 0xc0 | (r[SCROLL_X] & 0x3e),
            handler => {
                self.reg.a = self.reg.nz(r[SCROLL_X]);
                return self.call(handler, at::MODES_B085);
            }
        };
        r[CHR_BANKS + 1] = bank;
        r[CHR_DIRTY] = 128;
        self.reg.a = self.reg.nz(128);
        Ok(())
    }
    pub(super) fn apply_scroll(&mut self) {
        let h = &mut self.hw;
        h.video.write(0, h.ram[PPU_CTRL_SHADOW]);
        h.video.write(5, h.ram[SCROLL_X]);
        h.video.write(5, h.ram[SCROLL_Y]);
        h.video.camera = h.ptr(CAMERA_XLO);
        self.reg.a = self.reg.nz(h.ram[SCROLL_Y]);
    }
    pub(super) fn fill_nametable(&mut self) {
        let h = &mut self.hw;
        h.video.columns = [None; 32];
        h.video.write(6, h.ram[WORK61]);
        h.video.write(6, 0);
        for _ in 0..960 {
            h.video.write(7, h.ram[FILL_TILE])
        }
        self.reg.a = h.ram[FILL_TILE];
        self.reg.x = 192;
        self.reg.y = 3;
        self.reg.compare(192, 192);
    }
    pub(super) fn upload_queue(&mut self) -> Result<(), String> {
        let h = &mut self.hw;
        let mut pos = h.ram[QUEUE_READ] as usize;
        for _ in 0..128 {
            let command = h.ram[VRAM_QUEUE + pos];
            match command {
                0 => {
                    h.ram[QUEUE_WRITE] = 0;
                    h.ram[QUEUE_READ] = self.reg.nz((pos as u8).wrapping_add(1));
                    self.reg.a = 0;
                    self.reg.x = pos as u8;
                    self.reg.y = 0;
                    self.reg.carry = false;
                    return Ok(());
                }
                1 => {
                    h.video.write(6, 63);
                    h.video.write(6, 0);
                    for &color in h.ram[..32].iter().rev() {
                        h.video.write(7, color)
                    }
                    for a in [63, 0, 0, 0] {
                        h.video.write(6, a)
                    }
                    h.ram[PALETTE_PENDING] = 0;
                    pos += 1;
                }
                2 => {
                    let hi = h.ram[VRAM_QUEUE + 1];
                    let lo = h.ram[VRAM_QUEUE + 2];
                    h.ram[ATTRIBUTE_PTR + 1] = hi;
                    h.ram[ATTRIBUTE_PTR] = lo.wrapping_add(1);
                    h.video.write(0, 12);
                    for column in 0..2 {
                        h.video.write(6, hi);
                        h.video.write(6, lo.wrapping_add(column));
                        let start = VRAM_QUEUE + 3 + column as usize * 32;
                        for &tile in &h.ram[start..start + 30] {
                            h.video.write(7, tile)
                        }
                    }
                    h.video.write(0, h.ram[PPU_CTRL_SHADOW]);
                    let place = usize::from((hi & 4) << 2 | (lo & 31) >> 1);
                    h.video.columns[place] = h.video.queued;
                    pos += 67;
                }
                3 | 4 => {
                    h.video.write(6, h.ram[VRAM_QUEUE + 1 + pos]);
                    h.video.write(6, h.ram[VRAM_QUEUE + 2 + pos]);
                    pos += 3;
                    let count = if command == 4 {
                        let n = h.ram[VRAM_QUEUE + pos] as usize;
                        pos += 1;
                        n
                    } else {
                        h.ram[VRAM_QUEUE + pos..SPRITE_ATTRIBUTE_BUFFER + 48]
                            .iter()
                            .position(|&x| x == 255)
                            .ok_or("Missing video terminator")?
                    };
                    for &tile in &h.ram[VRAM_QUEUE + pos..VRAM_QUEUE + pos + count] {
                        h.video.write(7, tile)
                    }
                    pos += count + usize::from(command == 3);
                }
                5 => {
                    h.ram[VRAM_QUEUE] = 1;
                    h.ram[VRAM_QUEUE + 1] = 0;
                    h.ram[QUEUE_WRITE] = 1;
                    h.ram[QUEUE_READ] = 0;
                    self.reg.y = 10;
                    self.reg.x = pos as u8;
                    self.reg.a = self.reg.nz(0);
                    return Ok(());
                }
                _ => return Err(format!("Unknown video command {command} at {pos}")),
            }
            if pos > 255 {
                return Err("Video queue overflow".into());
            }
        }
        Err("Unterminated video queue".into())
    }
}
