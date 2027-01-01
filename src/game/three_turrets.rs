//! A boss of three turrets that share their health and turn around each other.
//! The first of them leads. Every time they turn they change their weapon.
use super::aim::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

const LEADER: usize = 21;
const TURRETS: std::ops::Range<usize> = LEADER..OBJECT_SLOTS;
const SHARED_HEALTH: usize = BOSS_WORK;
/// Which of the three weapons is in use, and the next one.
const WEAPON_NOW: usize = BOSS_WORK + 1;
const NEXT_WEAPON: usize = BOSS_WORK + 2;
/// The middle of the turrets.
const CENTER_X: usize = BOSS_WORK + 3;
const CENTER_Y: usize = BOSS_WORK + 4;
/// Bit 7: the second half of the fight, with two shots at a time.
const FIERCE: usize = BOSS_WORK + 5;
/// Bit 7: they turn backwards.
const BACKWARDS: usize = BOSS_WORK + 6;
const TURNING: usize = BOSS_WORK + 7;
// Names for what this boss does with the shared places.
const ARRIVED: usize = BOSS_PART;
const PAUSE_TIME: usize = BOSS_TIME;
const GOAL_Y: usize = BOSS_GOAL;
const SPEED_Y: usize = BOSS_STEP;
const ROUTE_STEP: usize = BOSS_SWING;
/// Bit 7: turn at the next chance.
const WANTS_TURN: usize = BOSS_PHASE;
/// Bit 7: turn as soon as the weapon is closed.
const TURN_LATER: usize = BOSS_MOVING;
/// The picture of the weapon while it opens, shoots and closes. 0: closed.
const WEAPON_STEP: usize = BOSS_RETREAT;
const DAMAGE: usize = BOSS_ANGLE;
const SHOTS: usize = BOSS_COUNTER;
/// Bit 7: the next opening of the weapon has no shot.
const HOLD_FIRE: usize = BOSS_FLASH;
/// Bit 7: the second half begins after the next shot.
const FIERCE_SOON: usize = BOSS_WAITING;
const WEAPON_ORDER: usize = BOSS_DELAY;
const SHIELDED: u8 = 1;
const CLOSED: u8 = 4;

impl Hardware {
    fn close_turrets(&mut self) {
        self.ram[COLLISION_FLAGS + LEADER] |= SHIELDED;
        self.share_collision();
        for slot in TURRETS {
            self.ram[OBJ_POSE + slot] |= CLOSED;
        }
    }
    fn open_turrets(&mut self) {
        self.ram[COLLISION_FLAGS + LEADER] &= !SHIELDED;
        self.share_collision();
        for slot in TURRETS {
            self.ram[OBJ_POSE + slot] &= !CLOSED;
        }
    }
    fn share_collision(&mut self) {
        let flags = self.ram[COLLISION_FLAGS + LEADER];
        self.ram[COLLISION_FLAGS..][TURRETS].fill(flags);
    }

