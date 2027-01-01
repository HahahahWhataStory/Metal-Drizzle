//! The regular enemies: walkers, crawlers, gunners, flyers and chargers.
use super::aim::*;
use super::spawn::wrap_row;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

const FLIP_X: u8 = 0x40;
const FLIP_Y: u8 = 0x80;
const WAITING: u8 = 0x40;

/// A point of a crawler's outline, by the direction of its walk.
type Feeler = [Table; 2];
const WALL: [Feeler; 2] = [
    [tables::CRAWLER_WALL_X, tables::CRAWLER_WALL_Y],
    [tables::CRAWLER_WALL_X_2, tables::CRAWLER_WALL_Y_2],
];
const FLOOR: [Feeler; 3] = [
    [tables::CRAWLER_FLOOR_X, tables::CRAWLER_FLOOR_Y],
    [tables::CRAWLER_FLOOR_X_2, tables::CRAWLER_FLOOR_Y_2],
    [tables::CRAWLER_FLOOR_X_3, tables::CRAWLER_FLOOR_Y_3],
];
const CORNER: Feeler = [tables::CRAWLER_CORNER_X, tables::CRAWLER_CORNER_Y];

/// How an enemy rushes at a player that passes in front of it.
pub(super) struct Charge {
    pub reach: u8,
    pub right: bool,
    pub speed: u8,
    /// The second version starts at once.
    pub eager: bool,
}

impl Hardware {
    fn feel(&mut self, slot: usize, [dx, dy]: Feeler) -> bool {
        let direction = self.ram[OBJ_STATE + slot];
        let (x, y) = self.object_position(slot);
        let x = x.wrapping_add(self.lookup(dx, direction).into());
        let dy = self.lookup(dy, direction);
        let y = if self.ram[VERTICAL_WRAP] != 0 {
            wrap_row((y & 255) + u16::from(dy)).into()
        } else {
            y.wrapping_add(dy.into())
        };
        self.cell_at(x, y) >= 128
    }
    /// Follow the outline of the terrain, around inner and outer corners.
    fn crawl(&mut self, slot: usize) {
        if self.ram[VISIBLE + slot] < 128 {
            // Crawlers stay until they have been seen once.
            if self.ram[OBJ_TIMER + slot] != 0 {
                self.unload_object(slot);
            }
            return;
        }
        self.ram[OBJ_TIMER + slot] = self.ram[VISIBLE + slot];
        let inside = self.object_position(slot).0;
        let wall = WALL.into_iter().any(|feeler| {
            let direction = self.ram[OBJ_STATE + slot];
            let dx = self.lookup(feeler[0], direction);
            inside.wrapping_add(dx.into()) < 0x8000 && self.feel(slot, feeler)
        });
        let state = self.ram[OBJ_STATE + slot];
        let mut outer = false;
        if wall {
            self.ram[OBJ_STATE + slot] = self.lookup(tables::CRAWLER_INNER_TURNS, state);
        } else if !FLOOR.into_iter().any(|feeler| self.feel(slot, feeler)) {
            // Nothing below: go around the corner.
            self.ram[OBJ_STATE + slot] = self.lookup(tables::CRAWLER_OUTER_TURNS, state);
            outer = !self.feel(slot, CORNER);
        }
        let state = self.ram[OBJ_STATE + slot];
        for (speed, normal, corner) in [
            (
                VELOCITY_X,
                tables::CRAWLER_SPEED_X,
                tables::CRAWLER_CORNER_SPEED_X,
            ),
            (
                VELOCITY_Y,
                tables::CRAWLER_SPEED_Y,
                tables::CRAWLER_CORNER_SPEED_Y,
            ),
        ] {
            let corner = if outer { self.lookup(corner, state) } else { 0 };
            self.ram[speed + slot] = if corner != 0 {
                corner
            } else {
                self.lookup(normal, state)
            };
        }
    }
    /// Count down to the next shot of a walker or crawler.
    fn shot_is_due(&mut self, slot: usize) -> bool {
        let time = &mut self.ram[OBJ_PHASE + slot];
        *time = time.wrapping_sub(1);
        *time == 0
    }

