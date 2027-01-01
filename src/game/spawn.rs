//! Creating objects: stage columns, shots and other released objects, and the
//! properties that each kind starts with.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

const ITEM: u8 = 0x24;
const SPECIAL_ITEM: u8 = 0x68;
/// The last mark of an enemy column and of its items.
const ITEMS: u8 = 0x80;
const MAP_CELLS: u16 = 15 * 20;

/// A vertical position in a looping stage, which is 240 pixels tall.
pub(super) fn wrap_row(y: u16) -> u8 {
    (y % 240) as u8
}

/// Objects of the current stage: a kind and a row for each column.
#[derive(Clone, Copy)]
struct StageObjects {
    enemies: [u16; 2],
    items: [u16; 2],
}

impl Hardware {
    /// Find a slot for an object, from the last one down. The first four belong
    /// to the player. Without space the result is the slot where the search
    /// ended, which some of the original's routines then go on to use.
    pub(super) fn free_object(&self) -> Result<usize, usize> {
        match self.ram[OBJ_ACTIVE..OBJ_ACTIVE + OBJECT_SLOTS]
            .iter()
            .rposition(|&active| active == 0)
        {
            Some(slot) if slot >= 4 => Ok(slot),
            Some(slot) => Err(slot),
            None => Err(255),
        }
    }
    pub(super) fn remove_object(&mut self, slot: usize) {
        self.ram[OBJ_ACTIVE + slot] = 0;
        self.ram[OBJ_XHI + slot] = 128;
    }
    /// Remove an object and let its column load again.
    pub(super) fn unload_object(&mut self, slot: usize) {
        self.remove_object(slot);
        self.ram[CONTACT + slot] = 128;
    }
    pub(super) fn stop_object(&mut self, slot: usize) {
        self.ram[VELOCITY_X + slot] = 0;
        self.ram[VELOCITY_Y + slot] = 0;
    }
    pub(super) fn shift_x(&mut self, slot: usize, distance: i16) {
        let x = self.object_position(slot).0;
        self.set_object_x(slot, x.wrapping_add_signed(distance));
    }
    pub(super) fn shift_y(&mut self, slot: usize, distance: i16) {
        let y = self.object_position(slot).1;
        self.set_object_y(slot, y.wrapping_add_signed(distance));
    }
    /// Place an object relative to another one.
    pub(super) fn place_at(&mut self, slot: usize, other: usize, dx: i16, dy: i16) {
        let (x, y) = self.object_position(other);
        self.set_object_x(slot, x.wrapping_add_signed(dx));
        self.set_object_y(slot, y.wrapping_add_signed(dy));
    }
    /// The same within one page, for looping stages and single screens.
    pub(super) fn place_on_screen(&mut self, slot: usize, other: usize, dx: i16, dy: i8) {
        let (x, y) = self.object_position(other);
        self.set_object_x(slot, x.wrapping_add_signed(dx));
        self.ram[OBJ_YLO + slot] = (y as u8).wrapping_add_signed(dy);
    }
    /// Replace the two flip bits, which the tables keep as in the sprites.
    pub(super) fn set_flip(&mut self, slot: usize, flip: u8) {
        let flags = &mut self.ram[OBJ_RENDER_FLAGS + slot];
        *flags = *flags & 0x3f | flip;
    }
    pub(super) fn use_tiles(&mut self, window: usize, bank: u8) {
        self.ram[CHR_BANKS + window] = bank;
        self.ram[CHR_DIRTY] = 128;
    }
    pub(super) fn lookup(&self, table: Table, index: u8) -> u8 {
        self.table(table, index.into())
    }
    /// A speed in one of sixteen directions, from a table for each axis.
    pub(super) fn launch(&mut self, slot: usize, direction: u8, [x, y]: [Table; 2]) {
        self.ram[VELOCITY_X + slot] = self.lookup(x, direction);
        self.ram[VELOCITY_Y + slot] = self.lookup(y, direction);
    }

    /// Copy a kind's colors into its palettes. Palettes 0 and 1 are the
    /// player's. The game keeps its palettes from last to first.
    fn load_object_colors(&mut self, kind: u8) {
        let colors = self.data.entry(tables::OBJECT_PALETTES_ROOT, 0) + u16::from(kind & 127) * 8;
        let main = self.ram[FLIP_ATTRIBUTES] & 3;
        let second = self.ram[SPRITE_ATTRIBUTES];
        for (palette, from) in [(main, colors), (second, colors + 4)] {
            if palette < 2 || (from != colors && second == main) {
                continue;
            }
            let start = usize::from((palette ^ 3) << 2);
            for i in 0..4 {
                let color = self.read(from + i);
                self.ram[PALETTE_BUFFER + start + usize::from(i)] = color;
                self.ram[PALETTE_BACKUP + start + usize::from(i)] = color;
            }
            self.ram[PALETTE_BUFFER + start + 3] = self.ram[BACKDROP_COLOR];
        }
    }

