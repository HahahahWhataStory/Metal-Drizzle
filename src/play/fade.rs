//! Fixed-bank palette fades. Each step moves every color one brightness row,
//! so a fade takes at most four uploads and ends when nothing changes.
use crate::machine::Hardware;
use crate::ram::*;

const BLACK: u8 = 0x0f;
const WHITE: u8 = 0x20;
const STEP_FRAMES: u8 = 6;

fn leave(color: u8, white: bool) -> u8 {
    match (white, color) {
        (false, BLACK) | (false, ..=0x0f) => BLACK,
        (false, _) => color - 16,
        (true, WHITE | 0x30..) => WHITE,
        (true, BLACK) => 0,
        (true, _) => color + 16,
    }
}

fn approach(color: u8, target: u8, white: bool) -> u8 {
    if color == target {
        return color;
    }
    match (white, color) {
        (false, BLACK) => target & 15,
        (false, _) => color.wrapping_add(16),
        // Blacks and grays have no bright version of their own hue.
        (true, WHITE) if target != BLACK && target & 15 != 0 => (target & 15) | 0x30,
        (true, ..=0x0f) => BLACK,
        (true, _) => color - 16,
    }
}

impl Hardware {
    /// Advance a fade. Returns true when the new palette needs an upload.
    pub(super) fn fade(&mut self, entering: bool) -> bool {
        let r = &mut self.ram;
        r[FADE_COUNTDOWN] = r[FADE_COUNTDOWN].wrapping_sub(1);
        if r[FADE_COUNTDOWN] != 0 {
            r[FADE_CHANGED] = 31;
            return false;
        }
        let white = r[FADE_THROUGH_WHITE] >= 128;
        r[FADE_CHANGED] = 0;
        for i in 0..32 {
            let next = if entering {
                approach(r[i], r[PALETTE_BACKUP + i], white)
            } else {
                leave(r[i], white)
            };
            if next != r[i] || (entering && r[i] != r[PALETTE_BACKUP + i]) {
                r[FADE_CHANGED] += 1;
            }
            r[i] = next;
        }
        r[FADE_COUNTDOWN] = STEP_FRAMES;
        true
    }
    pub(super) fn enter_fade_mode(&mut self) {
        let r = &mut self.ram;
        r.copy_within(MODE..HANDLER_PTR, SAVED_MODE);
        r[MODE] = mode::FADE;
        r[SUBMODE] = 0;
        r[FADE_CHANGED] = 3;
    }
    /// Return to the mode that requested the fade once all colors settle.
    pub(super) fn finish_fade(&mut self) {
        if self.ram[FADE_CHANGED] == 0 {
            self.ram.copy_within(SAVED_MODE..SAVED_SUBMODE + 1, MODE);
        }
    }
    pub(super) fn queue_palette(&mut self) {
        let r = &mut self.ram;
        let end = r[QUEUE_WRITE].wrapping_add(1);
        r[short(VRAM_QUEUE, r[QUEUE_WRITE])] = 1;
        r[PALETTE_PENDING] = 128;
        r[QUEUE_WRITE] = end;
        r[short(VRAM_QUEUE, end)] = 0;
        r[QUEUE_READ] = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_directions_settle() {
        for white in [false, true] {
            for target in 0..0x40 {
                let mut color = target;
                for _ in 0..4 {
                    color = leave(color, white);
                }
                assert_eq!(color, if white { WHITE } else { BLACK });
                // Black aliases and bright gray never settle, as on the cartridge.
                if target & 15 < 13 && target != 0x30 {
                    for _ in 0..5 {
                        color = approach(color, target, white);
                    }
                    assert_eq!(color, target, "white {white}");
                }
            }
        }
    }
}
