//! Player movement and terrain. Probe coordinates stay in shared RAM because
//! moving platforms and object handlers reuse the last collision result.
use super::objects::vertical_step;
use super::physics::collision_address;
use crate::ram::button::*;
use crate::ram::*;
use crate::{machine::Hardware, routines::tables};

const FALLING: u8 = 26;

#[derive(Clone, Copy)]
struct Edges {
    left: u16,
    right: u16,
    head: u16,
    feet: u16,
}

#[derive(Clone, Copy, PartialEq)]
enum Probe {
    Feet,
    Head,
    Platform,
}

pub(super) fn tile_boundary(position: u16, speed: i8) -> u16 {
    match speed.cmp(&0) {
        std::cmp::Ordering::Less => (position | 15).wrapping_add(1),
        std::cmp::Ordering::Greater => (position & !15).wrapping_sub(1),
        std::cmp::Ordering::Equal => position,
    }
}

fn running_speed(fraction: &mut u8, right: bool) -> i8 {
    // Both directions use the same half-pixel accumulator.
    let (next, carry) = fraction.overflowing_add(128);
    *fraction = next;
    if right {
        1 + i8::from(carry)
    } else {
        -2 + i8::from(carry)
    }
}

fn hurt(r: &mut [u8], crushed: bool) {
    if crushed {
        r[HEALTH] = 0;
    } else if r[OBJ_DELAY] >= 128 {
        return;
    } else if r[OBJ_TIMER] >= 128 {
        r[OBJ_RENDER_FLAGS] = (r[OBJ_RENDER_FLAGS] & 0xf0) | 1;
        return;
    }
    if r[HEALTH] != 0 {
        r[OBJ_DELAY] = 128;
        r[OBJ_ACTIVE] = 128;
        r.copy_within(MODE..HANDLER_PTR, SAVED_MODE);
        r[SLOT_ZERO_MASK] = 0;
        r[ATTACKER] = 0;
    } else {
        r[PRIORITY_SOUND] = 8;
    }
    r[MODE] = mode::LOST_LIFE;
    r[DEFEAT_CAUSE] = 2;
    r[SUBMODE] = 0;
    r[NMI_COUNT] = 0;
}

