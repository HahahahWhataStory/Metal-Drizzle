//! Positions live in parallel low/high arrays shared with the object handlers.
use super::terrain::Axis;
use crate::ram::*;
use crate::{machine::Hardware, tables};

impl Hardware {
    pub(super) fn object_position(&self, slot: usize) -> (u16, u16) {
        let coord = |base: usize| {
            u16::from_le_bytes([self.ram[base + slot], self.ram[base + slot + OBJECT_SLOTS]])
        };
        (coord(OBJ_XLO), coord(OBJ_YLO))
    }
    /// Make a slot live at the origin with cleared motion and animation.
    pub(super) fn reset_object(&mut self, slot: usize) {
        for field in [
            OBJ_YHI,
            OBJ_XHI,
            OBJ_POSE,
            OBJ_FRAME,
            VELOCITY_X,
            VELOCITY_Y,
            JUMP_TIME,
            OBJ_STATE,
            OBJ_PHASE,
            OBJ_DELAY,
            OBJ_TIMER,
            OBJ_FLASH_COUNTER,
        ] {
            self.ram[field + slot] = 0;
        }
        for field in [ANIMATING, OBJ_ACTIVE, VISIBLE] {
            self.ram[field + slot] = 128;
        }
    }
    pub(super) fn set_object_x(&mut self, slot: usize, x: u16) {
        self.set_axis(OBJ_XLO, slot, x);
    }
    pub(super) fn set_object_y(&mut self, slot: usize, y: u16) {
        self.set_axis(OBJ_YLO, slot, y);
    }
    fn set_axis(&mut self, axis: usize, slot: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.ram[axis + slot] = lo;
        self.ram[axis + slot + OBJECT_SLOTS] = hi;
    }
}

pub(super) fn vertical_step(y: u8, speed: i8) -> u8 {
    let next = y.wrapping_add_signed(speed);
    if next < 240 {
        next
    } else if speed < 0 {
        next.wrapping_add(240)
    } else {
        next - 240
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Bounds {
    pub(super) left: u16,
    pub(super) top: u16,
    pub(super) right: u16,
    pub(super) bottom: u16,
}
impl Bounds {
    fn from_pose(
        (x, y): (u16, u16),
        [dx, dy, width, height]: [u8; 4],
        flip: bool,
        wrap: bool,
    ) -> Self {
        let left = x.wrapping_add(u16::from(dx));
        let right = left.wrapping_add(u16::from(width));
        let start = if wrap { y & 255 } else { y };
        let top = start.wrapping_add(if flip { 0 } else { u16::from(dy) });
        let bottom = top.wrapping_add(u16::from(height));
        let normalize = |v: u16| if wrap { v % 240 } else { v };
        Self {
            left,
            top: normalize(top),
            right,
            bottom: normalize(bottom),
        }
    }
}

impl Hardware {
    pub(super) fn update_bounds(&mut self, slot: usize) {
        let bounds = Bounds::from_pose(
            self.object_position(slot),
            self.ram[BOX_DX..=BOX_HEIGHT].try_into().unwrap(),
            self.ram[OBJ_RENDER_FLAGS + slot] >= 128,
            self.ram[VERTICAL_WRAP] != 0,
        );
        self.put_ptr(PLAYER_LEFT, bounds.left);
        self.put_ptr(PLAYER_TOP, bounds.top);
        self.put_ptr(PLAYER_RIGHT, bounds.right);
        self.put_ptr(PLAYER_BOTTOM, bounds.bottom);
    }
    pub(super) fn load_bounds(&mut self, slot: usize) {
        let kind = self.ram[OBJ_TYPE + slot];
        if kind >= 128 {
            return;
        }
        self.ram[OBJECT_SLOT] = slot as u8;
        let table = self.data.entry(tables::SPRITES_ROOT, 0);
        let boxes = self.word(table + 2 * u16::from(kind)) + 0x5d;
        // Table offsets are one byte, so a defeated pose of 128 reads entry 0.
        let pose = self.ram[OBJ_POSE + slot].wrapping_mul(4);
        for i in 0..4 {
            self.ram[BOX_DX + usize::from(i)] = self.read(boxes + u16::from(pose.wrapping_add(i)));
        }
        self.update_bounds(slot);
    }
    pub(super) fn move_object(&mut self, slot: usize) {
        self.load_bounds(slot);
        if self.ram[OBJ_ACTIVE + slot] == 0 || (slot >= 4 && self.ram[FREEZE] >= 128) {
            return;
        }
        // Resolve OBJ_XLO before reading vertical speed. Walls can change the next move.
        let dx = self.ram[VELOCITY_X + slot] as i8;
        if dx != 0 {
            if dx < 0 {
                self.ram[STEP_LENGTH] = dx.unsigned_abs()
            }
            let x = self.object_position(slot).0;
            self.set_object_x(slot, x.wrapping_add_signed(dx.into()));
            if self.ram[OBJ_TYPE + slot] < 128 {
                self.update_bounds(slot)
            }
            self.resolve_terrain(slot, Axis::Horizontal);
        }
        let dy = self.ram[VELOCITY_Y + slot] as i8;
        if dy != 0 {
            let y = self.object_position(slot).1;
            if self.ram[VERTICAL_WRAP] == 0 {
                if dy < 0 {
                    self.ram[STEP_LENGTH] = dy.unsigned_abs()
                }
                self.set_object_y(slot, y.wrapping_add_signed(dy.into()));
            } else {
                self.ram[OBJ_YLO + slot] = vertical_step(y as u8, dy);
            }
            if self.ram[OBJ_TYPE + slot] < 128 {
                self.update_bounds(slot)
            }
            self.resolve_terrain(slot, Axis::Vertical);
        }
        let r = &mut self.ram;
        if r[ANIMATING + slot] >= 128 && r[GAME_TICK] & r[ANIMATION_MASK + slot] == 0 {
            r[OBJ_FRAME + slot] = r[OBJ_FRAME + slot].wrapping_add(1) & 7;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn movement_wraps_at_the_screen_seam() {
        assert_eq!(vertical_step(238, 4), 2);
        assert_eq!(vertical_step(0, -1), 239);
    }
    #[test]
    fn bounds_keep_page_carry_and_flip_origin() {
        let shape = [8, 6, 16, 12];
        assert_eq!(
            Bounds::from_pose((253, 235), shape, false, true),
            Bounds {
                left: 261,
                top: 1,
                right: 277,
                bottom: 13
            }
        );
        assert_eq!(Bounds::from_pose((253, 235), shape, true, true).bottom, 7);
        assert_eq!(
            Bounds::from_pose((253, 235), shape, false, false).bottom,
            253
        );
    }
}