    /// Whether the player is inside the area that an enemy watches.
    fn sees_player(&mut self, slot: usize, charge: &Charge) -> bool {
        let (x, y) = self.object_position(slot);
        let player = self.object_position(0).0;
        let near = if charge.right {
            x < player && x.wrapping_add(charge.reach.into()) >= player
        } else {
            x >= player && x.wrapping_sub(charge.reach.into()) < player
        };
        let middle = self.ram[OBJ_YLO].wrapping_add(16);
        if !near || middle < y as u8 {
            return false;
        }
        self.ram[OBJ_DELAY + slot] = middle;
        (y as u8).checked_add(32).is_none_or(|end| end >= middle)
    }
    /// Wait for the player, rush ahead, and slowly return.
    pub(super) fn charge(&mut self, slot: usize, charge: Charge) {
        const RETURNING: u8 = 255;
        let state = self.ram[OBJ_STATE + slot];
        if state < 128 {
            if self.sees_player(slot, &charge) {
                self.ram[OBJ_STATE + slot] = 128;
                self.ram[OBJ_PHASE + slot] = 30;
                self.ram[OBJ_DELAY + slot] = 25;
            }
            if charge.eager && self.ram[OBJ_PHASE + slot] == 30 {
                self.ram[OBJ_PHASE + slot] = 0;
            }
            return;
        }
        let r = &mut self.ram;
        if state != RETURNING {
            if r[OBJ_PHASE + slot] != 0 {
                r[OBJ_PHASE + slot] -= 1;
                return;
            }
            r[VELOCITY_X + slot] = charge.speed;
        }
        r[OBJ_DELAY + slot] = r[OBJ_DELAY + slot].wrapping_sub(1);
        if r[OBJ_DELAY + slot] != 0 {
            return;
        }
        if state == RETURNING {
            r[OBJ_STATE + slot] = 0;
            r[VELOCITY_X + slot] = 0;
        } else {
            r[OBJ_STATE + slot] = RETURNING;
            r[PRIORITY_SOUND] = 0x29;
            r[OBJ_DELAY + slot] = charge.reach / 2;
            r[VELOCITY_X + slot] = if r[VELOCITY_X + slot] >= 128 { 1 } else { 255 };
        }
    }

    /// A spinning shot that shows its direction.
    fn spin(&mut self, slot: usize) {
        let state = self.ram[OBJ_STATE + slot].wrapping_add(1);
        self.ram[OBJ_STATE + slot] = state;
        let direction = state >> 1 & 15;
        self.ram[OBJ_POSE + slot] = self.lookup(tables::SPINNER_POSES, direction);
        self.set_flip(slot, self.lookup(tables::SPINNER_FLIPS, direction));
    }
    /// Keep the head and the gun of a swinging arm together with its flyer.
    fn move_arm(&mut self, slot: usize, flyer: usize) {
        let x = self.object_position(slot).0;
        self.set_object_x(flyer, x);
        let y = self.object_position(slot).1;
        let below = self.ram[OBJ_TYPE + flyer] == 0x28;
        self.set_object_y(flyer, y.wrapping_add_signed(if below { 32 } else { -16 }));
        let r = &mut self.ram;
        r[OBJ_ACTIVE + flyer] = 128;
        if r[OBJ_RENDER_FLAGS + flyer] & 3 == 1 {
            // All parts flash together.
            for part in [slot, r[OBJ_TIMER + flyer].into()] {
                let flags = &mut r[OBJ_RENDER_FLAGS + part];
                *flags = *flags & !3 | 1;
            }
        }
    }
}

impl Machine {
    pub(super) fn update_crawler(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.ram[OBJ_RENDER_FLAGS + slot] &= 127;
        h.ram[COLLISION_FLAGS + slot] &= 127;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        h.crawl(slot);
        if h.ram[BOSS_ACTIVE] < 128 || !h.shot_is_due(slot) {
            return;
        }
        // In the second loop it fires when it passes the player's column.
        h.ram[OBJ_PHASE + slot] = 1;
        let (x, y) = h.object_position(slot);
        let (px, py) = h.object_position(0);
        if (x ^ px) & !3 != 0 || h.ram[VISIBLE + slot] < 128 {
            return;
        }
        let up = y as u8 >= py as u8;
        let shot = self.shoot(slot, |h, shot| {
            h.place_on_screen(shot, slot, 8, 0);
            h.ram[OBJ_POSE + shot] = 2;
            h.ram[VELOCITY_Y + shot] = if up { 254 } else { 2 };
        });
        if shot.is_ok() {
            self.hw.ram[OBJ_PHASE + slot] = 120;
        }
    }
    /// The second loop's walkers also fire.
    pub(super) fn update_armed_walker(&mut self, slot: usize) {
        if self.hw.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        self.patrol(slot);
        if !self.hw.shot_is_due(slot) {
            return;
        }
        let mut shooter = slot;
        if self.hw.ram[VISIBLE + slot] >= 128 {
            let flags = self.hw.ram[OBJ_RENDER_FLAGS + slot];
            let shot = self.shoot(slot, |h, shot| {
                let dy = if flags & FLIP_Y != 0 { 16 } else { 0 };
                h.place_on_screen(shot, slot, 12, dy);
                h.ram[OBJ_POSE + shot] = 2;
                h.ram[VELOCITY_X + shot] = if flags & FLIP_X != 0 { 2 } else { 254 };
            });
            shooter = shot.err().unwrap_or(slot);
        }
        self.hw.ram[OBJ_PHASE + shooter] = 120;
    }