impl Hardware {
    fn edges(&mut self, inverted: bool) -> Edges {
        let i = u16::from(inverted);
        let x = self.object_position(0).0;
        Edges {
            left: x.wrapping_add(self.table(tables::PLAYER_EDGES, i).into()),
            right: x.wrapping_add(self.table(tables::PLAYER_EDGES, i + 4).into()),
            head: self.table(tables::PLAYER_EDGES, i + 2).into(),
            feet: self.table(tables::PLAYER_EDGES, i + 6).into(),
        }
    }
    fn terrain(&mut self, x: u16, y: u16) -> u8 {
        self.put_ptr(PROBE_X, x);
        self.put_ptr(PROBE_Y, y);
        if y > 255 {
            return 0;
        }
        let address = collision_address(x, y as u8, self.ram[STAGE_END + 1]);
        self.put_ptr(COLLISION_CELL_PTR, address);
        self.ram[address as usize]
    }
    pub(super) fn walk(&mut self) {
        let (x, _) = self.object_position(0);
        let end = self.ptr(STAGE_END);
        let r = &mut self.ram;
        r[PLAYER_DRIFT] = 0;
        r[OBJ_STATE] = 0;
        let down = if r[GRAVITY] >= 128 { 16 } else { 32 };
        if r[JUMP_TIME] == 0 && r[PAD1] & down != 0 {
            return;
        }
        if r[PAD1] & SIDEWAYS == 0 {
            r[OBJ_STATE] = 128;
            return;
        }
        let right = r[PAD1] & RIGHT != 0;
        r[FACING] = if right { RIGHT } else { LEFT };
        if (r[TURNING] & 64 != 0) == right {
            r[TURNING] = if right { 128 } else { 192 };
        }
        if r[OBJ_POSE] != 3 || r[OBJ_FRAME] >= 4 {
            r[VELOCITY_X] = running_speed(&mut r[RUN_FRACTION], right) as u8;
        }
        r[PLAYER_DRIFT] = r[VELOCITY_X];
        let speed = r[VELOCITY_X] as i8;
        let next = if speed < 0 {
            if x < u16::from(speed.unsigned_abs()) {
                r[CAMERA_X_FRACTION] = 0;
            }
            x.saturating_add_signed(speed.into())
        } else {
            x.wrapping_add(speed as u16).min(end)
        };
        self.set_object_x(0, next);
    }
    pub(super) fn move_vertically(&mut self) {
        let y = self.object_position(0).1;
        let speed = self.ram[VELOCITY_Y] as i8;
        if speed == 0 {
            return;
        }
        if self.ram[VERTICAL_WRAP] != 0 {
            self.ram[OBJ_YLO] = vertical_step(y as u8, speed);
        } else {
            if speed < 0 {
                self.ram[STEP_LENGTH] = speed.unsigned_abs();
            }
            let next = y.wrapping_add_signed(speed.into());
            self.set_object_y(0, next);
        }
    }
    pub(super) fn check_support(&mut self) {
        let inverted = self.ram[GRAVITY] >= 128;
        let edges = self.edges(inverted);
        let y = self.object_position(0).1;
        let r = &mut self.ram;
        r[GRAVITY_ATTACK_ACTIVE] = 0;
        r[OBJ_PHASE] = 0;
        r[SUPPORT_TILES] = 0;
        if r[PAD1] & DIRECTIONS == 0
            && r[TURNING] < 128
            && (r[OBJ_POSE] != 7 || r[OBJ_FRAME] == 3 || r[OBJ_FRAME] >= 6)
        {
            r[OBJ_POSE] = 7;
            r[OBJ_FRAME] = 0;
            r[ANIMATING] = 128;
        }
        r[CONTACT] |= if inverted { 16 } else { 32 };
        let hazard = if inverted { 2 } else { 4 };
        r[HAZARD] = hazard;
        let step = if inverted { -1 } else { 1 };
        let row = if r[VERTICAL_WRAP] != 0 {
            (u16::from(vertical_step(y as u8, step)) + edges.feet) % 240
        } else {
            y.wrapping_add_signed(step.into()).wrapping_add(edges.feet)
        };
        self.put_ptr(WORK7B, edges.left);
        let mut flags = 0;
        for x in edges.columns() {
            let tile = self.terrain(x, row & 255);

            self.ram[SUPPORT_TILES] += tile >> 7;
            flags |= tile;
        }
        self.ram[PROBE_Y + 1] = (row >> 8) as u8;
        if flags & hazard != 0 {
            hurt(&mut self.ram, false);
        }
        if self.ram[SUPPORT_TILES] == 0 {
            self.ram[JUMP_TIME] = FALLING;
        }
    }
    fn wall_at(&mut self, x: u16, edges: Edges) -> bool {
        let wrap = self.ram[VERTICAL_WRAP] != 0;
        let y = self.object_position(0).1;
        let base = if wrap { y & 255 } else { y };
        let head = base.wrapping_add(edges.head);
        self.put_ptr(WORK7B + 2, head);
        // Keep unwrapped endpoints for the midpoint across the 240-line seam.
        let feet = base.wrapping_add(edges.feet);
        for row in [head, feet] {
            self.ram[FILL_TILE] = u8::from(wrap && row >= 240);
            if self.terrain(x, if wrap { row % 240 } else { row }) & 0xe0 == 0xe0 {
                return true;
            }
        }
        let sum = head.wrapping_add(feet);
        if sum >= 512 {
            self.put_ptr(PROBE_Y, sum);
            return false;
        }
        let middle = if wrap { (sum / 2) % 240 } else { sum / 2 };
        self.terrain(x, middle) & 0xe0 == 0xe0
    }
    pub(super) fn check_wall(&mut self, right: bool) {
        let edges = self.edges(self.ram[GRAVITY] >= 128);
        let x = if right { edges.right } else { edges.left };
        if !self.wall_at(x, edges) {
            return;
        }
        let speed = self.ram[VELOCITY_X] as i8;
        if speed == 0 {
            return;
        }
        let boundary = tile_boundary(x, speed);
        self.ram[WORK5F] = if speed < 0 {
            speed as u8 | 0xf0
        } else {
            speed as u8
        };
        // Test penetration within this tile, including the $FFFF/$0000 seam.
        let crossed = if speed < 0 {
            (x as u8 | 0xf0) >= self.ram[WORK5F]
        } else {
            (x & 15) < speed as u16
        };
        if !crossed {
            return;
        }
        self.ram[OBJ_STATE] = 128;
        self.put_ptr(PROBE_X, boundary);
        self.ram[VELOCITY_X] = 0;
        let side = if right { RIGHT } else { LEFT };
        if self.ram[CONTACT] & (side ^ 192) != 0 {
            hurt(&mut self.ram, true);
            return;
        }
        self.ram[CONTACT] |= side;
        let origin = self.object_position(0).0;
        let next = origin.wrapping_add(boundary.wrapping_sub(x));
        self.set_object_x(0, next);
    }
}
impl Edges {
    fn columns(self) -> [u16; 3] {
        [
            self.left,
            self.right,
            self.left.wrapping_add(self.right) / 2,
        ]
    }
}

