//! Bosses that are part of the background. Their objects only mark places.
use super::aim::*;
use super::spawn::wrap_row;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

// Five cannons in a wall. They occupy the last slots.
const FIRST_CANNON: usize = 19;
/// A bit pattern tells which of the cannons open next.
const PATTERN: usize = BOSS_WORK + 1;
/// Bit 7 for each cannon: its beam grows.
const GROWING: usize = BOSS_WORK + 3;
const BEAM: u8 = 0x34;
mod cannon {
    pub const CLOSED: u8 = 0;
    pub const OPENING: u8 = 1;
    pub const CLOSING: u8 = 2;
    pub const BROKEN: u8 = 3;
    pub const REPAIRED: u8 = 4;
}

// The last boss. Its health is shared by all parts.
const SHARED_HEALTH: usize = BOSS_WORK;
const VOLLEY_TIME: usize = BOSS_WORK + 1;
const VOLLEYS: usize = BOSS_WORK + 2;

/// A part of the last boss, which comes out of hiding at certain times.
pub(super) struct Part {
    /// Which of the boxes it has.
    shape: u8,
    /// Its number in the schedule. Bit 7 there sends it back.
    name: u8,
    place: (u8, u8),
    vertical: bool,
    appear: u8,
    /// Its update also forgets what defeated the player.
    clears: bool,
}
pub(super) const HEAD: Part = Part {
    shape: 0,
    name: 2,
    place: (0x70, 0x58),
    vertical: true,
    appear: 1,
    clears: false,
};
pub(super) const RIGHT_ARM: Part = Part {
    shape: 1,
    name: 3,
    place: (0xa0, 0x38),
    vertical: false,
    appear: 1,
    clears: false,
};
pub(super) const LEFT_ARM: Part = Part {
    shape: 2,
    name: 1,
    place: (0x50, 0x38),
    vertical: false,
    appear: 255,
    clears: true,
};

impl Hardware {
    /// Change one tile of the background with the next picture.
    fn queue_tile(&mut self, place: u16, tile: u8) {
        let [hi, lo] = place.to_be_bytes();
        for byte in [4, hi, lo, 1, tile] {
            let end = self.ram[QUEUE_WRITE];
            self.ram[short(VRAM_QUEUE, end)] = byte;
            self.ram[QUEUE_WRITE] = end.wrapping_add(1);
        }
        self.ram[short(VRAM_QUEUE, self.ram[QUEUE_WRITE])] = 0;
        self.ram[QUEUE_READ] = 0;
    }
    /// Draw the end of a beam, which is two tiles high.
    fn draw_beam_end(&mut self, number: usize) {
        let place = self.ptr(BOSS_TILES + 2 * number);
        let tiles = if self.ram[GROWING + number] < 128 {
            [0x3e, 0x3f]
        } else {
            let picture = place as u8 & 3;
            [picture, picture + 4].map(|i| self.lookup(tables::BEAM_TILES, i))
        };
        self.queue_tile(place, tiles[0]);
        self.queue_tile(place.wrapping_add(32), tiles[1]);
    }
    /// Move the end of a beam by one tile, until it reaches the wall.
    fn move_beam(&mut self, slot: usize) {
        let number = slot - FIRST_CANNON;
        let beam = usize::from(self.ram[OBJ_TIMER + slot]);
        if self.ram[OBJ_ACTIVE + beam] == 0 {
            return;
        }
        let end = &mut self.ram[BOSS_TILES + 2 * number];
        *end = end.wrapping_sub(1);
        if *end & 31 != 31 {
            return self.draw_beam_end(number);
        }
        if !matches!(self.ram[OBJ_POSE + slot], cannon::CLOSED | cannon::BROKEN) {
            self.ram[OBJ_POSE + slot] = cannon::CLOSING;
            self.ram[OBJ_FRAME + slot] = 0;
        }
        self.ram[ANIMATING + slot] = 128;
        self.ram[GROWING + number] ^= 128;
        if self.ram[GROWING + number] >= 128 {
            return self.start_beam(slot);
        }
        let beam = usize::from(self.ram[OBJ_TIMER + slot]);
        self.ram[OBJ_ACTIVE + beam] = 0;
        self.ram[OBJ_TIMER + slot] = 4;
    }
    fn start_beam(&mut self, slot: usize) {
        let number = slot - FIRST_CANNON;
        let place = self.data.entry(tables::BEAM_PLACES, number as u16);
        self.put_ptr(BOSS_TILES + 2 * number, place);
        if self.ram[OBJ_POSE + slot] != cannon::CLOSING {
            self.ram[ANIMATING + slot] = 0;
            self.ram[OBJ_FRAME + slot] = 6;
        }
        self.draw_beam_end(number);
    }
    /// Count the time of the next pattern. Broken cannons return after a while.
    pub(super) fn lead_cannons(&mut self) {
        let mut broken = self.ram[BOSS_WORK];
        if broken != 0 {
            let time = self.ptr(BOSS_TIMEOUT).wrapping_add(1);
            self.put_ptr(BOSS_TIMEOUT, time);
            if time == 0 {
                broken = 0;
                self.ram[BOSS_WORK] = 0;
                for slot in FIRST_CANNON..OBJECT_SLOTS {
                    if self.ram[OBJ_POSE + slot] == cannon::BROKEN {
                        self.ram[OBJ_POSE + slot] = cannon::REPAIRED;
                        self.ram[OBJ_TIMER + slot] = 60;
                        self.ram[HEALTH + slot] = 20;
                        self.ram[COLLISION_FLAGS + slot] = 2;
                    }
                }
            }
        }
        // This counts frames here, not half seconds.
        let time = self.ram[HALF_SECONDS].wrapping_add(1);
        self.ram[HALF_SECONDS] = time;
        if time == self.lookup(tables::CANNON_TIMES, broken) {
            self.ram[HALF_SECONDS] = 0;
            self.ram[PATTERN] = self.ram[PATTERN].wrapping_add(1) & 63;
        }
    }

