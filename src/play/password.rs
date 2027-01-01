//! Pair 5 password grid. Button repeats share a single countdown, so
//! simultaneous presses have to be checked in controller priority order.
use crate::ram::button::*;
use crate::ram::*;
use crate::{machine::Hardware, routines::tables};

fn repeated(r: &mut [u8], button: u8) -> bool {
    r[PASSWORD_BUTTONS + 1] = button;
    r[PASSWORD_BUTTONS] = !button;
    if r[PAD1] & button == 0 {
        r[BUTTON_LATCH] &= !button;
        return false;
    }
    if r[BUTTON_LATCH] & button == 0 {
        r[BUTTON_LATCH] |= button;
        r[KEY_REPEAT] = 16;
        return true;
    }
    r[KEY_REPEAT] = r[KEY_REPEAT].wrapping_sub(1);
    if r[KEY_REPEAT] != 0 {
        return false;
    }
    r[KEY_REPEAT] = 6;
    true
}

impl Hardware {
    /// Move the key cursor to the character already stored at this position.
    /// Blank positions leave the cursor alone and return None.
    pub(super) fn select_character(&mut self) -> Option<u8> {
        let tile = self.ram[COLLISION_GRID + usize::from(self.ram[PASSWORD_POSITION])];
        if tile >= 128 {
            return None;
        }
        let index = (0..32)
            .rev()
            .find(|&n| self.table(tables::PASSWORD_LETTERS, n) == tile);
        if let Some(index) = index {
            self.ram[PASSWORD_KEY] = index as u8;
        }
        Some(index.map_or(255, |n| n as u8))
    }
    /// Slide the grid into view, then wait a second before taking input.
    pub(super) fn password_intro(&mut self) {
        for i in 0..24 {
            self.ram[OAM_Y + i] = self.table(tables::PASSWORD_CURSOR, i as u16);
        }
        let mut step = self.ram[PASSWORD_INTRO_STEP];
        if step == 0 {
            self.ram[PASSWORD_POSITION] = 0;
            // The cartridge reuses the register that held the step, so the
            // first frame scrolls by the selected character instead.
            step = self.select_character().unwrap_or(step);
            self.ram[PRIORITY_SOUND] = 0x25;
        }
        self.ram[PASSWORD_INTRO_STEP] = self.ram[PASSWORD_INTRO_STEP].wrapping_add(1);
        if step < 33 {
            self.ram[SCROLL_X] = self.table(tables::PASSWORD_SCROLL, step.into());
            self.ram[SCROLL_Y] = self.table(tables::PASSWORD_SCROLL, 33 + u16::from(step));
        }
        if step >= 93 {
            self.ram[SUBMODE] = 1;
            self.hide_cursor();
            self.enter_fade_mode();
        }
    }
    pub(super) fn hide_cursor(&mut self) {
        self.ram[OAM_Y..OAM_Y + 24].fill(240);
    }
    fn save_character(&mut self) {
        let tile = self.table(tables::PASSWORD_LETTERS, self.ram[PASSWORD_KEY].into());
        self.ram[COLLISION_GRID + usize::from(self.ram[PASSWORD_POSITION])] = tile;
    }
    pub(super) fn password_input(&mut self) -> bool {
        let r = &mut self.ram;
        for button in [RIGHT, LEFT, DOWN, UP] {
            if repeated(r, button) {
                r[PRIORITY_SOUND] = 0x23;
                let key = r[PASSWORD_KEY];
                r[PASSWORD_KEY] = match button {
                    128 => (key & 16) | (key.wrapping_add(1) & 15),
                    64 => (key & 16) | (key.wrapping_sub(1) & 15),
                    32 => key | 16,
                    _ => key & 15,
                };
            }
        }
        if repeated(r, 8) {
            self.save_character();
            return true;
        }
        if repeated(r, 4) {
            r[PASSWORD_KEY] = 0;
            r[PASSWORD_POSITION] = 0;
        }
        if repeated(r, 2) {
            r[PASSWORD_POSITION] = r[PASSWORD_POSITION].saturating_sub(1);
            self.select_character();
        } else if repeated(r, 1) {
            self.save_character();
            self.ram[PRIORITY_SOUND] = 0x24;
            if self.ram[PASSWORD_POSITION] == 9 {
                self.ram[PASSWORD + 9] = self.ram[COLLISION_GRID + 9];
                return true;
            }
            self.ram[PASSWORD_POSITION] += 1;
            self.select_character();
        }
        self.draw_cursor();
        false
    }

    fn draw_cursor(&mut self) {
        let key = u16::from(self.ram[PASSWORD_KEY]);
        let cursor = if key < 128 { key } else { 0 };
        let digit = u16::from(self.ram[PASSWORD_POSITION]);
        let x = self.table(tables::PASSWORD_KEY_X, cursor);
        let y = self.table(tables::PASSWORD_KEY_Y, cursor);
        let mark = self.table(tables::PASSWORD_MARKS, digit);
        let [hi, lo] = self
            .data
            .entry(tables::PASSWORD_DIGIT_PLACES, digit)
            .to_be_bytes();
        let tile = self.table(tables::PASSWORD_LETTERS, key);
        let r = &mut self.ram;
        let [frame, upper, lower] = [
            r[PASSWORD_CURSOR_TILES],
            r[PASSWORD_CURSOR_TILES + 1],
            r[PASSWORD_CURSOR_TILES + 2],
        ];
        r[OAM_Y..OAM_Y + 16].copy_from_slice(&[
            y,
            frame,
            0,
            x,
            y,
            frame.wrapping_add(2),
            0,
            x.wrapping_add(8),
            143,
            57,
            upper,
            mark,
            143,
            59,
            lower,
            mark,
        ]);
        if r[NMI_COUNT] & 1 == 0 {
            r[PASSWORD_CURSOR_TILES] = (frame | 0x31) ^ 4;
            r[PASSWORD_CURSOR_TILES + 1] ^= 0x23;
        }
        if r[NMI_COUNT] & 7 == 0 {
            r[PASSWORD_CURSOR_TILES + 2] ^= 0x23;
        }
        let start = VRAM_QUEUE + usize::from(r[QUEUE_WRITE]);
        r[start..start + 6].copy_from_slice(&[4, hi, lo, 1, tile, 0]);
        r[QUEUE_WRITE] = r[QUEUE_WRITE].wrapping_add(6);
        r[QUEUE_READ] = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_starts_slow_then_accelerates() {
        let mut r = [0; RAM_SIZE];
        r[PAD1] = LEFT;
        let ticks: Vec<_> = (0..24).filter(|_| repeated(&mut r, 64)).collect();
        assert_eq!(ticks, [0, 16, 22]);
        r[PAD1] = 0;
        assert!(!repeated(&mut r, 64));
        r[PAD1] = LEFT;
        assert!(repeated(&mut r, 64));
    }
}
