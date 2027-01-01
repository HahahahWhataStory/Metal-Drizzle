//! Slot 1 carries the shield. Slots 2 and 3 hold the two live shots.
use crate::ram::button::*;
use crate::ram::*;
use crate::{machine::Hardware, routines::tables};

fn offset_y(y: u16, delta: i16, wrap: bool) -> u16 {
    if wrap {
        ((y & 255) as i16 + delta).rem_euclid(240) as u16
    } else {
        y.wrapping_add_signed(delta)
    }
}

fn turn(r: &mut [u8]) -> bool {
    if r[FLIPPING_GRAVITY] >= 128 || r[TURNING] < 128 {
        return true;
    }
    r[ANIMATING] = 128;
    if r[PAD1] & (UP | DOWN) == 0 {
        if r[OBJ_POSE] != 2 {
            r[OBJ_POSE] = 2;
            r[OBJ_FRAME] = if r[JUMP_TIME] == 0 { 0 } else { 4 };
            return true;
        }
        // Keep the shield still through the first two frames of a turn.
        if r[OBJ_FRAME] & 3 < 2 {
            return false;
        }
    }
    r[TURNING] &= 64;
    r[OBJ_RENDER_FLAGS] = (r[OBJ_RENDER_FLAGS] & !64) | r[TURNING];
    true
}

fn shield_direction(r: &mut [u8]) -> u8 {
    let pad = r[PAD1];
    let last = r[SHIELD_DIRECTION];
    if pad & DIRECTIONS == 0 {
        r[SHIELD_TURN_DELAY] = 2;
        r[OBJ_STATE + 1] = 0;
    }
    // Update every other tick unless the direction hasn't been initialized.
    if pad & DIRECTIONS != 0 || last == 0 {
        r[SHIELD_TURN_DELAY] = r[SHIELD_TURN_DELAY].wrapping_sub(1);
        if r[SHIELD_TURN_DELAY] == 0 || last == 0 {
            r[SHIELD_TURN_DELAY] = 2;
            if r[OBJ_STATE] != 0 {
                r[OBJ_STATE + 1] = r[OBJ_STATE + 1].saturating_add(1).min(15);
            }
            if r[JUMP_TIME] != 0 || pad & last == 0 || (pad & VERTICAL != 0 && last & VERTICAL == 0)
            {
                r[OBJ_STATE + 1] = 0;
            }
            return [UP, DOWN, LEFT]
                .into_iter()
                .find(|&d| pad & d != 0)
                .unwrap_or(RIGHT);
        }
    }
    last
}

impl Hardware {
    fn place_weapon(&mut self, slot: usize, x: u16, y: u16) {
        self.set_object_x(slot, x);
        self.set_object_y(slot, y);
    }
    pub(super) fn horizontal_shield(&mut self, left: bool) {
        let (x, y) = self.object_position(0);
        let r = &mut self.ram;
        let extension = if r[OBJ_STATE] >= 128 && r[JUMP_TIME] == 0 {
            i16::from(r[OBJ_STATE + 1])
        } else {
            0
        };
        let dx = if left { -4 - extension } else { 28 + extension };
        r[OBJ_POSE + 1] = 0;
        r[OBJ_RENDER_FLAGS + 1] = (r[OBJ_RENDER_FLAGS + 1] & !64) | if left { 64 } else { 0 };
        self.place_weapon(1, x.wrapping_add_signed(dx), y);
    }
    fn update_shield(&mut self) {
        if self.ram[SHIELD] < 128 {
            self.ram[OBJ_XHI + 1] = 128;
            return;
        }
        let direction = shield_direction(&mut self.ram);
        self.ram[SHIELD_DIRECTION] = direction;
        if matches!(direction, UP | DOWN) {
            let (x, y) = self.object_position(0);
            let down = direction == DOWN;
            let r = &mut self.ram;
            r[OBJ_POSE + 1] = 128;
            r[OBJ_RENDER_FLAGS + 1] = if down { 128 } else { 0 };
            let extend = (r[GRAVITY] < 128) == down && r[JUMP_TIME] == 0;
            let distance = if extend {
                i16::from(r[OBJ_STATE + 1])
            } else {
                0
            };
            let dy = if down { 32 + distance } else { -16 - distance };
            let next = offset_y(y, dy, r[VERTICAL_WRAP] != 0);
            self.place_weapon(1, x.wrapping_add(4), next);
            if down {
                return;
            }
        } else {
            self.horizontal_shield(direction == LEFT);
        }
        self.ram[OBJ_ACTIVE + 1] = 128;
        self.ram[OBJ_TYPE + 1] = 0x82;
    }
    pub(super) fn update_weapons(&mut self) {
        if turn(&mut self.ram) {
            self.update_shield();
        }
        if self.ram[GRAVITY_ATTACK_ACTIVE] >= 128
            || self.ram[GAME_TICK] & 1 != 0
            || self.ram[PAD1] & button::B == 0
        {
            return;
        }
        let Some(slot) = (2..=3).find(|&i| self.ram[OBJ_ACTIVE + i] == 0) else {
            return;
        };
        let (x, y) = self.object_position(0);
        let powered = self.ram[WEAPON] >= 128;
        let muzzle = self.table(tables::MUZZLE_HEIGHTS, u16::from(self.ram[GRAVITY] != 0));
        let r = &mut self.ram;
        r[OBJ_TYPE + slot] = 128;
        r[OBJ_DELAY + slot] = 2;
        r[OBJ_STATE + slot] = 0;
        r[OBJ_TIMER + slot] = 20;
        r[COLLISION_FLAGS + slot] = 10;
        let aim = match r[PAD1] & DIRECTIONS {
            0 => r[FACING],
            d => d,
        };
        let center = if powered { 8 } else { 12 };
        let (ox, oy, vx, vy, flip): (u16, i16, i8, i8, u8) = if aim & DOWN != 0 {
            (center, 14, 0, 12, 128)
        } else if aim & UP != 0 {
            (center, -1, 0, -12, 0)
        } else if aim & RIGHT != 0 {
            (14, muzzle.into(), 12, 0, 0)
        } else if aim & LEFT != 0 {
            (10, muzzle.into(), -12, 0, 64)
        } else {
            return;
        };
        r[VELOCITY_X + slot] = vx as u8;
        r[VELOCITY_Y + slot] = vy as u8;
        r[OBJ_RENDER_FLAGS + slot] = flip;
        r[SOUND_EFFECT] = 3 + u8::from(powered);
        r[OBJ_POSE + slot] = if powered { 128 } else { 0 };
        r[OBJ_TYPE + slot] += u8::from(powered);
        r[OBJ_ACTIVE + slot] = 128;
        let row = offset_y(y, oy, r[VERTICAL_WRAP] != 0);
        self.place_weapon(slot, x.wrapping_add(ox), row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shield_changes_direction_after_two_ticks() {
        let mut r = [0; RAM_SIZE];
        r[SHIELD_DIRECTION] = LEFT;
        r[SHIELD_TURN_DELAY] = 2;
        r[PAD1] = UP | RIGHT;
        assert_eq!(shield_direction(&mut r), LEFT);
        assert_eq!(shield_direction(&mut r), UP);
    }
    #[test]
    fn muzzle_crosses_the_vertical_seam() {
        assert_eq!(offset_y(0, -1, true), 239);
        assert_eq!(offset_y(0, -1, false), 65535);
        assert_eq!(offset_y(232, 14, true), 6);
    }
}