    /// Apply damage to the last boss, and flash its colors.
    fn hit_last_boss(&mut self, slot: usize, damage: u8) {
        let mut damage = damage;
        if self.ram[MODE] == mode::LOST_LIFE {
            damage = 0;
            self.ram[OBJ_FLASH_COUNTER + slot] = 0;
        }
        let time = self.ram[OBJ_FLASH_COUNTER + slot];
        self.ram[OBJ_FLASH_COUNTER + slot] = time.saturating_sub(1);
        let bright = if time & 4 != 0 { time & 1 } else { 0 };
        for (palette, colors) in [
            (4, tables::LAST_BOSS_COLORS),
            (0, tables::LAST_BOSS_COLORS_2),
            (24, tables::LAST_BOSS_COLORS_3),
            (16, tables::LAST_BOSS_COLORS_4),
        ] {
            for i in 0..4 {
                self.ram[PALETTE_BUFFER + palette + 3 - usize::from(i)] =
                    self.lookup(colors, bright * 4 + i);
            }
        }
        let health = self.ram[SHARED_HEALTH].wrapping_sub(damage);
        if health < 128 {
            self.ram[SHARED_HEALTH] = health;
        } else {
            self.defeat_boss();
        }
    }
    /// The shape of a part in the background.
    fn set_part_box(&mut self, slot: usize, shape: u8) {
        let (x, y) = self.object_position(slot);
        let edge = |i: u8| u16::from(self.lookup(tables::PART_EDGES, shape + i));
        let (left, right) = (x.wrapping_add(edge(0)), x.wrapping_add(edge(3)));
        let top = (y + edge(6)) & 255;
        let bottom = (y + u16::from(self.lookup(tables::PART_BOTTOMS, shape))) & 255;
        self.put_ptr(PLAYER_LEFT, left);
        self.put_ptr(PLAYER_RIGHT, right);
        self.put_ptr(PLAYER_TOP, top);
        self.put_ptr(PLAYER_BOTTOM, bottom);
    }
    /// Show or hide a part. A schedule names one for every half second.
    fn move_part(&mut self, slot: usize, part: &Part) {
        const SCHEDULE: u8 = 0x39;
        let r = &mut self.ram;
        r[OBJ_DELAY + slot] = r[OBJ_DELAY + slot].wrapping_sub(1);
        if r[OBJ_DELAY + slot] < 128 {
            return;
        }
        r[OBJ_DELAY + slot] = 0;
        if r[OBJ_PHASE + slot] < 128 {
            r[OBJ_YLO + slot] = 0xef;
            r[OBJ_XLO + slot] = part.place.0;
            r[OBJ_PHASE + slot] = 0;
        }
        let speed = if part.vertical {
            VELOCITY_Y
        } else {
            VELOCITY_X
        } + slot;
        r[speed] = 0;
        if r[HALF_SECOND_TICK] < 128 {
            return;
        }
        r[OBJ_DELAY + slot] = 15;
        if r[HALF_SECONDS] >= SCHEDULE {
            r[HALF_SECONDS] = 0;
        }
        let turn = self.lookup(tables::PART_TURNS, self.ram[HALF_SECONDS]);
        let r = &mut self.ram;
        if turn == part.name {
            r[OBJ_PHASE + slot] = 128;
            r[OBJ_YLO + slot] = part.place.1;
            r[speed] = part.appear;
        } else if turn == part.name | 128 {
            r[OBJ_PHASE + slot] = 1;
            r[speed] = part.appear.wrapping_neg();
        }
    }
}

