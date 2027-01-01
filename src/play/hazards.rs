//! Moving parts of the stages: pistons, gates, the wall of fire and the like.
use super::spawn::wrap_row;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

const FLIP_Y: u8 = 0x80;
const PISTON_DOWN: u8 = 0x3c;
const PISTON_UP: u8 = 0x3d;
const FLARE: u8 = 0x8a;

impl Hardware {
    /// Follow the lower or upper row of the screen in a looping stage.
    pub(super) fn level_out(&mut self, slot: usize) {
        let goal = wrap_row(u16::from(self.ram[CAMERA_YLO]) + 128);
        let y = self.ram[OBJ_YLO + slot];
        let distance = goal.wrapping_sub(y);
        // Take the shorter way, which may lead through the seam.
        self.ram[VELOCITY_Y + slot] = if distance < 128 {
            if goal >= y { distance } else { distance + 240 }
        } else if distance >= 240 {
            distance
        } else {
            distance + 16
        };
    }

    fn animate_mount(&mut self, slot: usize) {
        let (pose, frame) = (self.ram[OBJ_POSE + slot], self.ram[OBJ_FRAME + slot]);
        match (pose, frame) {
            (1, 4) => self.ram[ANIMATING + slot] = 0,
            (2.., 7) => self.ram[OBJ_POSE + slot] = 0,
            _ => {}
        }
    }
    fn retract_piston(&mut self, slot: usize) {
        let r = &mut self.ram;
        let piston = usize::from(r[OBJ_STATE + slot]);
        if piston != 0 {
            r[OBJ_XHI + piston] = 128;
            r[OBJ_STATE + slot] = 0;
            if r[OBJ_POSE + slot] != 0 {
                r[OBJ_POSE + slot] = 2;
                r[ANIMATING + slot] = 128;
            }
        }
        self.animate_mount(slot);
    }
    fn place_piston(&mut self, piston: usize, mount: usize, down: bool) {
        let y = u16::from(self.ram[OBJ_YLO + mount]);
        // The long piston reaches from the other side of the seam.
        self.ram[OBJ_YLO + piston] = wrap_row(y + if down { 32 } else { 240 - 176 });
    }
    pub(super) fn update_piston(&mut self, slot: usize, down: bool) {
        self.place_piston(slot, self.ram[OBJ_STATE + slot].into(), down);
        let r = &mut self.ram;
        let (pose, frame) = (r[OBJ_POSE + slot], r[OBJ_FRAME + slot]);
        // It grows in five steps, and then repeats the last three poses.
        let next = match pose {
            0..5 if frame >= 3 => pose + 1,
            5.. if frame == 0 => match pose.wrapping_add(1) {
                8.. => 5,
                next => next,
            },
            _ => return,
        };
        r[OBJ_POSE + slot] = next;
        r[OBJ_FRAME + slot] = 0;
    }

    /// Two flames that move along with the player, in turns.
    pub(super) fn update_flame(&mut self, slot: usize) {
        let time = self.ram[OBJ_DELAY + slot].wrapping_add(1);
        self.ram[OBJ_DELAY + slot] = time;
        let side = (time & 1) << 1 | self.ram[OBJ_TIMER + slot];
        self.set_screen_row(slot, self.lookup(tables::BARRIER_ROWS, side));
        self.ram[OBJ_RENDER_FLAGS + slot] = self.table(tables::BARRIER_ROWS, u16::from(side) + 4);
        let x = self.object_position(0).0;
        self.set_object_x(slot, x);
        self.ram[OBJ_POSE + slot] = 0;
    }
    pub(super) fn update_conveyor(&mut self, slot: usize) {
        if self.ram[OBJ_STATE + slot] >= 128 {
            let (x, _) = self.object_position(slot);
            if x >= 0x8000 && x & 255 == 0xc0 {
                self.set_object_x(slot, 0x60);
            }
        }
        self.ram[OBJ_POSE + slot] ^= 1;
    }

    /// A gate that opens and closes as gravity changes.
    pub(super) fn update_gate(&mut self, slot: usize, wide: bool) {
        let gravity = self.ram[GRAVITY];
        if gravity != self.ram[OBJ_PHASE + slot] {
            self.ram[OBJ_PHASE + slot] = gravity;
            let (goal, step) = if wide {
                let table = tables::WIDE_GATE;
                let side = gravity << 2 | gravity >> 7;
                (
                    self.lookup(table, side),
                    self.lookup(table, side.wrapping_add(2)),
                )
            } else {
                let number = self.ram[OBJ_TYPE + slot].wrapping_sub(0x48);
                let side = number.wrapping_add(if gravity < 128 { 0 } else { 12 });
                (
                    self.lookup(tables::GATE_GOALS, side),
                    self.lookup(tables::GATE_STEPS, side),
                )
            };
            self.ram[OBJ_DELAY + slot] = goal;
            self.ram[OBJ_TIMER + slot] = step;
            self.ram[COLLISION_FLAGS + slot] = 3;
        }
        let r = &mut self.ram;
        if r[GAME_TICK] & 3 == 0 {
            if r[OBJ_POSE + slot] == r[OBJ_DELAY + slot] {
                // At rest it can be walked on.
                r[COLLISION_FLAGS + slot] = 0x21;
                return;
            }
            r[OBJ_POSE + slot] = r[OBJ_POSE + slot].wrapping_add(r[OBJ_TIMER + slot]);
        }
        let pose = self.ram[OBJ_POSE + slot];
        let flip = self.table(tables::WIDE_GATE, u16::from(pose) + 4);
        let flags = &mut self.ram[OBJ_RENDER_FLAGS + slot];
        *flags = *flags & !FLIP_Y | flip;
    }