    /// What all three turrets do: take damage and keep their place.
    pub(super) fn update_turret(&mut self, slot: usize) {
        if self.ram[MODE] == mode::LOST_LIFE {
            if self.ram[OBJ_POSE + slot] >= DEFEATED {
                // The player lost first.
                self.ram[OBJ_POSE + slot] = (slot as u8).wrapping_sub(LEADER as u8);
                self.ram[HEALTH + slot] = self.ram[SHARED_HEALTH];
                self.open_turrets();
            }
            self.ram[ATTACKER] = 0;
        } else if self.ram[OBJ_POSE + slot] >= DEFEATED {
            self.defeat_boss();
            self.ram[SHARED_HEALTH] = 255;
            return self.remove_object(slot);
        }
        let r = &mut self.ram;
        let (health, shared) = (r[HEALTH + slot], r[SHARED_HEALTH]);
        if health >= shared {
            r[HEALTH + slot] = shared;
        } else {
            let flash = r[OBJ_FLASH_COUNTER + slot];
            r[OBJ_FLASH_COUNTER..][TURRETS].fill(flash);
            r[DAMAGE] = r[DAMAGE].wrapping_add(shared - health);
            r[SHARED_HEALTH] = health;
            if r[DAMAGE] >= 30 && r[FIERCE] < 128 && r[TURNING] < 128 {
                r[WANTS_TURN] = 128;
                r[DAMAGE] = 0;
            }
        }
        if r[TURNING] >= 128 {
            r[OBJ_TIMER + slot] = r[OBJ_TIMER + slot].wrapping_add(1);
            let step = r[OBJ_PHASE + slot].wrapping_add(r[OBJ_TIMER + slot]);
            let circle = if r[BACKWARDS] >= 128 {
                tables::TURRET_CIRCLE_BACKWARDS
            } else {
                tables::TURRET_CIRCLE
            };
            self.ram[OBJ_STATE + slot] = self.lookup(circle, step);
        }
        let place = self.ram[OBJ_STATE + slot];
        for (field, center, offsets) in [
            (OBJ_XLO, CENTER_X, tables::TURRET_CIRCLE_X),
            (OBJ_YLO, CENTER_Y, tables::TURRET_CIRCLE_Y),
        ] {
            self.ram[field + slot] = self.ram[center].wrapping_add(self.lookup(offsets, place));
        }
    }

    fn show_weapon_colors(&mut self) {
        let (colors, from) = match self.ram[WEAPON_NOW] {
            0 => (tables::WEAPON_COLORS, 0),
            1 => (tables::WEAPON_COLORS, 4),
            _ => (tables::WEAPON_COLORS_2, 0),
        };
        for i in 0..4 {
            let color = self.lookup(colors, from + i);
            self.ram[PALETTE_BUFFER + 4 + usize::from(i)] = color;
            self.ram[PALETTE_BACKUP + 4 + usize::from(i)] = color;
        }
    }
}

