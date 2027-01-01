//! Events that start at certain columns of a stage and may go on for a while,
//! such as formations of flyers and enemies that hatch out of the ground.
use super::physics::collision_address;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

impl Hardware {
    /// The collision cell at a position of the stage.
    pub(super) fn cell_at(&mut self, x: u16, y: u16) -> u8 {
        let cell = collision_address(x, y as u8, self.ram[STAGE_END + 1]);
        self.read(cell)
    }
    /// Remember where the event creates its objects.
    fn place_event(&mut self, event: u8) {
        let x = u16::from(self.lookup(tables::EVENT_X, event));
        let x = self.ptr(CAMERA_XLO).wrapping_add(x);
        self.put_ptr(EVENT_COUNTERS, x);
        let y = self.lookup(tables::EVENT_Y, event);
        self.ram[EVENT_COUNTERS + 2] = y.wrapping_add(self.ram[CAMERA_YLO]);
        self.ram[LIVE_ENEMIES] = 0;
    }
    fn place_at_event(&mut self, slot: usize) {
        self.set_object_x(slot, self.ptr(EVENT_COUNTERS));
        self.set_object_y(slot, self.ram[EVENT_COUNTERS + 2].into());
    }
    /// Put a hatching enemy on the ground or under the ceiling.
    fn bury(&mut self, slot: usize, x: u16, ceiling: bool) {
        let mut y = if ceiling { 0 } else { 224 };
        while self.cell_at(x, y) >= 128 {
            y = match if ceiling { y + 16 } else { y.wrapping_sub(16) } {
                next if next < 256 => next,
                _ => break,
            };
        }
        if ceiling {
            self.ram[OBJ_RENDER_FLAGS + slot] |= 128;
            self.set_object_y(slot, y);
        } else {
            self.set_object_y(slot, y.wrapping_sub(16));
        }
        self.ram[OBJ_DELAY + slot] = 128;
        self.shift_x(slot, -4);
        self.ram[OBJ_STATE + slot] = 3;
        self.ram[OBJ_TYPE + slot] = 0x89;
        self.ram[COLLISION_FLAGS + slot] = 5;
    }
    /// Find the first opening beyond the right edge of the screen.
    fn enter_through_gap(&mut self, slot: usize) {
        let x = self.ptr(CAMERA_XLO).wrapping_add(0x108);
        let mut cell = collision_address(x, 0, self.ram[STAGE_END + 1]);
        let mut y = 0u8;
        while self.read(cell) & 1 == 0 {
            y = y.wrapping_add(16);
            cell += 20;
            if cell >= (COLLISION_GRID + 300) as u16 {
                break;
            }
        }
        self.set_object_x(slot, x.wrapping_sub(8));
        self.set_object_y(slot, u16::from(y).wrapping_sub(8));
        self.ram[OBJ_STATE + slot] = 2;
    }
}

impl Machine {
    /// Create an object for an event. It gets its place before its properties.
    pub(super) fn create(
        &mut self,
        kind: u8,
        setup: impl FnOnce(&mut Hardware, usize),
    ) -> Option<usize> {
        let slot = self.hw.free_object().ok()?;
        self.hw.ram[OBJECT_SLOT] = slot as u8;
        self.hw.reset_object(slot);
        self.hw.ram[OBJ_TYPE + slot] = kind;
        setup(&mut self.hw, slot);
        self.init_object(slot, false);
        Some(self.hw.ram[OBJECT_SLOT].into())
    }

