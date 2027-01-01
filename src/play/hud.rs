//! HUD digits use two adjacent 8x8 tiles per sprite.
use super::cheats::Cheat;
use crate::machine::Machine;
use crate::ram::*;

fn digit(r: &mut [u8], cursor: u8, x: u8, y: u8, n: u8, palette: u8) -> u8 {
    let base = 512 + cursor as usize;
    r[base..base + 4].copy_from_slice(&[y, (n << 1) | 1, palette, x]);
    cursor.wrapping_add(4)
}
fn tick(r: &mut [u8]) -> bool {
    if r[TIMER_DIGITS + 2] == 0 && r[TIMER_DIGITS + 1] < 3 {
        if r[TIMER_DIVIDER] == 1 {
            r[SOUND_EFFECT] = 0x28
        }
        if r[SPRITE_PASS] & 3 == 0 {
            r[TIMER_PALETTE] ^= 1
        }
    } else {
        r[TIMER_PALETTE] = 1
    }
    r[TIMER_DIVIDER] = r[TIMER_DIVIDER].wrapping_sub(1);
    if r[TIMER_DIVIDER] != 0 {
        return true;
    }
    r[TIMER_DIVIDER] = 60;
    for (i, d) in r[TIMER_DIGITS..=TIMER_DIGITS + 2].iter_mut().enumerate() {
        if *d > 0 {
            *d -= 1;
            return true;
        }
        if i == 2 {
            *d = 255;
            return false;
        }
        *d = 9;
    }
    true
}
impl Machine {
    pub(super) fn draw_hud(&mut self, mut cursor: u8, limit: u8) -> u8 {
        let frozen = self.hw.cheating(Cheat::StopTimer);
        let r = &mut self.hw.ram;
        let mut leading = true;
        for i in (0..6).rev() {
            let d = r[SCORE_DIGITS + i];
            leading &= d == 0 && i != 0;
            r[DIGIT_SCRATCH + i] = if leading { 128 } else { d };
        }
        r[SCREEN_X] = r[DIGIT_SCRATCH + 1];
        // Rotate digit priority while preserving the number's screen position.
        let first = r[FIRST_DIGIT];
        r[FIRST_DIGIT] = if first == 0 { 5 } else { first - 1 };
        for offset in 0..6 {
            let i = (first + 6 - offset) % 6;
            let d = r[DIGIT_SCRATCH + i as usize];
            if d < 128 {
                cursor = digit(r, cursor, 56 - 8 * i, 16, d, 1);
                if cursor == limit {
                    return cursor;
                }
            }
        }
        r[WORK61] = cursor;
        let running = r[TIMER_PAUSED] < 128;
        let visible = !running || frozen || tick(r);
        if visible {
            for i in (0..3).rev() {
                let (n, palette) = (r[TIMER_DIGITS + i as usize], r[TIMER_PALETTE]);
                cursor = digit(r, cursor, 32 - i * 8, 208, n, palette);
                if cursor == limit {
                    break;
                }
            }
        }
        if running
            && (!visible || r[TIMER_DIGITS..TIMER_DIGITS + 3] == [0; 3])
            && r[MODE] != mode::LOST_LIFE
        {
            r[MODE] = mode::LOST_LIFE;
            r[SUBMODE] = 0;
            r[NMI_COUNT] = 0;
            r[HEALTH] = 0;
            r[DEFEAT_CAUSE] = 4;
        }
        cursor
    }
    pub(super) fn add_score(&mut self, base: usize) {
        let r = &mut self.hw.ram;
        for i in 0..6 {
            let sum = r[base + i].wrapping_add(r[DIGIT_SCRATCH + i]);
            r[base + i] = if sum >= 10 {
                r[base + i + 1] = r[base + i + 1].wrapping_add(1);
                sum - 10
            } else {
                sum
            };
        }
        self.reg.a = r[base + 5];
        self.reg.x = 6;
        self.reg.compare(6, 6);
    }
    pub(super) fn decimal_digits(&mut self) {
        let r = &mut self.hw.ram;
        let mut n = u32::from_le_bytes([
            r[DECIMAL_INPUT],
            r[DECIMAL_INPUT + 1],
            r[DECIMAL_INPUT + 2],
            0,
        ]);
        for (i, power) in [100000, 10000, 1000, 100, 10, 1].into_iter().enumerate() {
            r[DECIMAL_DIGITS + i] = (n / power) as u8;
            n %= power;
        }
        r[DECIMAL_INPUT] = r[DECIMAL_DIGITS + 5];
        r[DECIMAL_INPUT + 1] = 0;
        r[DECIMAL_INPUT + 2] = 0;
        self.reg.x = 255;
        self.reg.carry = false;
        self.reg.a = self.reg.nz(r[DECIMAL_DIGITS + 5]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_borrows_across_digits() {
        let mut ram = [0; RAM_SIZE];
        ram[TIMER_DIGITS..=TIMER_DIVIDER].copy_from_slice(&[0, 0, 1, 1]);
        assert!(tick(&mut ram));
        assert_eq!(ram[TIMER_DIGITS..=TIMER_DIVIDER], [9, 9, 0, 60]);
    }
}