impl Machine {
    /// Move towards the goal. Once there, choose the next one.
    fn hover(&mut self) {
        let r = &mut self.hw.ram;
        if r[CENTER_Y] != r[GOAL_Y] {
            r[CENTER_Y] = r[CENTER_Y].wrapping_add(r[SPEED_Y]);
            return;
        }
        let step = r[ROUTE_STEP].wrapping_add(1) & 31;
        r[ROUTE_STEP] = step;
        let fierce = r[FIERCE] >= 128;
        let stop = if fierce {
            self.hw.lookup(tables::HOVER_STOPS_FIERCE, step)
        } else {
            self.hw.lookup(tables::HOVER_STOPS, step + 4)
        };
        let goal = self.hw.lookup(tables::HOVER_GOALS, stop);
        let r = &mut self.hw.ram;
        r[GOAL_Y] = goal;
        let speed = if fierce { 8 } else { 2 };
        r[SPEED_Y] = match goal.cmp(&r[CENTER_Y]) {
            std::cmp::Ordering::Less => 0u8.wrapping_sub(speed),
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => speed,
        };
        if r[SPEED_Y] == 0 {
            r[WANTS_TURN] = 0;
        } else if fierce {
            r[WANTS_TURN] = 128;
        }
        r[PAUSE_TIME] = 30;
        if fierce {
            self.turn_turrets();
            self.hw.ram[WEAPON_STEP] = 1;
        } else {
            self.hw.ram[WEAPON_STEP] = 4;
        }
    }
    fn turn_turrets(&mut self) {
        for field in [WANTS_TURN, DAMAGE, SHOTS] {
            self.hw.ram[field] = 0;
        }
        self.hw.ram[PRIORITY_SOUND] = 0x1a;
        for slot in TURRETS {
            self.hw.ram[OBJ_TIMER + slot] = 0;
            let place = self.hw.ram[OBJ_STATE + slot];
            self.hw.ram[OBJ_PHASE + slot] = self.hw.lookup(tables::TURRET_NEXT_PLACES, place);
        }
        let weapon = self.hw.ram[WEAPON_NOW];
        let next = if self.hw.ram[FIERCE] >= 128 {
            let order = match self.hw.ram[WEAPON_ORDER].wrapping_add(1) {
                order @ 0..6 => order,
                _ => 0,
            };
            self.hw.ram[WEAPON_ORDER] = order;
            self.hw.lookup(tables::WEAPON_SEQUENCE, order)
        } else if weapon < 2 {
            weapon + 1
        } else {
            // All three were used. Return to the middle for the second half.
            self.hw.ram[FIERCE_SOON] = 128;
            self.hw.ram[ROUTE_STEP] = 31;
            self.hw.ram[WEAPON_ORDER] = 5;
            self.hw.ram[NEXT_WEAPON] = 0;
            return self.hover();
        };
        self.hw.ram[NEXT_WEAPON] = next;
        let pair = next.wrapping_add(self.hw.lookup(tables::WEAPON_TURN_STARTS, weapon));
        self.hw.ram[BACKWARDS] = self.hw.lookup(tables::WEAPON_TURNS, pair);
        self.start_turning();
    }
    pub(super) fn lead_turrets(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.update_turret(slot);
        if h.ram[ARRIVED] < 128 {
            return self.turrets_arrive();
        }
        let fierce = h.ram[FIERCE] >= 128;
        let mut busy = false;
        if h.ram[TURNING] >= 128 {
            busy = h.ram[OBJ_TIMER + LEADER] < 0x13;
            if !busy {
                h.ram[TURNING] = 0;
                h.ram[WEAPON_NOW] = h.ram[NEXT_WEAPON];
                if !fierce {
                    h.ram[HOLD_FIRE] = 128;
                }
                h.ram[PRIORITY_SOUND] = 0x1d;
                h.show_weapon_colors();
                self.send_palette();
            }
        }
        let h = &mut self.hw;
        if !busy {
            if h.ram[TURN_LATER] >= 128 {
                return self.start_turning();
            }
            if h.ram[WANTS_TURN] >= 128 {
                return self.turn_turrets();
            }
        }
        if h.ram[PAUSE_TIME] != 0 {
            h.ram[PAUSE_TIME] -= 1;
            return;
        }
        let step = h.ram[WEAPON_STEP];
        let open = if fierce { step != 0 } else { step < 8 };
        if open {
            self.work_weapon();
        } else {
            self.hover();
        }
    }
    /// Close the weapon first.
    fn start_turning(&mut self) {
        let h = &mut self.hw;
        if h.ram[WEAPON_STEP] != 0 {
            h.ram[TURN_LATER] = 128;
            return self.work_weapon();
        }
        h.ram[TURNING] = 128;
        h.ram[TURN_LATER] = 0;
        h.close_turrets();
    }
    /// The next of the 16 pictures in which the weapon opens and closes.
    fn work_weapon(&mut self) {
        let h = &mut self.hw;
        if h.ram[SPRITE_PASS] & 3 != 0 {
            return;
        }
        let step = h.ram[WEAPON_STEP].wrapping_add(1) & 15;
        h.ram[WEAPON_STEP] = step;
        let picture = (h.ram[WEAPON_NOW] << 4).wrapping_add(step);
        h.use_tiles(4, h.lookup(tables::WEAPON_TILES, picture));
        match step {
            5 if h.ram[HOLD_FIRE] >= 128 => h.ram[HOLD_FIRE] = 0,
            5 => self.fire_turrets(),
            2 => h.open_turrets(),
            14 => h.close_turrets(),
            _ => {}
        }
    }
    /// One shot, or one from above and one from below in the second half.
    fn fire_turrets(&mut self) {
        if !self.release_turret_shot() {
            return;
        }
        let r = &mut self.hw.ram;
        let weapon = r[WEAPON_NOW];
        r[PRIORITY_SOUND] = if weapon < 2 { 0x19 } else { 0x1f };
        if r[FIERCE] >= 128 {
            if weapon == 0 {
                r[SHOTS] = r[SHOTS].wrapping_add(1);
            }
            self.release_turret_shot();
        }
        let r = &mut self.hw.ram;
        if weapon >= 2 && r[FIERCE_SOON] >= 128 {
            r[FIERCE] = 128;
            r[FIERCE_SOON] = 0;
        }
    }
    fn release_turret_shot(&mut self) -> bool {
        const KINDS: [u8; 3] = [0x60, 0x61, 0x62];
        let parent = usize::from(self.hw.ram[OBJECT_SLOT]);
        let weapon = self.hw.ram[WEAPON_NOW].min(2);
        // The side changes with every shot.
        let count = self.hw.ram[SHOTS];
        let (side, rows, flips, dx) = match weapon {
            0 => (
                count.wrapping_add(1) & 2,
                (tables::TURRET_MUZZLES, 0),
                (tables::TURRET_MUZZLES_2, 4),
                0x14,
            ),
            1 => (
                (count & 1) * 2,
                (tables::TURRET_MUZZLES, 4),
                (tables::TURRET_MUZZLES_3, 0),
                0x14,
            ),
            _ => (
                (count & 1) * 2,
                (tables::TURRET_MUZZLES_2, 0),
                (tables::TURRET_MUZZLES_3, 4),
                0x28,
            ),
        };
        let shot = self.release(parent, |h, shot| {
            h.ram[OBJ_TYPE + shot] = KINDS[usize::from(weapon)];
            h.ram[SHOTS] = count.wrapping_add(1);
            let dy = [0, 1].map(|i| h.lookup(rows.0, rows.1 + side + i));
            let y = u16::from(h.ram[CENTER_Y]).wrapping_add(u16::from_le_bytes(dy));
            h.set_object_y(shot, y);
            h.ram[OBJ_XLO + shot] = h.ram[CENTER_X].wrapping_add(dx);
        });
        let Ok(shot) = shot else {
            return false;
        };
        let h = &mut self.hw;
        h.ram[OBJ_RENDER_FLAGS + shot] |= h.lookup(flips.0, flips.1 + side);
        if weapon == 1 {
            h.ram[VELOCITY_X + shot] = 252;
            let variant = h.ram[SHOTS] & 3;
            h.ram[OBJ_STATE + shot] = h.lookup(tables::TURRET_SHOT_STATES, variant);
        }
        true
    }