impl Machine {
    pub(super) fn update_cannon(&mut self, slot: usize) {
        if self.hw.ram[OBJ_POSE + slot] >= DEFEATED {
            self.break_cannon(slot);
        }
        let h = &mut self.hw;
        let frame = h.ram[OBJ_FRAME + slot];
        match h.ram[OBJ_POSE + slot] {
            cannon::CLOSED => {
                let armed = h.ram[BOSS_ACTIVE] >= 128;
                let place = h.ram[PATTERN];
                let pattern = match h.lookup(tables::CANNON_PATTERNS, place) {
                    pattern if pattern != 0 && !armed => pattern,
                    _ => h.lookup(tables::CANNON_PATTERNS_ARMED, place),
                };
                let opens = pattern << (slot - FIRST_CANNON) >= 128;
                if h.ram[HALF_SECONDS] == 0 && opens {
                    h.ram[OBJ_POSE + slot] = cannon::OPENING;
                    h.ram[OBJ_FRAME + slot] = 0;
                    h.ram[ANIMATING + slot] = 128;
                }
            }
            cannon::OPENING => {
                if frame == 5 {
                    self.fire_beam(slot);
                    self.hw.start_beam(slot);
                } else if frame > 5 {
                    h.move_beam(slot);
                }
                return;
            }
            cannon::CLOSING if frame == 6 => {
                h.ram[OBJ_POSE + slot] = cannon::CLOSED;
                h.ram[OBJ_FRAME + slot] = 0;
            }
            cannon::CLOSING | cannon::BROKEN => {}
            _ => {
                let time = &mut h.ram[OBJ_TIMER + slot];
                *time = time.wrapping_sub(1);
                if *time == 0 {
                    *time = 4;
                    h.ram[OBJ_POSE + slot] = cannon::CLOSED;
                }
                return;
            }
        }
        let growing = h.ram[GROWING + slot - FIRST_CANNON] >= 128;
        if growing || h.ram[OBJ_POSE + slot] == cannon::BROKEN {
            h.move_beam(slot);
        }
    }
    fn break_cannon(&mut self, slot: usize) {
        let h = &mut self.hw;
        if h.ram[MODE] == mode::LOST_LIFE {
            h.ram[ATTACKER] = 0;
        }
        h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
        if h.ram[BOSS_WORK] == 5 {
            h.defeat_boss();
        }
        h.put_ptr(BOSS_TIMEOUT, 0xe3e0);
        // The explosion is an object of its own, in front of the others.
        if let Some(explosion) = (5..14).find(|i| h.ram[OBJ_ACTIVE + i] == 0) {
            h.reset_object(explosion);
            h.ram[OBJ_XLO + explosion] = h.ram[OBJ_XLO + slot].wrapping_add(8);
            let y = h.ram[OBJ_YLO + slot].wrapping_add(8);
            h.ram[OBJ_YLO + explosion] = wrap_row(y.into());
            h.ram[OBJ_STATE + explosion] = 1;
            h.ram[OBJ_TYPE + explosion] = 0;
            self.destroy(explosion);
        }
        let r = &mut self.hw.ram;
        r[OBJ_STATE + slot] = 0;
        r[COLLISION_FLAGS + slot] = r[COLLISION_FLAGS + slot] & 16 | 5;
        r[OBJ_POSE + slot] = cannon::BROKEN;
    }
    fn fire_beam(&mut self, slot: usize) {
        let beam = self.release(slot, |h, beam| {
            h.ram[OBJ_TIMER + slot] = beam as u8;
            h.ram[OBJ_TYPE + beam] = BEAM;
            h.ram[OBJ_ACTIVE + beam] = 64;
            h.ram[OBJ_XLO + beam] = h.ram[OBJ_XLO + slot].wrapping_sub(8);
            h.ram[OBJ_YLO + beam] = h.ram[OBJ_YLO + slot].wrapping_add(8);
            h.ram[VELOCITY_X + beam] = 248;
        });
        if beam.is_ok() {
            self.hw.ram[PRIORITY_SOUND] = 0x15;
        }
    }