    pub(super) fn update_spark(&mut self, slot: usize) {
        if self.ram[OBJ_FRAME + slot] == 6 {
            self.unload_object(slot);
        }
    }
    pub(super) fn update_burst(&mut self, slot: usize) {
        if self.ram[OBJ_FRAME + slot] != 0 && self.ram[OBJ_POSE + slot] & 3 != 3 {
            self.ram[OBJ_POSE + slot] += 1;
            self.ram[OBJ_FRAME + slot] = 0;
        }
    }
    /// The wall that pursues the player destroys all that it overtakes.
    pub(super) fn update_pursuer(&mut self, slot: usize) {
        let pace = u8::from(self.ram[BOSS_ACTIVE] >= 128);
        let step = self.lookup(tables::PURSUER_PACES, pace);
        let (fraction, carry) = self.ram[OBJ_STATE + slot].overflowing_add(step);
        self.ram[OBJ_STATE + slot] = fraction;
        self.shift_x(slot, carry.into());
        let edge = self.object_position(slot).0.wrapping_add(12);
        if edge < 0x8000 {
            for other in 4..OBJECT_SLOTS {
                let behind = self.object_position(other).0 < edge;
                let r = &mut self.ram;
                if r[OBJ_ACTIVE + other] != 0 && behind && r[COLLISION_FLAGS + other] & 1 == 0 {
                    r[OBJ_POSE + other] = 128;
                    r[OBJ_STATE + other] = 1;
                    for field in [OBJ_PHASE, OBJ_DELAY, VELOCITY_X, VELOCITY_Y, OBJ_VARIANT] {
                        r[field + other] = 0;
                    }
                }
            }
        }
        let r = &mut self.ram;
        if r[HALF_SECOND_TICK] >= 128 && r[HALF_SECONDS] == 3 {
            r[HALF_SECONDS] = 0;
            r[SPAWN_PHASE] ^= 128;
        }
    }
    pub(super) fn update_sleeper(&mut self, slot: usize) {
        if self.ram[VISIBLE + slot] >= 128 {
            self.ram[OBJ_ACTIVE + slot] = 128;
        }
        self.stop_object(slot);
    }
}

impl Machine {
    /// The mount of a piston. It works while gravity pulls towards it.
    pub(super) fn update_piston_mount(&mut self, slot: usize, row: u8) {
        self.hw.set_screen_row(slot, row);
        let r = &self.hw.ram;
        if r[OBJ_POSE + slot] >= 128 {
            return self.destroy(slot);
        }
        let down = r[OBJ_RENDER_FLAGS + slot] >= 128;
        if down == (r[GRAVITY] >= 128) {
            self.hw.retract_piston(slot);
        } else if r[OBJ_STATE + slot] != 0 {
            self.hw.animate_mount(slot);
        } else {
            self.extend_piston(slot, down);
        }
    }
    fn extend_piston(&mut self, mount: usize, down: bool) {
        let Ok(piston) = self.release(mount, |h, piston| {
            h.ram[OBJ_TYPE + piston] = if down { PISTON_DOWN } else { PISTON_UP };
            let x = h.object_position(mount).0;
            h.set_object_x(piston, x.wrapping_add(8));
            h.place_piston(piston, mount, down);
        }) else {
            return;
        };
        let r = &mut self.hw.ram;
        r[OBJ_STATE + mount] = piston as u8;
        r[OBJ_STATE + piston] = mount as u8;
        r[OBJ_RENDER_FLAGS + piston] |= r[OBJ_RENDER_FLAGS + mount] & FLIP_Y;
        r[OBJ_POSE + mount] = 1;
        r[OBJ_FRAME + mount] = 0;
    }

    /// One of the explosions that spread over a place.
    pub(super) fn update_debris(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.ram[OBJ_STATE + slot] = 4;
        h.ram[OBJ_PHASE + slot] = 0;
        let number = h.ram[HEALTH + slot];
        h.ram[HEALTH + slot] = number.wrapping_sub(1);
        if h.ram[HEALTH + slot] >= 128 {
            h.ram[OBJ_DELAY + slot] = 0;
        }
        let dx = h.lookup(tables::DEBRIS_PIECE_X, number);
        let dy = u16::from(h.lookup(tables::DEBRIS_PIECE_Y, number));
        h.set_object_x(slot, h.ptr(SPAWN_X).wrapping_add(dx.into()));
        let y = h.ptr(SPAWN_Y);
        if h.ram[VERTICAL_WRAP] < 128 {
            h.set_object_y(slot, y.wrapping_add(dy));
            self.explode(slot);
        } else {
            let [row, page] = y.to_le_bytes();
            h.ram[OBJ_YLO + slot] = wrap_row(u16::from(row) + dy);
            h.ram[OBJ_YHI + slot] = page;
            self.destroy(slot);
            self.hw.ram[OBJ_TYPE + slot] = FLARE;
        }
    }

    /// Energy barriers glow by rotating three colors.
    pub(super) fn update_barrier(&mut self) {
        self.hw.ram[PALETTE_BUFFER + 16..=PALETTE_BUFFER + 18].rotate_left(1);
        self.send_palette();
    }
    /// The same above and below the player in turns.
    pub(super) fn update_double_barrier(&mut self, slot: usize) {
        let h = &mut self.hw;
        let time = h.ram[OBJ_TIMER + slot].wrapping_add(1);
        h.ram[OBJ_TIMER + slot] = time;
        let below = time & 1;
        let flags = &mut h.ram[OBJ_RENDER_FLAGS + slot];
        *flags = *flags & !FLIP_Y | below << 7;
        h.set_screen_row(slot, h.lookup(tables::DOUBLE_BARRIER_ROWS, below));
        self.update_barrier();
    }
}