    /// The picture appears in steps while the turrets come in from the left.
    fn turrets_arrive(&mut self) {
        const PLACE: u8 = 0xc4;
        const UNFOLD: u8 = 0x63;
        let h = &mut self.hw;
        if h.ram[CENTER_X] == PLACE {
            h.ram[PAUSE_TIME] = h.ram[PAUSE_TIME].wrapping_add(1);
            if h.ram[PAUSE_TIME] >= 60 {
                h.ram[PAUSE_TIME] = 0;
                h.ram[ARRIVED] = 128;
                h.ram[COLLISION_FLAGS + LEADER] = 2;
                h.close_turrets();
                h.ram[GOAL_Y] = h.ram[CENTER_Y];
            }
            return;
        }
        let x = h.ram[CENTER_X];
        h.ram[CENTER_X] = x.wrapping_add(2);
        if x >= UNFOLD {
            for (slot, row) in TURRETS.zip([0, 8, 16]) {
                let step = ((x.wrapping_add(2).wrapping_sub(UNFOLD)) / 2).wrapping_add(row);
                h.ram[OBJ_STATE + slot] = h.lookup(tables::TURRET_UNFOLDING, step);
            }
            return;
        }
        for i in 0..4 {
            let n = usize::from(i);
            if x < 0x40 {
                h.ram[PALETTE_BACKUP + 28 + n] = h.lookup(tables::TURRET_PALETTE, i);
            } else {
                h.ram[PALETTE_BACKUP + n] = h.lookup(tables::TURRET_PALETTE, i + 4);
                h.ram[PALETTE_BACKUP + 4 + n] = h.lookup(tables::WEAPON_COLORS, i);
            }
        }
        if x == 0x40 {
            h.ram[PRIORITY_SOUND] = 0x1e;
        }
        if h.fade(true) {
            self.send_palette();
        }
    }
}
