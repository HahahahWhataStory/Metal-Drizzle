//! What stands ready at the start of a stage: the parts of each boss, and the
//! pursuer that follows the player through one of the stages.
use super::widescreen;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

/// The first part of a boss uses this slot, and others those below it.
const FIRST: usize = 0x17;
/// Present, but without an effect on the player yet.
const WAITING: u8 = 0x40;
const FLIPPED: u8 = 0x80;
const PURSUED_STAGE: u8 = 5;
const PURSUER: u8 = 0x57;
const FLAME: u8 = 0x35;
const BARRIER: u8 = 0x67;

impl Hardware {
    /// Put a part at its place from the table of all parts.
    fn place_part(&mut self, slot: usize, part: u8) {
        self.reset_object(slot);
        self.ram[OBJ_XLO + slot] = self.lookup(tables::ARENA_PART_X, part);
        self.ram[OBJ_YLO + slot] = self.lookup(tables::ARENA_PART_Y, part);
        self.ram[OBJ_TYPE + slot] = self.lookup(tables::ARENA_PART_KINDS, part);
        self.ram[OBJ_VARIANT + slot] = 0;
    }
    fn clear_boss(&mut self) {
        self.ram[BOSS_WORK..BOSS_WORK + 8].fill(0);
        self.ram[BOSS_PHASE..BOSS_PHASE + 16].fill(0);
        self.ram[DEFEAT_CAUSE] = 0;
        self.ram[ATTACKER] = 0;
    }
    /// Add health to a part in the second loop of the game.
    fn strengthen(&mut self, slot: usize, more: u8) {
        if self.ram[BOSS_ACTIVE] >= 128 {
            self.ram[HEALTH + slot] = self.ram[HEALTH + slot].wrapping_add(more);
        }
    }
    fn use_background(&mut self, [first, second]: [u8; 2]) {
        self.use_tiles(0, first);
        self.use_tiles(1, second);
    }
}

impl Machine {
    /// Place the parts of a boss, from the first slot down.
    fn place_parts(
        &mut self,
        parts: std::ops::Range<u8>,
        mut prepare: impl FnMut(&mut Hardware, usize, u8),
    ) {
        for (i, part) in parts.enumerate() {
            let slot = FIRST - i;
            self.hw.ram[OBJECT_SLOT] = slot as u8;
            self.hw.place_part(slot, part);
            prepare(&mut self.hw, slot, part);
            self.init_object(slot, false);
        }
    }
    /// Mark the slot below the last part as the current one.
    fn finish_parts(&mut self) {
        self.hw.ram[OBJECT_SLOT] = self.hw.ram[OBJECT_SLOT].wrapping_sub(1);
    }

    /// Queue the tiles of a column, and load its part of the collision map.
    pub(super) fn draw_column(&mut self, column: u8) {
        // A new stage starts without the enemies near its entrance.
        self.hw.enemies_to = widescreen::AHEAD as u8;
        self.hw.request_column(column);
        self.stream_column();
    }
    /// Look up the properties of the stage, and place what follows the player.
    pub(super) fn load_stage(&mut self) {
        self.hw.load_stage_values();
        let r = &self.hw.ram;
        if r[STAGE_EXIT] == 0 || r[STAGE_INDEX] != PURSUED_STAGE {
            return;
        }
        self.hw.ram[OBJECT_SLOT] = FIRST as u8;
        self.hw.reset_object(FIRST);
        self.hw.use_tiles(4, 0x17);
        for (field, value) in [
            (OBJ_TYPE, PURSUER),
            (OBJ_ACTIVE, WAITING),
            (OBJ_XLO, 0xc0),
            (OBJ_XHI, 0xff),
            (OBJ_YLO, 0),
            (OBJ_YHI, 0),
        ] {
            self.hw.ram[field + FIRST] = value;
        }
        for place in [TICK_OFF, HALF_SECONDS, HALF_SECOND] {
            self.hw.ram[place] = 0;
        }
        self.init_object(FIRST, false);
    }