    pub(super) fn update_part(&mut self, slot: usize, part: &Part) {
        self.hw.ram[DEFEAT_CAUSE] = slot as u8;
        if self.hw.ram[OBJ_PHASE + slot] != 0 {
            let health = self.hw.ram[HEALTH + slot];
            if self.hw.ram[MODE] == mode::PLAY {
                self.hw.set_part_box(slot, part.shape);
                self.hw.scan_contacts();
                let r = &mut self.hw.ram;
                r[OBJ_POSE + slot] = 0;
                r[ATTACKER] = 0;
                if !part.clears {
                    r[DEFEAT_CAUSE] = 0;
                }
                if r[MODE] != mode::PLAY {
                    r[HEALTH + slot] = health;
                }
            }
            let damage = health.wrapping_sub(self.hw.ram[HEALTH + slot]);
            self.hw.hit_last_boss(slot, damage);
        }
        self.hw.move_part(slot, part);
        if part.clears {
            self.hw.ram[DEFEAT_CAUSE] = 0;
        }
    }
    /// The core of the last boss fires volleys in random directions.
    pub(super) fn update_last_core(&mut self, slot: usize) {
        const WAVE: u8 = 0x10;
        const MISSILE: u8 = 0x6f;
        let h = &mut self.hw;
        h.ram[DEFEAT_CAUSE] = slot as u8;
        h.hit_last_boss(slot, 0);
        let r = &mut h.ram;
        r[VOLLEY_TIME] = r[VOLLEY_TIME].wrapping_sub(1);
        if r[VOLLEY_TIME] != 0 {
            return self.send_palette();
        }
        r[VOLLEYS] = r[VOLLEYS].wrapping_sub(1);
        if r[VOLLEYS] >= 128 {
            r[VOLLEYS] = 2;
            r[VOLLEY_TIME] = 149;
        }
        let goal = h.aim(slot);
        h.ram[BOSS_WORK + 3] = goal;
        let spread = h.ram[RANDOM_SEED] >> 2 & 15;
        let direction = goal.wrapping_add(h.lookup(tables::LAST_CORE_SPREAD, spread)) & 15;
        let shot = self.release(slot, |h, shot| {
            h.ram[DEFEAT_CAUSE] = shot as u8;
            h.launch(shot, direction, MEDIUM);
            h.ram[OBJ_TYPE + shot] = WAVE;
        });
        if let Ok(shot) = shot {
            let h = &mut self.hw;
            h.place_on_screen(shot, slot, 0, -8);
            h.ram[VOLLEY_TIME] = h.ram[VOLLEY_TIME].wrapping_add(30);
            if h.ram[BOSS_ACTIVE] >= 128 && h.ram[VOLLEYS] == 1 {
                for (field, value) in [
                    (OBJ_TYPE, MISSILE),
                    (OBJ_TIMER, 120),
                    (OBJ_POSE, 2),
                    (COLLISION_FLAGS, 2),
                    (OBJ_STATE, direction),
                    (OBJ_PHASE, direction),
                ] {
                    h.ram[field + shot] = value;
                }
            }
            h.ram[PRIORITY_SOUND] = 0x14;
        }
        self.send_palette();
    }
}