    /// A gun that turns towards the player and fires every 75 active frames.
    pub(super) fn update_gunner(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        h.stop_object(slot);
        let mut turning = slot;
        if h.ram[SPRITE_PASS] & 1 == 0 {
            h.ram[OBJ_TIMER + slot] = h.ram[OBJ_TIMER + slot].wrapping_sub(1);
            if h.ram[OBJ_TIMER + slot] == 0 {
                h.ram[PARENT_SLOT] = slot as u8;
                h.ram[OBJ_TIMER + slot] = 75;
                if h.ram[VISIBLE + slot] >= 128 {
                    let direction = h.ram[OBJ_STATE + slot];
                    match self.shoot(slot, |h, shot| {
                        let dx = h.lookup(tables::GUNNER_MUZZLE_X, direction);
                        let dy = h.lookup(tables::GUNNER_MUZZLE_Y, direction);
                        h.place_on_screen(shot, slot, dx.into(), dy as i8);
                        h.launch(shot, direction, MEDIUM);
                        h.ram[OBJ_POSE + shot] = 1;
                    }) {
                        Ok(_) => self.hw.ram[PRIORITY_SOUND] = 0x27,
                        Err(last) => turning = last,
                    }
                }
            }
        }
        self.hw.turn_to_player(turning);
    }
    /// A missile that follows the player for a while.
    pub(super) fn update_homing_missile(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        let direction = h.ram[OBJ_STATE + slot];
        h.launch(slot, direction, ROUND);
        if h.ram[SPRITE_PASS] & 7 == 0 {
            h.turn(slot);
        }
        if h.ram[NMI_COUNT] & 3 == 0 {
            h.aim_turn(slot);
        }
        h.ram[OBJ_TIMER + slot] = h.ram[OBJ_TIMER + slot].wrapping_sub(1);
        if h.ram[OBJ_TIMER + slot] == 0 {
            h.stop_object(slot);
            for field in [OBJ_PHASE, OBJ_STATE, OBJ_DELAY] {
                h.ram[field + slot] = 0;
            }
            h.ram[OBJ_TYPE + slot] = 0x83;
        }
    }
    pub(super) fn update_shot(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            self.destroy(slot);
        } else if h.ram[VELOCITY_X + slot] == 0 && h.ram[VELOCITY_Y + slot] == 0 {
            h.remove_object(slot);
        }
    }
    /// Shots must not wrap around in a looping stage.
    pub(super) fn update_looping_shot(&mut self, slot: usize) {
        let h = &mut self.hw;
        let row = h.ram[OBJ_YLO + slot].wrapping_sub(h.ram[CAMERA_YLO]);
        if h.ram[VERTICAL_WRAP] != 0 && row >= 232 {
            h.remove_object(slot);
        }
        self.update_shot(slot);
    }

    /// A flyer with an arm of two parts, which it swings around.
    pub(super) fn update_arm(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            let hinge = usize::from(h.ram[OBJ_TIMER + slot]);
            self.destroy(slot);
            let h = &mut self.hw;
            let gun = usize::from(h.ram[OBJ_TIMER + hinge]);
            h.remove_object(hinge);
            h.remove_object(gun);
            return;
        }
        if (0xff00..0xffc0).contains(&h.object_position(slot).0) {
            h.unload_object(slot);
        }
        let mut slot = slot;
        if h.ram[OBJ_TIMER + slot] == 0 {
            h.ram[PARENT_SLOT] = slot as u8;
            slot = self.attach_arm(slot).err().unwrap_or(slot);
        }
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] == 5 {
            // The hinge has no head to turn.
            h.stop_object(slot);
            return;
        }
        h.turn_to_player(slot);
        let flyer = usize::from(h.ram[OBJ_TIMER + slot]);
        h.ram[OBJ_STATE + flyer] = h.ram[OBJ_STATE + flyer].wrapping_sub(1);
        if h.ram[OBJ_STATE + flyer] >= 128 {
            h.ram[OBJ_STATE + flyer] = 120;
            let direction = h.ram[OBJ_STATE + slot];
            let shot = self.shoot(slot, |h, shot| {
                h.place_at(shot, slot, 8, 8);
                h.ram[OBJ_POSE + shot] = 2;
                h.launch(shot, direction, MEDIUM);
            });
            slot = shot.err().unwrap_or(slot);
        }
        self.hw.move_arm(slot, flyer);
        self.hw.stop_object(slot);
    }
    /// Create the two parts of an arm. The last one stays the current object.
    fn attach_arm(&mut self, flyer: usize) -> Result<(), usize> {
        let below = self.hw.ram[OBJ_TYPE + flyer] == 0x28;
        let hinge = self.hw.free_object()?;
        self.release_into(hinge, hinge, |h, hinge| {
            h.ram[OBJ_TIMER + flyer] = hinge as u8;
            h.ram[OBJ_TYPE + hinge] = 0x1c;
        });
        let h = &mut self.hw;
        h.ram[PARENT_SLOT] = flyer as u8;
        if below {
            h.ram[OBJ_RENDER_FLAGS + hinge] |= FLIP_Y;
            h.shift_y(flyer, 32);
            h.ram[OBJ_RENDER_FLAGS + flyer] |= FLIP_Y;
            h.place_at(hinge, flyer, -12, -40);
        } else {
            h.place_at(hinge, flyer, -12, 8);
        }
        let gun = h.free_object()?;
        self.release_into(gun, gun, |h, gun| {
            h.ram[OBJ_TIMER + gun] = flyer as u8;
            h.ram[OBJ_TIMER + hinge] = gun as u8;
            h.ram[OBJ_TYPE + gun] = 0x1d;
            h.place_at(gun, flyer, 0, if below { -32 } else { 16 });
        });
        self.hw.ram[OBJ_POSE + gun] = 0;
        self.hw.ram[PARENT_SLOT] = flyer as u8;
        Ok(())
    }

    /// A member of a formation: wait, take aim, and dive at the player.
    pub(super) fn update_formation_flyer(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        let time = h.ram[OBJ_TIMER + slot];
        if time == 0 {
            h.ram[OBJ_PHASE + slot] = h.ram[OBJ_PHASE + slot].wrapping_sub(1);
            if h.ram[OBJ_PHASE + slot] == 0 {
                h.ram[OBJ_TIMER + slot] = 1;
            }
            let right = h.ram[OBJ_RENDER_FLAGS + slot] & FLIP_X != 0;
            h.ram[OBJ_STATE + slot] = if right { 0 } else { 8 };
            h.ram[VELOCITY_X + slot] = if right { 1 } else { 255 };
        } else if time < 30 {
            h.ram[OBJ_TIMER + slot] += 1;
            h.ram[VELOCITY_X + slot] = 0;
            h.turn_to_player(slot);
        } else {
            if time == 30 {
                h.ram[PRIORITY_SOUND] = 0x2d;
                h.ram[OBJ_TIMER + slot] += 1;
            }
            h.launch(slot, h.ram[OBJ_STATE + slot], FAST);
        }
    }
    pub(super) fn update_spinner(&mut self, slot: usize) {
        if self.hw.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        self.hw.spin(slot);
    }
    /// A gun that repairs itself after it was destroyed.
    pub(super) fn update_repairing_gun(&mut self, slot: usize) {
        let h = &mut self.hw;
        let pose = h.ram[OBJ_POSE + slot];
        if pose >= DEFEATED {
            h.ram[OBJ_DELAY + slot] = h.ram[OBJ_TYPE + slot];
            self.destroy(slot);
            let h = &mut self.hw;
            h.ram[OBJ_TIMER + slot] = 5;
            h.ram[OBJ_RENDER_FLAGS + slot] &= 127;
            h.stop_object(slot);
            return;
        }
        if pose >= 5 {
            let time = h.ram[OBJ_TIMER + slot].wrapping_add(1);
            h.ram[OBJ_TIMER + slot] = time;
            if time == 180 {
                self.init_object(slot, false);
                self.hw.face_player(slot);
            } else if time >= 120 {
                h.ram[OBJ_POSE + slot] = 5 + (time >> 1 & 1);
                h.ram[OBJ_STATE + slot] = 0;
                h.set_flip(slot, FLIP_X);
            }
            self.hw.stop_object(slot);
            return;
        }
        let mut turning = slot;
        if h.ram[SPRITE_PASS] & 1 == 0 {
            h.ram[OBJ_TIMER + slot] = h.ram[OBJ_TIMER + slot].wrapping_sub(1);
            if h.ram[OBJ_TIMER + slot] == 0 {
                h.ram[PARENT_SLOT] = slot as u8;
                self.prepare_object(slot);
                let direction = self.hw.ram[OBJ_STATE + slot];
                let shot = self.release(slot, |h, shot| {
                    let (x, y) = h.object_position(slot);
                    let dx = h.lookup(tables::REPAIRING_GUN_MUZZLE_X, direction);
                    let dy = h.lookup(tables::REPAIRING_GUN_MUZZLE_Y, direction);
                    h.set_object_x(shot, x.wrapping_add(dx.into()));
                    h.set_object_y(shot, (y & 255) + u16::from(dy));
                    h.launch(shot, direction, MEDIUM);
                    h.ram[OBJ_TYPE + shot] = 0x18;
                });
                turning = shot.err().unwrap_or(slot);
            }
        }
        self.hw.turn_to_player(turning);
        self.hw.stop_object(turning);
    }

    /// The hidden center of a ring of satellites.
    pub(super) fn update_center(&mut self, slot: usize) {
        let r = &mut self.hw.ram;
        let satellite = usize::from(r[OBJ_STATE + slot]);
        if r[OBJ_POSE + slot] >= DEFEATED {
            r[OBJ_POSE + satellite] = DEFEATED;
            for field in [JUMP_TIME, VELOCITY_X, VELOCITY_Y] {
                r[field + satellite] = 0;
            }
            r[COLLISION_FLAGS + satellite] = 16;
            self.destroy(slot);
        } else {
            r[OBJ_ACTIVE + satellite] = WAITING;
            self.hw.stop_object(slot);
        }
    }
    /// A satellite circles around its center, in a wide or a narrow ring.
    pub(super) fn update_satellite(&mut self, slot: usize, wide: bool, forward: bool) {
        let center = usize::from(self.hw.ram[OBJ_STATE + slot]);
        let h = &mut self.hw;
        if h.ram[OBJ_TYPE + center] != 0x15 {
            h.ram[OBJ_STATE + slot] = 1;
            h.ram[OBJ_PHASE + slot] = 0;
            h.ram[OBJ_DELAY + slot] = 0;
            return self.destroy(slot);
        }
        let (steps, path) = if wide {
            (96, tables::WIDE_ORBIT)
        } else {
            (48, tables::NARROW_ORBIT)
        };
        let step = h.ram[OBJ_PHASE + slot];
        let step = if forward {
            Some(step.wrapping_add(1))
                .filter(|&s| s < steps)
                .unwrap_or(0)
        } else {
            step.checked_sub(1).unwrap_or(steps - 1)
        };
        h.ram[OBJ_PHASE + slot] = step;
        // The height is a quarter of a turn ahead.
        let dx = h.table(path, step.into()) as i8;
        let dy = h.table(path, u16::from(step) + u16::from(steps / 4)) as i8;
        h.place_at(slot, center, dx.into(), dy.into());
        if h.ram[OBJ_ACTIVE + center] == 0 {
            h.ram[OBJ_ACTIVE + slot] = 0;
        }
        let picture = step / (steps / 24);
        h.ram[OBJ_POSE + slot] = h.lookup(tables::SATELLITE_POSES, picture);
        h.set_flip(slot, h.lookup(tables::SATELLITE_FLIPS, picture));
        h.stop_object(slot);
    }

    /// A runner that drops bombs from both of its sides.
    pub(super) fn update_bomber(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        let right = h.ram[OBJ_RENDER_FLAGS + slot] & FLIP_X != 0;
        h.ram[VELOCITY_X + slot] = if right { 1 } else { 255 };
        h.ram[OBJ_STATE + slot] = h.ram[OBJ_STATE + slot].wrapping_sub(1);
        if h.ram[OBJ_STATE + slot] != 0 {
            return;
        }
        h.ram[PARENT_SLOT] = slot as u8;
        h.ram[OBJ_PHASE + slot] = h.ram[OBJ_PHASE + slot].wrapping_add(1);
        h.ram[OBJ_STATE + slot] = 120;
        for flip in [0, FLIP_Y] {
            let bomb = self.release(slot, |h, bomb| {
                h.ram[OBJ_TYPE + bomb] = if right { 0x6a } else { 0x2a };
                h.place_on_screen(bomb, slot, if right { -8 } else { 48 }, 8);
                h.ram[OBJ_POSE + bomb] = h.ram[OBJ_PHASE + slot] & 1;
            });
            let Ok(bomb) = bomb else {
                return;
            };
            self.hw.ram[OBJ_RENDER_FLAGS + bomb] |= flip;
        }
    }
    pub(super) fn update_bomb(&mut self, slot: usize, path: Table) {
        let h = &mut self.hw;
        let pose = h.ram[OBJ_POSE + slot];
        if pose >= DEFEATED {
            return self.destroy(slot);
        }
        if h.ram[VISIBLE + slot] < 128 {
            h.unload_object(slot);
        } else {
            let speed = if pose == 0 { 2 } else { 1i8 };
            let up = h.ram[OBJ_RENDER_FLAGS + slot] >= 128;
            h.ram[VELOCITY_Y + slot] = if up { -speed } else { speed } as u8;
        }
        let step = h.ram[OBJ_STATE + slot];
        if step < 38 {
            h.ram[OBJ_STATE + slot] += 1;
        }
        h.ram[VELOCITY_X + slot] = h.lookup(path, step);
    }

    /// A swooping flyer, which fires back while it turns around.
    pub(super) fn update_swooper(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[OBJ_POSE + slot] >= DEFEATED {
            return self.destroy(slot);
        }
        h.ram[OBJ_STATE + slot] = h.ram[OBJ_STATE + slot].wrapping_add(1);
        let slot = self.swooper_shot(slot).err().unwrap_or(slot);
        let h = &mut self.hw;
        let speed = h.lookup(tables::SWOOPER_SPEEDS, h.ram[OBJ_STATE + slot] >> 4);
        h.ram[VELOCITY_X + slot] = speed;
        if speed != 0 {
            return;
        }
        if h.ram[OBJ_POSE + slot] == 0 {
            h.ram[OBJ_POSE + slot] = 1;
            h.ram[OBJ_FRAME + slot] = 0;
            return;
        }
        match h.ram[OBJ_FRAME + slot] {
            0..4 => {}
            7 => {
                h.ram[OBJ_POSE + slot] = 0;
                h.ram[OBJ_FRAME + slot] = 0;
                h.ram[OBJ_STATE + slot] = 96;
            }
            _ => h.ram[OBJ_RENDER_FLAGS + slot] |= FLIP_X,
        }
    }
    fn swooper_shot(&mut self, slot: usize) -> Result<(), usize> {
        let r = &mut self.hw.ram;
        if r[OBJ_RENDER_FLAGS + slot] & FLIP_X == 0 {
            return Ok(());
        }
        r[OBJ_PHASE + slot] = r[OBJ_PHASE + slot].wrapping_add(1);
        if r[OBJ_PHASE + slot] < 60 {
            return Ok(());
        }
        r[OBJ_PHASE + slot] = 0;
        self.shoot(slot, |h, shot| {
            h.ram[DEFEAT_CAUSE] = shot as u8;
            h.place_at(shot, slot, 0, 0);
            h.ram[OBJ_POSE + shot] = 2;
            h.launch(shot, h.aim(shot), MEDIUM);
        })
        .map(|_| ())
    }
    /// The gun of a flyer waits until its column comes into view, and frees a
    /// block's place when it leaves.
    pub(super) fn update_block(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.stop_object(slot);
        let (x, y) = h.object_position(slot);
        let passed = y >= 256 || x >= 0x8000 || x < h.ptr(CAMERA_XLO);
        if h.ram[VISIBLE + slot] >= 128 || !passed {
            h.ram[OBJ_DELAY + slot] = 128;
        } else if h.ram[OBJ_DELAY + slot] >= 128 {
            h.remove_object(slot);
            let number = usize::from(h.ram[OBJ_TIMER + slot]);
            h.ram[BOSS_WORK + number] = 0;
        }
    }
}