    /// Prepare the fight of a stage without an exit.
    pub(super) fn prepare_boss(&mut self) {
        let r = &mut self.hw.ram;
        if r[STAGE_PREPARED] < 128 {
            r.copy_within(TIMER_DIGITS..TIMER_DIGITS + 4, TIME_BONUS);
        }
        r[CAMERA_YLO] = 0;
        r[STAGE_CLOCK] = 60;
        r[STAGE_PREPARED] = 128;
        self.hw.put_ptr(STAGE_CLOCK_SECONDS, 300);
        match self.hw.ram[STAGE_INDEX] {
            0 => self.prepare_four_arms(),
            1 => self.prepare_row(),
            2 => self.prepare_quarters(),
            3 | 4 => self.prepare_halves(),
            5 => self.prepare_cores(),
            6 => self.prepare_flyers(),
            7 => self.prepare_turrets(),
            8 => self.prepare_last_core(),
            _ => {}
        }
    }
    fn prepare_four_arms(&mut self) {
        let h = &mut self.hw;
        for part in (0..4).rev() {
            let slot = FIRST - 3 + usize::from(part);
            h.place_part(slot, part);
            h.ram[HEALTH + slot] = 0x7f;
            h.ram[COLLISION_FLAGS + slot] = 2;
        }
        for place in [HALF_SECONDS, HALF_SECOND, OBJ_TIMER + FIRST, TICK_OFF] {
            h.ram[place] = 0;
        }
        let health = if h.ram[BOSS_ACTIVE] < 128 { 50 } else { 74 };
        h.ram[BOSS_WORK..BOSS_WORK + 3].copy_from_slice(&[health, 60, 2]);
        h.use_tiles(4, 0xb5);
        for i in 0..8 {
            h.ram[PALETTE_BACKUP + usize::from(i)] = h.lookup(tables::FOUR_ARMS_PALETTE, i);
        }
        h.ram[BACKDROP_COLOR] = h.ram[PALETTE_BACKUP + 3];
        h.apply_backdrop(PALETTE_BACKUP);
    }
    fn prepare_row(&mut self) {
        self.hw.clear_boss();
        for (i, part) in (0x0d..0x12).enumerate() {
            let slot = FIRST - i;
            self.hw.ram[OBJECT_SLOT] = slot as u8;
            self.hw.place_part(slot, part);
            self.hw.ram[OBJ_TIMER + slot] = 4;
            self.init_object(slot, false);
            self.hw.strengthen(slot, 8);
        }
        self.finish_parts();
        let h = &mut self.hw;
        h.ram[HALF_SECONDS] = 0;
        h.use_tiles(0, 0x38);
        h.ram[TICK_OFF] = 128;
        h.ram[CAMERA_YLO] = 24;
        h.ram[SCROLL_Y] = 23;
        for i in 0..4 {
            let color = h.lookup(tables::STAGE_PALETTE_4, 20 + i);
            h.ram[PALETTE_BUFFER + usize::from(i)] = color;
            h.ram[PALETTE_BACKUP + usize::from(i)] = color;
        }
    }
    fn prepare_quarters(&mut self) {
        for i in 0..4 {
            let slot = FIRST - usize::from(i);
            self.hw.ram[OBJECT_SLOT] = slot as u8;
            self.hw.place_part(slot, 4 + i);
            self.hw.ram[OBJ_TIMER + slot] = i;
            self.hw.ram[OBJ_POSE + slot] = i & 1;
            self.init_object(slot, false);
            self.hw.strengthen(slot, 24);
            let flip = self.hw.lookup(tables::QUARTER_FLIPS, i);
            self.hw.set_flip(slot, flip);
        }
        self.hw.ram[CHR_BANKS + 4] = 0xd7;
        self.hw.ram[CHR_BANKS + 5] = 0xd9;
    }
    fn prepare_halves(&mut self) {
        self.place_parts(8..11, |_, _, _| {});
        let h = &mut self.hw;
        h.ram[OBJ_RENDER_FLAGS + 22] |= FLIPPED;
        for (place, value) in [
            (OBJ_STATE + 23, 1),
            (OBJ_STATE + 22, 5),
            (OBJ_PHASE + 22, 2),
            (OBJ_TIMER + 22, 12),
            (OBJ_TIMER + 23, 12),
            (OBJ_DELAY + 23, 120),
            (OBJ_DELAY + 22, 240),
        ] {
            h.ram[place] = value;
        }
        h.use_tiles(0, 0x18);
        let speed: i8 = if h.ram[BOSS_ACTIVE] >= 128 { -2 } else { -1 };
        h.ram[VELOCITY_X + 21] = speed as u8;
        h.ram[VELOCITY_Y + 21] = speed as u8;
    }
    fn prepare_cores(&mut self) {
        let states = tables::CORE_STATES;
        self.hw.clear_boss();
        self.place_parts(0x12..0x15, |h, slot, part| {
            h.ram[OBJ_STATE + slot] = h.lookup(states, part - 11);
            h.ram[OBJ_PHASE + slot] = h.lookup(states, part - 8);
            h.ram[OBJ_DELAY + slot] = 60;
        });
        self.hw
            .ram
            .copy_within(HEALTH + 21..HEALTH + 24, PREVIOUS_HEALTH + 21);
        self.finish_parts();
        for place in [HALF_SECONDS, TICK_OFF, SCROLL_Y, CAMERA_YLO, CAMERA_YHI] {
            self.hw.ram[place] = 0;
        }
        // The barrier starts as a flame, whose properties it keeps.
        let barrier = usize::from(self.hw.ram[OBJECT_SLOT]);
        let h = &mut self.hw;
        h.reset_object(barrier);
        h.ram[OBJ_TYPE + barrier] = FLAME;
        h.ram[OBJ_POSE + barrier] = 1;
        h.ram[OBJ_XLO + barrier] = h.ram[OBJ_XLO];
        h.ram[OBJ_XHI + barrier] = 4;
        h.ram[OBJ_YLO + barrier] = h.ram[CAMERA_YLO];
        self.init_object(barrier, false);
        let h = &mut self.hw;
        h.ram[OBJ_RENDER_FLAGS + barrier] |= FLIPPED;
        for (field, value) in [
            (OBJ_STATE, 128),
            (OBJ_ACTIVE, WAITING),
            (OBJ_XLO, 8),
            (OBJ_XHI, 0),
            (OBJ_POSE, 2),
            (OBJ_TYPE, BARRIER),
            (COLLISION_FLAGS, 1),
        ] {
            h.ram[field + barrier] = value;
        }
        h.use_tiles(4, 0xef);
        h.use_tiles(5, 0xf1);
        h.use_background([0x34, 0x36]);
        if h.ram[BOSS_ACTIVE] >= 128 {
            let first = h.ram[RANDOM_SEED] & 3;
            for i in 0..3 {
                h.ram[HEALTH + 21 + usize::from(i)] = h.lookup(states, first + i);
            }
        }
    }
    fn prepare_flyers(&mut self) {
        self.hw.clear_boss();
        self.place_parts(0x15..0x1a, |_, _, _| {});
        self.finish_parts();
        let h = &mut self.hw;
        for (place, value) in [
            (VELOCITY_X + 23, 255),
            (VELOCITY_Y + 22, 255),
            (OBJ_ACTIVE + 22, WAITING),
            (OBJ_ACTIVE + 23, WAITING),
            (OBJ_STATE + 23, 128),
            (OBJ_POSE + 22, 2),
            (BOSS_WORK + 7, 128),
            (BOSS_WORK + 2, 180),
            (OBJ_STATE + 19, 80),
        ] {
            h.ram[place] = value;
        }
        h.use_tiles(4, 0x14);
        h.use_tiles(5, 0x15);
        h.use_background([0x2c, 0x2e]);
        if h.ram[BOSS_ACTIVE] >= 128 {
            h.ram[BOSS_WORK + 5] = 4;
        }
    }
    fn prepare_turrets(&mut self) {
        self.hw.clear_boss();
        self.place_parts(0x1a..0x1d, |_, _, _| {});
        self.finish_parts();
        let h = &mut self.hw;
        h.use_tiles(4, 0x1e);
        h.use_background([0x30, 0x32]);
        for (slot, pose, place) in [(21, 4, 0), (22, 5, 6), (23, 6, 12)] {
            h.ram[OBJ_POSE + slot] = pose;
            h.ram[OBJ_STATE + slot] = place;
            h.ram[COLLISION_FLAGS + slot] = 5;
        }
        h.ram[BOSS_WORK] = h.ram[HEALTH + 23];
        h.ram[BOSS_WORK + 3] = 0;
        h.ram[BOSS_WORK + 4] = 0x55;
    }
    fn prepare_last_core(&mut self) {
        self.hw.clear_boss();
        for (slot, part) in [(FIRST, 0x1e), (FIRST - 1, 0x1d)] {
            self.hw.ram[OBJECT_SLOT] = slot as u8;
            self.hw.place_part(slot, part);
            self.init_object(slot, false);
        }
        let h = &mut self.hw;
        h.use_background([0x3a, 0x3c]);
        for (place, value) in [
            (BOSS_WORK + 5, 40),
            (BOSS_WORK + 6, 1),
            (BOSS_PART, 1),
            (BOSS_TIME, 0x23),
            (BOSS_MOVING, 0x2e),
            (BOSS_WAITING, 2),
            (HUD_HIDDEN, 0),
            (TIMER_DIGITS, 0),
            (TIMER_DIGITS + 1, 3),
            (TIMER_DIGITS + 2, 0),
            (TIMER_DIVIDER, 60),
        ] {
            h.ram[place] = value;
        }
    }
}