impl Hardware {
    fn snap_vertical(&mut self, row: u16) -> bool {
        let speed = self.ram[VELOCITY_Y] as i8;
        self.ram[WORK73] = (row >> 8) as u8;
        self.ram[WORK72] = row as u8;
        let mut snapped = tile_boundary(row, speed);
        let reached = if self.ram[VERTICAL_WRAP] != 0 {
            self.ram[STEP_LENGTH] = speed.unsigned_abs();
            snapped = snapped.wrapping_add(240) % 240;
            let distance = if speed < 0 {
                snapped + 240 - row
            } else {
                row + 240 - snapped
            };
            distance % 240 <= u16::from(speed.unsigned_abs())
        } else {
            let delta = row.wrapping_sub(snapped) as u8;
            if speed < 0 {
                delta >= speed as u8
            } else {
                delta <= speed as u8
            }
        };
        if reached {
            self.put_ptr(PROBE_Y, snapped);
        }
        reached
    }
    fn probe_vertical(&mut self, edges: Edges, probe: Probe) -> bool {
        let offset = if probe == Probe::Feet {
            edges.feet
        } else {
            edges.head
        };
        let y = self.object_position(0).1;
        let row = if self.ram[VERTICAL_WRAP] != 0 {
            ((y & 255) + offset) % 240
        } else {
            y.wrapping_add(offset)
        };
        self.put_ptr(PROBE_Y, row);
        if row >= 240 {
            return false;
        }
        self.put_ptr(WORK7B, edges.left);
        let mask = if probe == Probe::Feet {
            128
        } else {
            self.ram[CEILING_MASK]
        };
        for x in edges.columns() {
            let tile = self.terrain(x, row);
            if tile & mask == 0 {
                continue;
            }
            let inverted = self.ram[GRAVITY] >= 128;
            let hazard = match probe {
                Probe::Feet => false,
                Probe::Head => tile & 6 != 0 && (tile & 2 == 0) == inverted,
                Probe::Platform => tile & 6 != 0 && (tile & 4 == 0) == inverted,
            };
            if hazard {
                hurt(&mut self.ram, false);
            }
            if self.snap_vertical(row) {
                return true;
            }
        }
        false
    }
    pub(super) fn check_platform_crush(&mut self) {
        let down = self.ram[PUSH_Y + 1] < 128;
        let edges = self.edges(down);
        let opposite = if down { 16 } else { 32 };
        if self.probe_vertical(edges, Probe::Platform) && self.ram[CONTACT] & opposite != 0 {
            hurt(&mut self.ram, true);
        }
    }
    pub(super) fn check_landing(&mut self) {
        let inverted = self.ram[GRAVITY] >= 128;
        let edges = self.edges(inverted);
        self.ram[CEILING_MASK] = if inverted { 64 } else { 32 };
        let age = self.ram[JUMP_TIME];
        if age != 0 && self.ram[VERTICAL_WRAP] >= 128 {
            let screen_y = (self.ram[OBJ_YLO] as u16 + 240 - self.ram[CAMERA_YLO] as u16) % 240;
            let limit = if self.ram[VELOCITY_Y] >= 128 && screen_y < 88 {
                Some(88)
            } else if self.ram[VELOCITY_Y] < 128 && screen_y >= 120 {
                Some(120)
            } else {
                None
            };
            if let Some(limit) = limit {
                self.ram[CAMERA_YLO] = ((self.ram[OBJ_YLO] as u16 + 240 - limit) % 240) as u8;
            }
        }
        let rising = (1..FALLING).contains(&age);
        if !self.probe_vertical(edges, if rising { Probe::Head } else { Probe::Feet }) {
            return;
        }
        let offset = if rising { edges.head } else { edges.feet };
        let row = self.ptr(PROBE_Y);
        let y = row.wrapping_sub(offset);
        if self.ram[VERTICAL_WRAP] != 0 {
            self.ram[OBJ_YLO] = ((row + 240 - offset) % 240) as u8;
        } else {
            self.set_object_y(0, y);
        }
        self.ram[VELOCITY_Y] = 0;
        match age {
            0 => (),
            1..=30 => self.ram[JUMP_TIME] = 30,
            _ => {
                self.ram[JUMP_TIME] = 0;
                self.ram[SOUND_EFFECT] = 7;
            }
        }
        self.ram[BUTTON_LATCH] &= !VERTICAL;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_motion_is_reversible() {
        let mut fraction = 0;
        assert_eq!(running_speed(&mut fraction, true), 1);
        assert_eq!(running_speed(&mut fraction, true), 2);
        assert_eq!(running_speed(&mut fraction, false), -2);
        assert_eq!(running_speed(&mut fraction, false), -1);
        assert_eq!(fraction, 0);
    }
    #[test]
    fn stop_outside_the_solid_tile() {
        assert_eq!(tile_boundary(256, 2), 255);
        assert_eq!(tile_boundary(255, -1), 256);
        assert_eq!(tile_boundary(0, 1), 65535);
    }
    #[test]
    fn crushing_bypasses_protection() {
        let mut r = [0; RAM_SIZE];
        r[OBJ_TIMER] = 128;
        r[HEALTH] = 1;
        hurt(&mut r, false);
        assert_eq!(r[MODE], mode::PLAY);
        assert_eq!(r[OBJ_RENDER_FLAGS], 1);
        hurt(&mut r, true);
        assert_eq!(r[MODE], mode::LOST_LIFE);
        assert_eq!(r[HEALTH], 0);
    }
}