    /// Move an object of a new column to the nearest floor below it, or to the
    /// ceiling above it when it is upside down.
    fn settle(&mut self, slot: usize) {
        let y = self.ram[OBJ_YLO + slot];
        let flipped = self.ram[OBJ_RENDER_FLAGS + slot] >= 128;
        let edge = if flipped {
            y.checked_sub(1).unwrap_or(239)
        } else {
            let shape = self.ptr(ATTRIBUTE_PTR);
            let bottom = self.read(shape + 0x5e).wrapping_add(y);
            let bottom = self.read(shape + 0x60).wrapping_add(bottom);
            wrap_row(bottom.wrapping_add(1).into())
        };
        let column = self.lookup(tables::GRID_COLUMNS, self.ram[STREAM_COLUMN]);
        let row = self.data.entry(tables::GRID_STARTS, (edge >> 4).into());
        let mut cell = row + u16::from(column);
        for _ in 0..15 {
            if self.ram[COLLISION_GRID + usize::from(cell)] >= 128 {
                break;
            }
            let y = &mut self.ram[OBJ_YLO + slot];
            if flipped {
                *y = match y.checked_sub(16) {
                    Some(y) => y,
                    None => y.wrapping_add(224),
                };
                cell = (cell + MAP_CELLS - 20) % MAP_CELLS;
            } else {
                *y = y.wrapping_add(16);
                if *y >= 240 {
                    *y -= 240;
                }
                cell = (cell + 20) % MAP_CELLS;
            }
        }
        if flipped {
            return;
        }
        let inside = edge & 15;
        let y = self.ram[OBJ_YLO + slot];
        self.ram[OBJ_YLO + slot] = y.wrapping_sub(inside);
        if y < inside {
            if self.ram[VERTICAL_WRAP] == 0 {
                let page = &mut self.ram[OBJ_YHI + slot];
                *page = page.wrapping_sub(1);
            } else {
                self.ram[OBJ_YLO + slot] = y.wrapping_sub(inside).wrapping_add(240);
            }
        }
    }

    fn stage_objects(&mut self) -> StageObjects {
        let lists = self.data.entry(tables::STAGE_OBJECTS_ROOT, 0) + u16::from(self.ram[LEVEL]) * 8;
        let mut list = |i: u16| self.word(lists + 2 * i);
        StageObjects {
            enemies: [list(0), list(1)],
            items: [list(2), list(3)],
        }
    }
    /// Whether an object of this column is still in play.
    pub(super) fn column_loaded(&self, mark: u8) -> bool {
        (4..OBJECT_SLOTS)
            .any(|slot| self.ram[OBJ_ACTIVE + slot] != 0 && self.ram[CONTACT + slot] == mark)
    }
}

impl Machine {
    /// Give an object the properties of its kind. Objects of a stage column
    /// also settle on the ground.
    pub(super) fn init_object(&mut self, slot: usize, settle: bool) {
        let h = &mut self.hw;
        let kind = h.ram[OBJ_TYPE + slot];
        let definition = h.data.entry(tables::SPRITES_ROOT, 0) + u16::from(kind.wrapping_mul(2));
        let definition = h.word(definition);
        h.put_ptr(ATTRIBUTE_PTR, definition);
        let [flags, second, health, collision, variant] =
            std::array::from_fn(|i| h.read(definition + i as u16));
        h.ram[OBJ_RENDER_FLAGS + slot] = flags;
        h.ram[FLIP_ATTRIBUTES] = flags & 3;
        h.ram[SPRITE_ATTRIBUTES] = second;
        h.ram[HEALTH + slot] = health;
        h.ram[COLLISION_FLAGS + slot] = collision;
        h.ram[OBJ_VARIANT + slot] = variant;
        h.ram[OBJECT_SLOT] = slot as u8;
        h.ram[PARENT_SLOT] = slot as u8;
        self.prepare_object(slot);
        // Some kinds create a partner first. The rest then applies to that one.
        let h = &mut self.hw;
        let slot = usize::from(h.ram[OBJECT_SLOT]);
        h.load_object_colors(h.ram[OBJ_TYPE + slot]);
        if settle && h.ram[COLLISION_FLAGS + slot] >= 128 {
            h.settle(slot);
        }
    }
    /// Create an object that another one releases.
    pub(super) fn release(
        &mut self,
        parent: usize,
        setup: impl FnOnce(&mut Hardware, usize),
    ) -> Result<usize, usize> {
        let slot = self.hw.free_object()?;
        self.release_into(slot, parent, setup);
        Ok(slot)
    }
    pub(super) fn release_into(
        &mut self,
        slot: usize,
        parent: usize,
        setup: impl FnOnce(&mut Hardware, usize),
    ) {
        self.hw.ram[OBJECT_SLOT] = slot as u8;
        self.hw.reset_object(slot);
        setup(&mut self.hw, slot);
        self.init_object(slot, false);
        self.hw.ram[OBJECT_SLOT] = parent as u8;
    }

