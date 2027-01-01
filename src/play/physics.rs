//! Jump and gravity reversal, plus the shared level collision grid.
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::tables,
};

const JUMP: u8 = button::A;
const COLUMNS: u16 = 20;
const OUTSIDE: u16 = 0x111;

pub(super) fn collision_address(x: u16, y: u8, last_page: u8) -> u16 {
    let page = (x >> 8) as u8;
    if page >= 128 || page > last_page {
        return OUTSIDE;
    }
    // The map streams through a circular buffer of 16-pixel cells.
    let column = ((x >> 4) & 255) % COLUMNS;
    COLLISION_GRID as u16 + u16::from(y >> 4) * COLUMNS + column
}

fn next_jump_time(age: u8, pressed: bool, held: bool) -> u8 {
    match age {
        0 if !pressed || held => 0,
        1..=15 if !pressed => 16,
        _ => age.saturating_add(1).min(49),
    }
}

fn reverse_gravity(r: &mut [u8]) {
    // The pause-menu option swaps which direction requests each orientation.
    let inverted = (r[GRAVITY_CONTROL] ^ r[GRAVITY]) & 128 != 0;
    let chord = JUMP | if inverted { DOWN } else { UP };
    if r[PAD1] & chord != chord || r[BUTTON_LATCH] & chord != 0 {
        return;
    }
    r[GRAVITY] = if inverted {
        r[GRAVITY_CONTROL]
    } else {
        r[GRAVITY_CONTROL_INVERSE]
    };
    r[BUTTON_LATCH] |= UP | DOWN | JUMP;
    r[JUMP_TIME] = 26;
    r[OBJ_POSE] = if r[GRAVITY_ATTACK] == 0 {
        4
    } else {
        r[OBJ_PHASE] = 128;
        r[GRAVITY_ATTACK_ACTIVE] = 128;
        5
    };
    r[OBJ_FRAME] = 0;
    r[ANIMATING] = 128;
    r[FLIPPING_GRAVITY] = 128;
    if r[GRAVITY_ATTACK] >= 128 {
        r[SOUND_EFFECT] = 6
    } else {
        r[PRIORITY_SOUND] = 5
    }
}

impl Hardware {
    /// Put the player's own speed back after platform motion has been applied.
    pub(super) fn finish_ride(&mut self) {
        let r = &mut self.ram;
        r[CAMERA_DY] = r[VELOCITY_Y];
        r[VELOCITY_Y] = r[TARGET_DY];
        r[VELOCITY_X] = r[TARGET_DX];
        if r[VERTICAL_WRAP] == 0 {
            return;
        }
        // Looping stages are 240 pixels tall. A page change means a wrap.
        let y = match r[OBJ_YHI] {
            0 => r[OBJ_YLO],
            1..=127 => r[OBJ_YLO].wrapping_add(10),
            _ => r[OBJ_YLO].wrapping_sub(16),
        };
        r[OBJ_YLO] = y % 240;
        r[OBJ_YHI] = 0;
    }
}

impl Machine {
    pub(super) fn collision_cell(&mut self) {
        let x = self.hw.ptr(PROBE_X);
        let y = self.hw.ram[PROBE_Y];
        let address = collision_address(x, y, self.hw.ram[STAGE_END + 1]);
        self.hw.put_ptr(COLLISION_CELL_PTR, address);
        // Translated callers still consume the row index and high byte.
        if address == OUTSIDE {
            self.reg.carry = true;
            self.reg.a = self.reg.nz(0x11);
        } else {
            self.reg.y = (y >> 4) * 2;
            self.reg.carry = false;
            self.reg.a = self.reg.nz((address >> 8) as u8);
        }
    }
    pub(super) fn apply_gravity(&mut self) {
        reverse_gravity(&mut self.hw.ram);
        let age = self.hw.ram[JUMP_TIME];
        let gravity = self.hw.ram[GRAVITY];
        let table = if gravity < 128 {
            tables::JUMP_HEIGHTS
        } else {
            tables::JUMP_HEIGHTS_FLIPPED
        };
        let delta = self.hw.table(table, age.into());
        let (velocity, carry) = self.hw.ram[VELOCITY_Y].overflowing_add(delta);
        self.hw.ram[VELOCITY_Y] = velocity;
        self.reg.x = age;
        self.reg.y = gravity;
        self.reg.a = self.reg.nz(velocity);
        self.reg.carry = carry;
    }
    pub(super) fn advance_jump(&mut self) {
        let r = &mut self.hw.ram;
        let pressed = r[PAD1] & JUMP != 0;
        r[JUMP_TIME] = next_jump_time(r[JUMP_TIME], pressed, r[BUTTON_LATCH] & JUMP != 0);
        r[BUTTON_LATCH] = (r[BUTTON_LATCH] & !JUMP) | (r[PAD1] & JUMP);
        self.reg.x = r[JUMP_TIME];
        self.reg.a = r[PAD1] >> 1;
        self.reg.nz(r[BUTTON_LATCH]);
        self.reg.carry = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring_wraps_and_rejects_outside_pages() {
        assert_eq!(collision_address(319, 15, 2), COLLISION_GRID as u16 + 19);
        assert_eq!(collision_address(320, 16, 2), COLLISION_GRID as u16 + 20);
        assert_eq!(collision_address(768, 0, 2), OUTSIDE);
        assert_eq!(collision_address(u16::MAX, 0, 255), OUTSIDE);
    }
    #[test]
    fn release_shortens_jump_and_holding_does_not_retrigger() {
        assert_eq!(next_jump_time(0, true, false), 1);
        assert_eq!(next_jump_time(0, true, true), 0);
        assert_eq!(next_jump_time(4, false, true), 16);
        assert_eq!(next_jump_time(49, true, true), 49);
    }
    #[test]
    fn reversal_requires_a_fresh_chord() {
        let mut r = [0; RAM_SIZE];
        r[GRAVITY_CONTROL_INVERSE] = 128;
        r[PAD1] = UP | JUMP;
        reverse_gravity(&mut r);
        assert_eq!((r[GRAVITY], r[JUMP_TIME]), (128, 26));
        r[PAD1] = DOWN | JUMP;
        reverse_gravity(&mut r);
        assert_eq!(r[GRAVITY], 128);
        r[BUTTON_LATCH] = 0;
        reverse_gravity(&mut r);
        assert_eq!(r[GRAVITY], 0);
    }
}