    /// Start the event of the camera's column, once.
    pub(super) fn start_stage_event(&mut self) {
        let h = &mut self.hw;
        let columns = h.data.entry(tables::EVENT_COLUMNS, h.ram[LEVEL].into());
        let event = h.read(columns + u16::from(h.ram[CAMERA_COLUMN]));
        if std::mem::replace(&mut h.ram[STAGE_EVENT], event) == event || event == 0 {
            return;
        }
        match event {
            0x01 | 0x02 | 0x09 | 0x22 => {
                h.place_event(event);
                h.ram[EVENT_DELAY] = 1;
            }
            0x03 | 0x04 => h.place_event(event),
            0x05 => self.surround_player(),
            0x06 => {
                if h.ram[BOSS_WORK] == 0 {
                    h.ram[BOSS_WORK] = 0x40;
                    let kind = h.lookup(tables::EVENT_KINDS, event);
                    self.create(kind, |h, slot| {
                        h.place_event(event);
                        h.place_at_event(slot);
                    });
                }
            }
            0x07 => {
                let stage = h.ram[LEVEL] & 7;
                let place = h.lookup(tables::LONE_FLYER_PLACES, stage);
                self.create_formation_enemy(place);
            }
            0x08 => {
                let stage = h.ram[LEVEL] & 7;
                for i in (0..4).rev() {
                    let place = self.hw.lookup(tables::FOUR_FLYER_PLACES, stage * 4 + i);
                    if self.create_formation_enemy(place).is_none() {
                        break;
                    }
                    self.hw.ram[PALETTE_UPLOAD] = 128;
                }
            }
            0x0e..=0x1d => self.hatch(event),
            0x1e..=0x21 => self.drop_crusher(event),
            _ => {}
        }
    }
    fn create_formation_enemy(&mut self, place: u8) -> Option<usize> {
        let slot = self.create(0x1b, |h, slot| h.ram[OBJ_STATE + slot] = place)?;
        self.hw.ram[PARENT_SLOT] = slot as u8;
        self.prepare_object(slot);
        Some(slot)
    }
    /// Four flyers appear around the screen, unless some are left.
    fn surround_player(&mut self) {
        let r = &mut self.hw.ram;
        if (1..OBJECT_SLOTS).any(|i| r[OBJ_TYPE + i] == 0x0a && r[OBJ_ACTIVE + i] >= 128) {
            return;
        }
        r[LIVE_ENEMIES..EVENT_COUNTERS + 3].fill(30);
        for i in (0..4).rev() {
            let created = self.create(0x0a, |h, slot| {
                let x = h.lookup(tables::SURROUNDING_PLACES, i);
                let y = h.lookup(tables::SURROUNDING_PLACES, i + 4);
                h.set_object_x(slot, h.ptr(CAMERA_XLO).wrapping_add(x.into()));
                h.ram[OBJ_YLO + slot] = h.ram[CAMERA_YLO].wrapping_add(y);
            });
            let Some(slot) = created else {
                return;
            };
            let h = &mut self.hw;
            h.ram[OBJ_RENDER_FLAGS + slot] = h.lookup(tables::SURROUNDING_DELAYS, i + 4);
            h.ram[OBJ_TIMER + slot] = i;
            h.ram[OBJ_DELAY + slot] = h.lookup(tables::SURROUNDING_DELAYS, i);
            self.link_object(slot);
        }
    }
    fn hatch(&mut self, event: u8) {
        let number = event.wrapping_sub(0x0e);
        self.hw.ram[LIVE_ENEMIES] = number;
        let column = self.hw.ram[CAMERA_COLUMN];
        if self.hw.column_loaded(column) {
            return;
        }
        let Some(slot) = self.create(0x43, |_, _| {}) else {
            return;
        };
        let h = &mut self.hw;
        h.ram[CONTACT + slot] = column;
        let x = h.lookup(tables::EVENT_X, event);
        let x = h.ptr(CAMERA_XLO).wrapping_add(x.into());
        h.set_object_x(slot, x);
        // The first eight stand where the player does, the others opposite.
        let ceiling = (h.ram[GRAVITY] >= 128) == (number < 8);
        h.bury(slot, x, ceiling);
    }
    /// A crusher has a moving part, and a body that only looks solid.
    fn drop_crusher(&mut self, event: u8) {
        let column = self.hw.ram[CAMERA_COLUMN];
        if self.hw.column_loaded(column) {
            return;
        }
        let x = self.hw.lookup(tables::EVENT_X, event);
        let x = self.hw.ptr(CAMERA_XLO).wrapping_add(x.into());
        let Some(crusher) = self.create(0x44, |h, slot| {
            h.ram[PRIORITY_SOUND] = 0x2c;
            h.ram[LIVE_ENEMIES] = slot as u8;
            h.ram[CONTACT + slot] = column;
            h.set_object_x(slot, x);
            h.ram[OBJ_YLO + slot] = 104;
        }) else {
            return;
        };
        self.hw.ram[COLLISION_FLAGS + crusher] &= !2;
        let x = x.wrapping_add(8);
        let part = self.create(0x45, |h, slot| {
            h.set_object_x(slot, x);
            h.set_object_y(slot, 160u16.wrapping_sub(256));
            h.ram[OBJ_STATE + slot] = crusher as u8;
            h.ram[OBJ_TIMER + crusher] = slot as u8;
        });
        if part.is_some() {
            self.create(0x46, |h, slot| {
                h.set_object_x(slot, x);
                h.ram[OBJ_YLO + slot] = 224;
            });
        }
    }

