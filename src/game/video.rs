use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

/// How the background moves behind the stage. Most effects pick a tile bank
/// with a picture for each place within a tile.
mod backdrop {
    pub const NONE: u8 = 0;
    /// Two sets of pictures that follow the camera sideways.
    pub const SLIDE_X: u8 = 1;
    pub const SLIDE_X_2: u8 = 2;
    /// Follows the camera up and down.
    pub const SLIDE_Y: u8 = 3;
    /// Two sets of pictures for both directions.
    pub const SHIFT_FIRST: u8 = 4;
    pub const SHIFT_SECOND: u8 = 5;
    /// Stands still.
    pub const FIXED: u8 = 6;
    /// Belongs to a stage that scrolls by itself along a path.
    pub const PATH: u8 = 7;
    /// Like the first set, while the stage itself moves up and down.
    pub const SWAY: u8 = 8;
}
/// The effect of each stage.
#[rustfmt::skip]
pub(super) const BACKDROPS: [u8; crate::data::STAGES] = {
    use backdrop::*;
    [
        SLIDE_X, SLIDE_X, FIXED, SHIFT_SECOND, SHIFT_FIRST, SLIDE_Y,
        SLIDE_X, SLIDE_X, NONE, PATH, PATH, PATH,
        PATH, SLIDE_X_2, SLIDE_X_2, NONE, SWAY, SWAY,
        NONE, SLIDE_X, FIXED, SLIDE_X, SLIDE_Y, SLIDE_X,
        NONE, SLIDE_X, PATH, SLIDE_X, NONE, SLIDE_X,
        NONE, SLIDE_X, NONE,
    ]
};

impl Machine {
    /// Queue the palettes. The console idles here while the queue is in use. The
    /// port uploads it right away.
    pub(super) fn send_palette(&mut self) {
        if self.hw.ram[PALETTE_PENDING] >= 128 || self.hw.ram[QUEUE_READ] == 0 {
            self.upload_queue();
        }
        self.hw.queue_palette();
    }
    pub(super) fn upload_queue(&mut self) {
        if let Err(error) = self.hw.send_queue() {
            self.failure = Some(error);
        }
    }
    pub(super) fn present(&mut self) {
        let h = &mut self.hw;
        if h.ram[SKIP_VIDEO] < 128 {
            h.write(0x2003, 0);
            h.write(0x4014, 2);
            h.ram[PPU_MASK_SHADOW] = (h.ram[PPU_MASK_SHADOW] & 7) | 24;
            h.video.write(1, h.ram[PPU_MASK_SHADOW]);
            h.video.read(2);
            if h.ram[QUEUE_READ] == 0 {
                self.upload_queue();
            }
        }
        let h = &mut self.hw;
        h.apply_scroll();
        if h.ram[CHR_DIRTY] != 0 {
            h.video.invert = false;
            h.video
                .banks
                .copy_from_slice(&h.ram[CHR_BANKS..CHR_BANKS + 6]);
            h.video.backdrop = h.video.next_backdrop;
            h.ram[CHR_DIRTY] = 0;
        }
    }
}