    /// Create the enemy or item of the column that is being drawn.
    fn load_object(&mut self, kind: u8, rows: u16, item: bool) -> bool {
        let Ok(slot) = self.hw.free_object() else {
            return false;
        };
        let h = &mut self.hw;
        h.ram[OBJECT_SLOT] = slot as u8;
        h.reset_object(slot);
        if kind < 128 {
            h.ram[OBJ_TYPE + slot] = kind;
        } else {
            // The number of the item is its frame, in one of two poses.
            h.ram[OBJ_TYPE + slot] = ITEM;
            h.ram[OBJ_POSE + slot] = kind >> 3 & 1;
            h.ram[OBJ_FRAME + slot] = kind & 7;
            h.ram[ANIMATING + slot] = 0;
            if !item && kind & 0xf0 == 0x90 {
                h.ram[OBJ_TYPE + slot] = SPECIAL_ITEM;
                h.ram[OBJ_POSE + slot] += 2;
            }
        }
        let column = h.ram[STREAM_COLUMN];
        h.ram[OBJ_YLO + slot] = h.read(rows + u16::from(column));
        h.ram[CONTACT + slot] = if item { column | ITEMS } else { column };
        let number = if item { column & 127 } else { column };
        h.set_object_x(slot, u16::from(number) * 16);
        let settle = h.ram[SKIP_ENEMIES] < 128;
        self.init_object(slot, settle);
        true
    }
    /// Load the objects of a column as it is drawn, unless they are present.
    pub(super) fn load_column_objects(&mut self) {
        self.start_stage_event();
        let StageObjects { enemies, items } = self.hw.stage_objects();
        let column = self.hw.ram[STREAM_COLUMN];
        for ([kinds, rows], item) in [(enemies, false), (items, true)] {
            let kind = self.hw.read(kinds + u16::from(column));
            let mark = if item { column | ITEMS } else { column };
            if kind != 0 && !self.hw.column_loaded(mark) {
                self.load_object(kind, rows, item);
            }
        }
    }
    /// Stages that scroll along a path bring their objects in from any side.
    /// The row of such an object is a place on the border of the screen.
    pub(super) fn load_path_objects(&mut self) {
        let r = &mut self.hw.ram;
        let camera = r[CAMERA_COLUMN];
        r[CAMERA_COLUMN] = r[PATH_COLUMN];
        self.start_stage_event();
        let r = &mut self.hw.ram;
        r[CAMERA_COLUMN] = camera;
        let column = r[PATH_LAST_COLUMN];
        let stream = std::mem::replace(&mut r[STREAM_COLUMN], column);
        r[SKIP_ENEMIES] = 128;
        let StageObjects { enemies, items } = self.hw.stage_objects();
        for ([kinds, rows], item) in [(enemies, false), (items, true)] {
            let kind = self.hw.read(kinds + u16::from(column));
            // Only enemies are checked. An item may appear twice.
            if kind == 0
                || (!item && self.hw.column_loaded(column))
                || !self.load_object(kind, rows, item)
            {
                continue;
            }
            let h = &mut self.hw;
            let slot = usize::from(h.ram[PARENT_SLOT]);
            let place = h.ram[OBJ_YLO + slot];
            for (field, table) in [
                (OBJ_YLO, tables::SPAWN_PLACE_Y),
                (OBJ_YHI, tables::SPAWN_PLACE_ROW),
                (OBJ_XLO, tables::SPAWN_PLACE_X),
                (OBJ_XHI, tables::SPAWN_PLACE_SCREEN),
            ] {
                h.ram[field + slot] = h.lookup(table, place);
            }
            h.ram[OBJECT_SLOT] = slot as u8;
            self.link_object(slot);
        }
        self.hw.ram[STREAM_COLUMN] = stream;
    }
}
