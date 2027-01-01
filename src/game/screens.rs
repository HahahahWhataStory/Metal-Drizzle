//! Screens with text: stage names, game over, the bonus and the passwords. Each
//! is a list of commands that draw and wait.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

/// Where the character set has its digits.
const DIGITS: u8 = 0xe0;
const END: u8 = 0xff;
pub(super) const STAGE_NAME: u8 = 0;
pub(super) const GAME_OVER: u8 = 1;
pub(super) const RED_ALERT: u8 = 2;
pub(super) const BONUS: u8 = 3;
pub(super) const ENTER_PASSWORD: u8 = 4;
pub(super) const SHOW_PASSWORD: u8 = 5;

impl Hardware {
    /// Show a screen, and return to the current mode at its end.
    pub(super) fn show_screen(&mut self, number: u8) {
        self.ram[SCREEN_NUMBER] = number;
        let script = self.data.entry(tables::SCREEN_SCRIPTS, number.into());
        self.put_ptr(SCRIPT_PTR, script);
        self.ram[RETURN_MODE] = self.ram[MODE];
        self.ram[RETURN_SUBMODE] = self.ram[SUBMODE];
        self.ram[CAMERA_XHI] = 0x40;
        self.ram[MODE] = mode::SCREEN;
        self.ram[SUBMODE] = 0;
    }
    /// The next byte of the running script.
    pub(super) fn script_byte(&mut self) -> u8 {
        let place = self.ptr(SCRIPT_PTR);
        self.put_ptr(SCRIPT_PTR, place.wrapping_add(1));
        self.read(place)
    }
    /// A value of the game that the script names by its place in memory.
    fn script_value(&mut self) -> u8 {
        let place = u16::from_le_bytes([self.script_byte(), self.script_byte()]);
        self.read(place)
    }
    /// Add the text that follows in the script to the queue, with its end mark.
    pub(super) fn queue_script_text(&mut self) {
        loop {
            let byte = self.script_byte();
            self.queue(&[byte]);
            if byte == END {
                return;
            }
        }
    }
    /// Four colors of a palette that the script names.
    pub(super) fn load_script_colors(&mut self, palettes: usize, palette: u8) {
        let first = (palette ^ 7) << 2;
        for i in 0..4 {
            let color = self.script_byte();
            self.ram[palettes + usize::from(first) + i] = color;
        }
    }
    /// Start a fade that the script continues after. Returns to the script.
    pub(super) fn start_script_fade(&mut self) {
        self.ram[FADE_THROUGH_WHITE] = self.script_byte();
        if self.script_byte() >= 128 {
            self.leave_through_fade();
        } else {
            self.enter_fade_mode();
        }
    }
    pub(super) fn set_script_tiles(&mut self) {
        let window = self.script_byte();
        let bank = self.script_byte();
        self.use_tiles(window.into(), bank);
    }
    /// Write text directly while the picture is off.
    fn write_script_text(&mut self) {
        loop {
            match self.script_byte() {
                END => return,
                tile => self.video.write(7, tile),
            }
        }
    }
    /// Continue the text that was queued last, in place of its end mark.
    fn extend_text(&mut self) {
        self.ram[QUEUE_WRITE] = self.ram[QUEUE_WRITE].wrapping_sub(1);
    }
    /// Fill a page of the background with one tile.
    pub(super) fn fill_from_script(&mut self) {
        let (page, tile) = (self.script_byte(), self.script_byte());
        self.fill_page(page, tile);
    }
    /// Count down until the script goes on.
    pub(super) fn wait_on_screen(&mut self) {
        self.ram[SCRIPT_WAIT] = self.ram[SCRIPT_WAIT].wrapping_sub(1);
        if self.ram[SCRIPT_WAIT] == 0 {
            self.ram[SUBMODE] = 0;
        }
    }
}

impl Machine {
    /// Run the commands of a screen up to the next one that takes time.
    pub(super) fn run_screen(&mut self) {
        loop {
            let h = &mut self.hw;
            match h.script_byte() & 15 {
                0 => {
                    let variable = h.script_byte();
                    if variable < 128 {
                        let value = h.script_byte();
                        h.ram[indexed(SOUND_EFFECT, variable)] = value;
                    }
                    return h.close_queue();
                }
                1 => {
                    h.ram[SUBMODE] = 1;
                    h.ram[SCRIPT_WAIT] = h.script_byte();
                    return;
                }
                2 => h.set_script_tiles(),
                3 => return h.start_script_fade(),
                4 => {
                    h.ram[SCROLL_X] = h.script_byte();
                    h.ram[SCROLL_Y] = h.script_byte();
                    let page = h.script_byte();
                    if page != END {
                        h.show_first_page();
                        h.ram[PPU_CTRL_SHADOW] |= page;
                    }
                }
                5 => {
                    let place = [h.script_byte(), h.script_byte()];
                    h.queue(&[3, place[0], place[1]]);
                    h.queue_script_text();
                }
                6 => {
                    let value = h.script_value();
                    h.extend_text();
                    if value >= 128 {
                        // A blank, or a digit that is ready to be shown.
                        h.queue(&[value & 127]);
                    } else {
                        if value >= 10 {
                            h.queue(&[DIGITS + value / 10]);
                        }
                        h.queue(&[DIGITS + value % 10]);
                    }
                    h.queue(&[END]);
                }
                7 => {
                    h.extend_text();
                    h.queue_script_text();
                }
                8 => match h.script_byte() {
                    END => return self.send_palette(),
                    palette @ 128.. => h.load_script_colors(PALETTE_BACKUP, palette),
                    palette => h.load_script_colors(PALETTE_BUFFER, palette),
                },
                9 => {
                    let tile = h.script_value();
                    h.extend_text();
                    h.queue(&[tile, END]);
                }
                10 => h.blank_picture(),
                11 => h.write_script_text(),
                12 => {
                    let value = h.script_value();
                    if value >= 10 {
                        h.video.write(7, DIGITS + value / 10);
                    }
                    h.video.write(7, DIGITS + value % 10);
                }
                13 => {
                    for _ in 0..2 {
                        let place = h.script_byte();
                        h.video.write(6, place);
                    }
                    h.write_script_text();
                }
                14 => h.fill_from_script(),
                _ => {
                    h.ram[MODE] = h.ram[RETURN_MODE];
                    h.ram[SUBMODE] = h.ram[RETURN_SUBMODE];
                    return;
                }
            }
        }
    }
}