    /// The part of an event that runs in every frame.
    pub(super) fn run_stage_event(&mut self, event: u8) {
        match event {
            0x01..=0x04 => {
                self.send_enemy();
            }
            0x09 => self.send_formation_enemy(),
            0x0a..=0x0d => {
                if let Some(slot) = self.send_enemy() {
                    self.hw.ram[PARENT_SLOT] = slot as u8;
                    self.hw.enter_through_gap(slot);
                    self.prepare_object(slot);
                }
            }
            0x22 => {
                if let Some(slot) = self.send_enemy() {
                    self.hw.ram[PARENT_SLOT] = slot as u8;
                    self.send_mine(slot);
                }
            }
            _ => {}
        }
    }
    /// Whether the event may create its next enemy.
    fn event_is_due(&mut self, limit: u8) -> bool {
        let r = &mut self.hw.ram;
        if r[EVENT_DELAY] != 0 {
            r[EVENT_DELAY] -= 1;
            return false;
        }
        r[LIVE_ENEMIES] < limit
    }
    /// Create the next enemy of the event, and return the current object.
    fn send_enemy(&mut self) -> Option<usize> {
        if !self.event_is_due(4) {
            return None;
        }
        self.event_enemy(|h, slot| h.place_at_event(slot))
    }
    fn send_formation_enemy(&mut self) {
        if !self.event_is_due(10) {
            return;
        }
        let number = self.hw.ram[LIVE_ENEMIES];
        let place = self.hw.lookup(tables::FORMATION_ORDER, number);
        if let Some(slot) = self.event_enemy(|h, slot| h.ram[OBJ_STATE + slot] = place) {
            self.hw.ram[PARENT_SLOT] = slot as u8;
            self.hw.ram[PALETTE_UPLOAD] = 128;
            self.prepare_object(slot);
        }
    }
    fn event_enemy(&mut self, setup: impl FnOnce(&mut Hardware, usize)) -> Option<usize> {
        let slot = self.hw.free_object().ok()?;
        let h = &mut self.hw;
        let event = h.ram[STAGE_EVENT];
        h.ram[OBJECT_SLOT] = slot as u8;
        h.ram[LIVE_ENEMIES] += 1;
        h.ram[OBJ_TYPE + slot] = h.lookup(tables::EVENT_KINDS, event);
        h.ram[EVENT_DELAY] = h.lookup(tables::EVENT_DELAYS, event);
        h.reset_object(slot);
        self.link_object(slot);
        setup(&mut self.hw, slot);
        self.init_object(slot, false);
        Some(self.hw.ram[OBJECT_SLOT].into())
    }
    /// Mines come from the right, at heights that follow a pattern.
    fn send_mine(&mut self, slot: usize) {
        let h = &mut self.hw;
        h.ram[EVENT_DELAY] = h.lookup(tables::MINE_PATTERN, 0);
        let step = h.ram[EVENT_COUNTERS + 2].wrapping_add(1);
        let step = if step == 10 { 0 } else { step };
        h.ram[EVENT_COUNTERS + 2] = step;
        let row = h.lookup(tables::MINE_PATTERN, step.wrapping_add(2));
        h.ram[OBJ_YLO + slot] = h.lookup(tables::MINE_HEIGHTS, row);
        let x = h.ptr(CAMERA_XLO).wrapping_add(0x108);
        h.set_object_x(slot, x);
        h.ram[VELOCITY_X + slot] = 254;
    }
}