impl Hardware {
    pub(super) fn scroll_camera(&mut self) {
        self.ram[SCROLL_X] = self.ram[CAMERA_XLO];
        match self.ram[VERTICAL_WRAP] {
            0 => self.ram[CAMERA_YLO] = 0,
            128.. => self.vertical_camera(),
            _ => {}
        }
        self.follow_row();
        let page = self.ram[CAMERA_XHI] & 1;
        self.ram[PPU_CTRL_SHADOW] = self.ram[PPU_CTRL_SHADOW] & !1 | page;
    }
    /// The background starts one row above the camera.
    fn follow_row(&mut self) {
        self.ram[SCROLL_Y] = self.ram[CAMERA_YLO].checked_sub(1).unwrap_or(239);
    }
    /// Animate background tiles by stepping a pattern bank with the camera.
    pub(super) fn scroll_effect(&mut self) {
        // The wide view stops at the ends of a stage before the camera does.
        // Its background has to stop too, so it gets a position of its own.
        let mut wide = None;
        if let Some(center) = self.wide_center() {
            let saved = self.ram;
            self.ram[SCROLL_X] = center as u8;
            self.step_background();
            wide = Some(self.ram[CHR_BANKS + 1]);
            self.ram = saved;
        }
        self.step_background();
        let bank = self.ram[CHR_BANKS + 1];
        self.video.next_backdrop = [bank, wide.unwrap_or(bank)];
    }
    fn step_background(&mut self) {
        let (x, y) = (self.ram[SCROLL_X], self.ram[SCROLL_Y]);
        let bank = match self.ram[BACKDROP] {
            backdrop::SLIDE_X => 0x80 | x & 0x3e,
            backdrop::FIXED => {
                self.ram[CHR_BANKS] = 4;
                6
            }
            backdrop::SHIFT_SECOND => self.tile_shift(tables::SHIFT_TILES_SECOND),
            backdrop::SHIFT_FIRST => self.tile_shift(tables::SHIFT_TILES_FIRST),
            backdrop::SLIDE_Y => 0xc0 | y & 0x1e,
            backdrop::PATH => {
                let place = self.ram[PATH_DIRECTION] << 4 | self.ram[PATH_X] & 15;
                self.lookup(tables::PATH_TILES, place)
            }
            backdrop::SLIDE_X_2 => 0xc0 | x & 0x3e,
            backdrop::SWAY => {
                self.sway();
                self.tile_shift(tables::SHIFT_TILES_FIRST)
            }
            _ => return,
        };
        self.use_tiles(1, bank);
    }
    /// A picture of the background for each place within a tile.
    fn tile_shift(&self, banks: Table) -> u8 {
        let row = self.lookup(tables::POSE_FRAMES, self.ram[SCROLL_Y] & 7);
        self.lookup(banks, row | (self.ram[SCROLL_X] & 14) >> 1)
    }
    /// In the second loop the stage moves up and down as the player falls.
    fn sway(&mut self) {
        let r = &mut self.ram;
        if r[BOSS_ACTIVE] < 128 {
            return self.sink();
        }
        let flipped = r[GRAVITY] >= 128;
        if r[STAGE_EXIT] == 1 {
            if flipped {
                return self.sink();
            }
            r[CAMERA_Y_FRACTION] ^= 128;
            if r[CAMERA_Y_FRACTION] >= 128 {
                return;
            }
        } else if r[JUMP_TIME] != 0 {
            return;
        } else if flipped {
            r[CAMERA_YLO] = r[CAMERA_YLO].wrapping_add(1) % 240;
            return self.follow_row();
        }
        r[CAMERA_YLO] = r[CAMERA_YLO].checked_sub(1).unwrap_or(239);
        self.follow_row();
    }
    fn sink(&mut self) {
        self.ram[CAMERA_Y_FRACTION] ^= 128;
        if self.ram[CAMERA_Y_FRACTION] < 128 {
            self.ram[CAMERA_YLO] = self.ram[CAMERA_YLO].wrapping_add(1) % 240;
            self.follow_row();
        }
    }
    fn apply_scroll(&mut self) {
        self.video.write(0, self.ram[PPU_CTRL_SHADOW]);
        self.video.write(5, self.ram[SCROLL_X]);
        self.video.write(5, self.ram[SCROLL_Y]);
        self.video.camera = self.ptr(CAMERA_XLO);
    }
    /// Fill a page of the background with one tile.
    pub(super) fn fill_page(&mut self, page: u8, tile: u8) {
        self.video.columns = [None; 32];
        self.video.write(6, page);
        self.video.write(6, 0);
        for _ in 0..960 {
            self.video.write(7, tile);
        }
    }
    /// Carry out the queued changes of the picture.
    fn send_queue(&mut self) -> Result<(), String> {
        let h = self;
        let mut pos = h.ram[QUEUE_READ] as usize;
        for _ in 0..128 {
            let command = h.ram[VRAM_QUEUE + pos];
            match command {
                0 => {
                    h.ram[QUEUE_WRITE] = 0;
                    h.ram[QUEUE_READ] = (pos as u8).wrapping_add(1);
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

impl Hardware {
    /// Turn the picture off until the next screen is ready.
    pub(super) fn blank_picture(&mut self) {
        self.ram[SKIP_VIDEO] = 128;
        self.ram[PPU_MASK_SHADOW] &= 1;
        self.video.write(1, self.ram[PPU_MASK_SHADOW]);
    }
    /// Add to the changes that wait for the picture controller.
    pub(super) fn queue(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            let end = self.ram[QUEUE_WRITE];
            self.ram[short(VRAM_QUEUE, end)] = byte;
            self.ram[QUEUE_WRITE] = end.wrapping_add(1);
        }
    }
    /// Let the picture controller take the queue.
    pub(super) fn close_queue(&mut self) {
        let end = self.ram[QUEUE_WRITE];
        self.ram[short(VRAM_QUEUE, end)] = 0;
        self.ram[QUEUE_READ] = 0;
    }
    pub(super) fn hide_sprites(&mut self) {
        self.ram[OAM_Y..COLLISION_GRID].fill(240);
    }
    /// Use the first page of the background.
    pub(super) fn show_first_page(&mut self) {
        self.ram[PPU_CTRL_SHADOW] &= 0xfc;
    }
}
