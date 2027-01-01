//! The bosses that are made of ordinary objects.
use super::aim::*;
use super::spawn::wrap_row;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

/// The slot of a boss's main part.
const BOSS: usize = 23;
const FLIP_X: u8 = 0x40;
const DRONE: u8 = 0x65;
const EXPLOSION: u8 = 0x83;

// The wandering boss consists of four pieces.
/// Frames are left until the pieces go on with their next step.
const PIECES_WAIT: usize = BOSS_WORK + 5;

// The train drives through four wagons, each with a core.
const CORES_LOST: usize = BOSS_WORK;
const DRONES: usize = BOSS_WORK + 1;
/// The position of the wagon, and how far it has moved.
const WAGON_X: usize = BOSS_WORK + 5;
const WAGON_SCROLL: usize = BOSS_WORK + 7;
/// No part of the background waits to be drawn.
const NO_PART: u8 = 255;
const LAST_CORE: u8 = 4;

/// The size of a speed, in the direction of another one.
fn directed(speed: u8, direction: u8) -> u8 {
    match direction {
        0 => 0,
        _ if (direction >= 128) == (speed >= 128) => speed,
        _ => speed.wrapping_neg(),
    }
}

impl Hardware {
    /// The eye on the back of the boss only moves along.
    pub(super) fn follow_boss(&mut self, slot: usize) {
        for field in [VELOCITY_X, VELOCITY_Y, OBJ_XLO, OBJ_XHI, OBJ_YLO] {
            self.ram[field + slot] = self.ram[field + BOSS];
        }
    }
    /// The cover slides to one side when it is hit, and opens the core.
    fn slide_cover(&mut self, slot: usize) {
        let way = self.ram[OBJ_PHASE + slot];
        if way != 0 {
            let table = tables::COVER_STEPS;
            let place = self.ram[OBJ_STATE + slot].wrapping_add(self.lookup(table, way));
            self.ram[OBJ_STATE + slot] = place;
            if place == self.table(table, u16::from(way) + 3) {
                self.ram[OBJ_PHASE + slot] = 0;
                self.ram[COLLISION_FLAGS + slot] &= !1;
            }
        }
        let r = &mut self.ram;
        if r[HEALTH + slot] != r[OBJ_TIMER + slot] {
            r[OBJ_TIMER + slot] = r[HEALTH + slot];
            r[OBJ_FLASH_COUNTER + BOSS - 2..=OBJ_FLASH_COUNTER + BOSS].fill(6);
            r[OBJ_PHASE + slot] = if r[OBJ_STATE + slot] < 128 { 1 } else { 2 };
            r[COLLISION_FLAGS + slot] |= 1;
        }
    }

    /// Change the direction of a wandering piece at the edge of its area.
    fn bounce(&mut self, slot: usize) {
        let direction = self.lookup(tables::PIECE_BOUNCES, self.ram[OBJ_TIMER + slot]);
        self.ram[OBJ_TIMER + slot] = direction;
        self.ram[OBJ_POSE + slot] ^= 1;
        self.set_flip(slot, self.lookup(tables::PIECE_FLIPS, direction));
        let x = self.lookup(tables::PIECE_SPEED_X, direction);
        let y = self.lookup(tables::PIECE_SPEED_Y, direction);
        let r = &mut self.ram;
        // The speed moves over to the other axis.
        r[VELOCITY_X + slot] = directed(r[SAVED_VELOCITY_Y + slot], x);
        r[VELOCITY_Y + slot] = directed(r[OBJ_DELAY + slot], y);
        self.save_speed(slot);
    }
    fn save_speed(&mut self, slot: usize) {
        self.ram[SAVED_VELOCITY_Y + slot] = self.ram[VELOCITY_Y + slot];
        self.ram[OBJ_DELAY + slot] = self.ram[VELOCITY_X + slot];
    }
    fn change_speed(&mut self, slot: usize, faster: bool) {
        let direction = self.ram[OBJ_TIMER + slot];
        for (speed, saved, table) in [
            (VELOCITY_X, OBJ_DELAY, tables::PIECE_SPEED_X),
            (VELOCITY_Y, SAVED_VELOCITY_Y, tables::PIECE_SPEED_Y),
        ] {
            let change = self.lookup(table, direction);
            let old = self.ram[saved + slot];
            self.ram[speed + slot] = if faster {
                old.wrapping_add(change)
            } else {
                old.wrapping_sub(change)
            };
        }
        self.save_speed(slot);
    }
    /// The table for the second loop or the first one.
    fn by_loop(&self, [first, second]: [Table; 2], index: u8) -> u8 {
        let table = if self.ram[BOSS_ACTIVE] >= 128 {
            second
        } else {
            first
        };
        self.lookup(table, index)
    }
    fn next_step(&mut self, slot: usize, step: u8) {
        self.ram[OBJ_STATE + slot] = step;
        let times = [tables::PIECE_TIMES, tables::PIECE_TIMES_ARMED];
        self.ram[OBJ_PHASE + slot] = self.by_loop(times, step);
    }

