//! A camera crossing streams one 16-pixel strip of tiles, colors and collision.
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::{at, tables},
    video::Column,
};

impl Hardware {
    pub(super) fn track_camera(&mut self, right: bool) -> Option<u8> {
        let x = self.object_position(0).0;
        let end = self.ptr(CAMERA_END);
        if right {
            if x < 120 {
                return None;
            }
            self.put_ptr(CAMERA_XLO, (x - 120).min(end));
            if x - 120 >= end {
                self.ram[CAMERA_X_FRACTION] = 0;
            }
        } else {
            if self.ram[OBJ_XHI] == self.ram[STAGE_END + 1] && self.ram[OBJ_XLO] >= 120 {
                return None;
            }
            self.put_ptr(CAMERA_XLO, x.saturating_sub(120));
        }
        let forward = match self.ram[VELOCITY_X] as i8 {
            0 if self.ram[PAD1] & SIDEWAYS == 0 => return None,
            0 => self.ram[PAD1] & RIGHT != 0,
            speed => speed > 0,
        };
        let edge = self
            .ptr(CAMERA_XLO)
            .wrapping_add(if forward { 8 } else { 0 });
        self.put_ptr(PROBE_X, edge);
        let column = (edge >> 4) as u8;
        self.ram[STREAM_COLUMN] = column & 15;
        if column == self.ram[CAMERA_COLUMN] {
            return None;
        }
        self.ram[CAMERA_COLUMN] = column;
        self.ram[SKIP_ENEMIES] = if right { 0 } else { 128 };
        if right {
            let ahead = column.wrapping_add(17);
            (ahead < 128).then_some(ahead)
        } else {
            Some(column.saturating_sub(1))
        }
    }
    pub(super) fn vertical_camera(&mut self) {
        let velocity = self.ram[CAMERA_DY] as i8;
        let platform = self.ptr(PUSH_Y) as i16;
        self.ram[DIGIT_SCRATCH] = velocity.unsigned_abs();
        let up = if platform.unsigned_abs() as u8 >= velocity.unsigned_abs() {
            self.ram[PUSH_Y] >= 128
        } else {
            velocity < 0
        };
        let y = u16::from(self.ram[OBJ_YLO]);
        let screen = (y + 240 - u16::from(self.ram[CAMERA_YLO])) % 240;
        let limit = if up { 88 } else { 120 };
        if (screen < limit) == up {
            self.ram[CAMERA_YLO] = ((y + 240 - limit) % 240) as u8;
        }
        self.ram[SCROLL_X] = self.ram[CAMERA_XLO];
    }
    pub(super) fn request_column(&mut self, col: u8) {
        self.ram[STREAM_COLUMN] = col;
        self.ram[STREAM_BLOCK_COLUMN] = col / 2;
        self.ram[PROBE_Y] = (col & 1) << 7;
        self.ram[ROW_SIZE] = self.ram[STAGE_WIDTH] << 3;
    }
    fn column_header(&mut self) {
        let col = self.ram[STREAM_COLUMN];
        let page = 0x20 | ((col & 16) >> 2);
        self.ram[VRAM_QUEUE..VRAM_QUEUE + 3].copy_from_slice(&[2, page, (col & 15) * 2]);
        self.ram[QUEUE_WRITE] = 3;
        self.ram[ATTRIBUTE_PTR + 1] = page | 3;
        self.ram[ATTRIBUTE_PTR] = 0xc0 | ((col & 15) >> 1);
    }
    /// Look up the eight blocks of this column. Record their colors and the
    /// half of their collision cells that the column covers.
    fn map_column(&mut self) {
        let side = usize::from(self.ram[PROBE_Y] >> 7);
        let first = usize::from(self.ram[STREAM_BLOCK_COLUMN]);
        let row_size = usize::from(self.ram[ROW_SIZE]);
        let column = self.table(tables::GRID_COLUMNS, self.ram[STREAM_COLUMN].into());
        self.terrain[usize::from(self.ram[STREAM_COLUMN]) % 20] = Some(Column {
            level: self.ram[LEVEL],
            number: self.ram[STREAM_COLUMN],
        });
        // Eight 32-pixel blocks, clipped to fifteen rows of collision cells.
        for block in (0..8).rev() {
            let row = 7 - block;
            let (id, shape) = self.data.block(self.ram[LEVEL], first + row * row_size);
            self.ram[COLUMN_BLOCKS + block] = id;
            self.ram[COLUMN_PALETTES + block] = shape.palettes;
            let start = self.data.entry(tables::GRID_ROWS, block as u16);
            let cell = COLLISION_GRID + usize::from(column) + usize::from(start);
            self.put_ptr(COLLISION_CELL_PTR, cell as u16);
            self.ram[cell] = shape.collision[side];
            if block != 0 {
                self.ram[cell + 20] = shape.collision[side + 2];
            }
        }
        self.ram[SUPPORT_TILES] = column;
    }
    fn queue_tiles(&mut self) {
        self.video.queued = Some(Column {
            level: self.ram[LEVEL],
            number: self.ram[STREAM_COLUMN],
        });
        let stage = self.data.stage(self.ram[LEVEL]);
        let set = &self.data.block_sets[stage.block_set];
        let side = usize::from(self.ram[PROBE_Y] >> 7) * 2;
        let mut cursor = VRAM_QUEUE + usize::from(self.ram[QUEUE_WRITE]);
        for block in (0..8).rev() {
            let id = self.ram[COLUMN_BLOCKS + block];
            let tiles = set.get(usize::from(id)).map_or([0; 16], |b| b.tiles);
            for row in 0..4 {
                self.ram[cursor] = tiles[side + 4 * row];
                self.ram[cursor + 32] = tiles[side + 4 * row + 1];
                cursor += 1;
            }
        }
        self.ram[PROBE_X] = 255;
        cursor += 32;
        let mut attr = self.ptr(ATTRIBUTE_PTR);
        for block in (0..8).rev() {
            let [hi, lo] = attr.to_be_bytes();
            let color = self.ram[COLUMN_PALETTES + block];
            self.ram[cursor..cursor + 5].copy_from_slice(&[4, hi, lo, 1, color]);
            cursor += 5;
            attr += 8;
        }
        self.put_ptr(ATTRIBUTE_PTR, attr);
        self.ram[cursor] = 5;
        self.ram[cursor + 1] = 0;
        self.ram[QUEUE_WRITE] = (cursor + 1 - VRAM_QUEUE) as u8;
        self.ram[QUEUE_READ] = 0;
    }
}

impl Machine {
    pub(super) fn stream_column(&mut self) -> Result<(), String> {
        self.hw.column_header();
        self.stream_column_data()
    }
    pub(super) fn stream_column_data(&mut self) -> Result<(), String> {
        let previous = self.hw.ram[ACTIVE_GROUP];
        self.hw.map_column();
        self.hw.queue_tiles();
        self.reg.x = self.hw.ram[QUEUE_WRITE];
        self.reg.y = 255;
        // The wide view loads enemies on its own, earlier than their columns.
        if self.hw.ram[SKIP_ENEMIES] < 128 && !self.hw.wide_stage() {
            self.hw.enemies_to = self.hw.ram[STREAM_COLUMN];
            self.call(at::COMMON_CE45, at::COMMON_CC57)?;
        }
        self.select_group(previous);
        Ok(())
    }
}