    /// The wagon changes its speed at times that depend on the cores.
    fn restart_wagon(&mut self) {
        let core = self.ram[CORES_LOST].wrapping_mul(2);
        self.ram[BOSS_MOVING] = self.lookup(tables::WAGON_RESTARTS, core);
        self.ram[BOSS_TIME] = self.table(tables::WAGON_RESTARTS, u16::from(core) + 1);
    }
    /// The next wagon is complete, or the train has left with the player.
    fn finish_wagon(&mut self) {
        let r = &mut self.ram;
        r[BOSS_PART] = NO_PART;
        r[TIMER_PAUSED] = 128;
        if r[BOSS_SWING] >= 128 {
            r[MODE] = 8;
            r[SUBMODE] = 8;
            return;
        }
        r[BOSS_PHASE] = 128;
        r[PRIORITY_SOUND] = 0x1b;
        r[BOSS_DELAY] = 10;
        r[COLLISION_FLAGS + BOSS] = 2;
    }
    /// Roll the next wagon into view.
    fn pull_wagon(&mut self, slot: usize) {
        const SPEED: u8 = 4;
        self.ram[WAGON_SCROLL] = self.ram[WAGON_SCROLL].wrapping_add(SPEED);
        self.put_ptr(WAGON_X, self.ptr(WAGON_X).wrapping_sub(SPEED.into()));
        self.shift_x(slot, -i16::from(SPEED));
        let r = &mut self.ram;
        r[BOSS_DELAY] = r[BOSS_DELAY].wrapping_sub(1);
        if r[BOSS_DELAY] == 0 {
            r[BOSS_PHASE] = 0;
            r[TIMER_PAUSED] = 0;
        }
    }
    pub(super) fn update_drone(&mut self, slot: usize) {
        if self.ram[OBJ_XHI + slot] != 0 {
            let number = usize::from(self.ram[OBJ_TIMER + slot]);
            self.ram[DRONES + number] = 0;
            self.remove_object(slot);
        }
    }
    /// The train itself, which stays hidden and leads the scene.
    pub(super) fn update_train(&mut self) {
        let r = &mut self.ram;
        r[SCROLL_X] = r[WAGON_SCROLL];
        r[CAMERA_END + 1] = 0;
        r[STAGE_WIDTH] = 1;
        r[STAGE_END..=STAGE_END + 1].copy_from_slice(&[0xe4, 0]);
        if r[BOSS_RETREAT] < 128 {
            r[BOSS_RETREAT] = 128;
            r[HUD_HIDDEN] = 0;
            r[OBJ_YLO + BOSS] = 80;
            self.set_object_x(BOSS, 256);
        }
        if self.ram[BOSS_PART] != NO_PART {
            self.finish_wagon();
            if self.ram[CORES_LOST] == LAST_CORE {
                self.ram[BOSS_DELAY] = 40;
            }
        }
        if self.ram[CORES_LOST] == LAST_CORE {
            self.leave_train();
        }
        self.check_departure();
    }
    fn leave_train(&mut self) {
        let r = &mut self.ram;
        r[MUSIC_REQUEST] = 1;
        if r[BOSS_PHASE] < 128 {
            return;
        }
        r[WAGON_SCROLL] = r[WAGON_SCROLL].wrapping_add(1);
        r[BOSS_DELAY] = r[BOSS_DELAY].wrapping_sub(1);
        if r[BOSS_DELAY] == 0 {
            r[BOSS_PHASE] = 0;
            r[PRIORITY_SOUND] = 0x1c;
            self.defeat_boss();
        }
    }
    /// When the time is over, the train departs with the player.
    fn check_departure(&mut self) {
        let r = &mut self.ram;
        if r[TIMER_DIGITS + 1] != 0 || r[TIMER_DIGITS] != 1 || r[TIMER_DIVIDER] != 1 {
            return;
        }
        r[MUSIC_REQUEST] = 1;
        r[TIMER_DIGITS] = 0;
        r[TIMER_PAUSED] = 128;
        r[BOSS_SWING] = 128;
        r[BOSS_PART] = 6;
        r[TIMER_DIVIDER] = 6;
        r[COLLISION_FLAGS + BOSS] = 5;
        r[BOSS_PHASE] = 64;
        self.restart_wagon();
    }
}

impl Machine {
    /// The cover of the first boss. Its gun opens it every few seconds.
    pub(super) fn update_cover(&mut self, slot: usize) {
        /// Counts the shots while the boss shows its gun.
        const SHOOTING: usize = BOSS_WORK + 1;
        const DONE: u8 = 255;
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            h.defeat_boss();
            h.remove_object(slot);
        }
        let x = h.object_position(BOSS).0;
        h.set_object_x(slot, x.wrapping_add(16));
        let y = u16::from(h.ram[OBJ_YLO + BOSS]) + u16::from(h.ram[OBJ_STATE + slot]);
        h.ram[OBJ_YLO + slot] = wrap_row(y);
        let time = &mut h.ram[OBJ_DELAY + slot];
        *time = time.wrapping_sub(1);
        let due = *time == 0;
        if h.ram[SHOOTING] < 128 {
            h.ram[OBJ_DELAY + slot] = 60;
        } else if due && h.ram[SHOOTING] == DONE {
            h.ram[SHOOTING] = 0;
            h.ram[BOSS_WORK] = 128;
        } else if due {
            h.ram[SHOOTING] = DONE;
            let shot = self.shoot(slot, |h, shot| {
                // The boss stays on the first page.
                h.ram[OBJ_XLO + shot] = h.ram[OBJ_XLO + slot];
                h.ram[OBJ_YLO + shot] = h.ram[OBJ_YLO + slot];
                h.ram[OBJ_POSE + shot] = 5;
                h.launch(shot, h.aim(shot), MEDIUM);
            });
            if shot.is_ok() {
                self.hw.ram[OBJ_DELAY + slot] = 60;
            }
        }
        self.hw.slide_cover(slot);
    }

    /// A piece of the wandering boss. It circles along the edges of the screen
    /// and goes through a list of steps.
    pub(super) fn update_piece(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
            if h.ram[BOSS_WORK] == 4 {
                if h.ram[MODE] == mode::LOST_LIFE {
                    // Both are defeated. The player goes on without the armor.
                    h.ram[HEALTH] = 0;
                    h.ram[OBJ_TYPE] = 0;
                }
                h.defeat_boss();
            }
            return self.destroy(slot);
        }
        for (field, low, high) in [(OBJ_XLO, 0x18, 0xc8), (OBJ_YLO, 0x28, 0xa8)] {
            let place = h.ram[field + slot];
            if !(low..=high).contains(&place) {
                h.ram[field + slot] = place.clamp(low, high);
                h.bounce(slot);
                return;
            }
        }
        let time = h.ram[OBJ_PHASE + slot];
        h.ram[OBJ_PHASE + slot] = time.saturating_sub(1);
        h.ram[PIECES_WAIT] = if time == 0 { 0 } else { 128 };
        let step = h.ram[OBJ_STATE + slot];
        let actions = [tables::PIECE_ACTIONS, tables::PIECE_ACTIONS_ARMED];
        let action = h.by_loop(actions, step);
        let next = step.wrapping_add(1);
        match action {
            5 => {
                h.ram[OBJ_POSE + slot] |= 2;
                h.ram[OBJ_FRAME + slot] = 0;
                h.next_step(slot, next);
            }
            _ if time != 0 => {}
            0 | 2 => {
                h.next_step(slot, next);
                h.change_speed(slot, action == 0);
            }
            1 => h.next_step(slot, next),
            3 => {
                h.stop_object(slot);
                h.save_speed(slot);
                h.ram[OBJ_POSE + slot] &= 1;
                h.next_step(slot, next);
                let direction = h.ram[OBJ_TIMER + slot];
                let _ = self.shoot(slot, |h, shot| {
                    h.ram[OBJ_POSE + shot] = 4;
                    h.ram[OBJ_XLO + shot] = h.ram[OBJ_XLO + slot].wrapping_add(8);
                    h.ram[OBJ_YLO + shot] = h.ram[OBJ_YLO + slot].wrapping_add(8);
                    let speeds = [tables::PIECE_SHOT_X, tables::PIECE_SHOT_Y];
                    h.launch(shot, direction, speeds);
                });
            }
            _ => {
                h.ram[OBJ_TIMER + slot] ^= 4;
                h.next_step(slot, 0);
            }
        }
    }

    /// The core of a wagon.
    pub(super) fn update_core(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[BOSS_PART] != NO_PART {
            h.ram[COLLISION_FLAGS + BOSS] = 5;
            h.finish_wagon();
        }
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.lose_core(slot);
        }
        if h.ram[BOSS_PHASE] >= 128 {
            h.pull_wagon(slot);
        }
        if h.ram[BOSS_ACTIVE] < 128 || h.ram[BOSS_PHASE] != 0 {
            return;
        }
        // The second loop adds two drones, and two more with the third core.
        let count = match h.ram[CORES_LOST] {
            0 => 0,
            1 => 2,
            _ => 4,
        };
        for number in 0..count {
            if self.hw.ram[DRONES + usize::from(number)] == 0 {
                self.send_drone(slot, number);
            }
        }
    }
    fn lose_core(&mut self, slot: usize) {
        /// A second explosion takes one of the player's slots for shots.
        const SECOND: usize = 4;
        let h = &mut self.hw;
        h.ram[HEALTH + slot] = 10;
        h.ram[CORES_LOST] = h.ram[CORES_LOST].wrapping_add(1);
        let lost = h.ram[CORES_LOST];
        h.ram[BOSS_PART] = lost.wrapping_add(1);
        h.restart_wagon();
        h.ram[BOSS_PHASE] = 64;
        if lost != LAST_CORE {
            // The core returns after its explosion.
            h.ram[OBJ_DELAY + slot] = h.ram[OBJ_TYPE + slot];
            h.reset_object(SECOND);
            h.ram[OBJ_TYPE + SECOND] = EXPLOSION;
            h.place_on_screen(SECOND, slot, 8, 8);
            h.ram[OBJ_XHI + SECOND] = h.ram[OBJ_XHI + slot];
            h.ram[OBJ_STATE + SECOND] = 1;
            h.shift_x(slot, 40);
        }
        self.destroy(slot);
        self.hw.ram[OBJ_TIMER + slot] = 0;
    }
    fn send_drone(&mut self, slot: usize, number: u8) {
        let drone = self.release(slot, |h, drone| {
            h.ram[DRONES + usize::from(number)] = drone as u8;
            h.ram[OBJ_TYPE + drone] = DRONE;
            h.ram[OBJ_YLO + drone] = h.lookup(tables::DRONE_PLACES, number);
            let x = h.lookup(tables::DRONE_PLACES, number + 4);
            h.set_object_x(drone, h.ptr(WAGON_X).wrapping_add(x.into()));
            h.ram[OBJ_TIMER + drone] = number;
        });
        let Ok(drone) = drone else {
            return;
        };
        let r = &mut self.hw.ram;
        let left = r[OBJ_XLO + drone] >= r[OBJ_XLO];
        if !left {
            r[OBJ_RENDER_FLAGS + drone] |= FLIP_X;
        }
        r[VELOCITY_X + drone] = if left { 253 } else { 3 };
        r[COLLISION_FLAGS + drone] = 3;
    }
}
