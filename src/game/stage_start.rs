//! From one stage to the next: leave through an exit, set up the new stage,
//! draw it and let it appear.
use super::screens::{RED_ALERT, STAGE_NAME};
use super::stage_clear::Clearing;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

/// The stages of one loop of the game. The second loop follows with more
/// enemies.
pub(super) const STAGES: u8 = 33;
/// Stages from here on have no exit to another one.
const LAST_STAGES: u8 = 0x13;
const ELEVATOR_STAGE: u8 = 0x0a;
const ARMORED: u8 = 0x30;
/// The column that is drawn next while the picture is off.
pub(super) const NEXT_COLUMN: usize = WORK7B;

/// Where the game goes on after a picture that it had to wait for.
#[derive(Clone, Copy)]
pub(crate) enum Pause {
    /// The camera reached a new column while the queue was in use.
    Camera(Gameplay),
    /// The next column of a stage that follows on the one before.
    Columns,
    /// The second half of the background.
    Background(Redraw),
}
/// Who runs the gameplay, and goes on after it.
#[derive(Clone, Copy)]
pub(crate) enum Gameplay {
    Play,
    Demo,
    Cleared(Clearing),
}
/// What needs a new background.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Redraw {
    Intro,
    Demo,
    GameOver,
}

impl Hardware {
    /// The stage within its loop.
    pub(super) fn stage(&self) -> u8 {
        let level = self.ram[LEVEL];
        level.checked_sub(STAGES).unwrap_or(level)
    }
    /// The number that is shown: the stage and the part, which is 0 for a boss.
    fn stage_part(&self, stage: u8) -> u8 {
        self.lookup(tables::STAGE_NUMBERS, stage.wrapping_mul(2).wrapping_add(1))
    }
    fn clear_objects(&mut self, slots: std::ops::Range<usize>) {
        for slot in slots {
            self.unload_object(slot);
        }
    }

    /// The colors of the player, who shines with armor.
    pub(super) fn load_player_colors(&mut self) {
        for i in 0..8 {
            self.ram[PALETTE_BACKUP + 8 + usize::from(i)] = self.lookup(tables::PLAYER_COLORS, i);
        }
        let armored = self.ram[HEALTH] >= 128;
        self.ram[OBJ_TYPE] = if armored { ARMORED } else { 0 };
    }
    fn load_stage_palette(&mut self, place: usize, table: tables::Table) {
        let first = self.stage().wrapping_mul(4);
        for i in 0..4 {
            self.ram[PALETTE_BACKUP + place + usize::from(i)] =
                self.lookup(table, first.wrapping_add(i));
        }
        self.ram[BACKDROP_COLOR] = self.ram[PALETTE_BACKUP + place + 3];
    }
    /// The palette that text uses.
    pub(super) fn load_text_colors(&mut self) {
        self.load_stage_palette(28, tables::STAGE_PALETTE_4);
        self.apply_backdrop(PALETTE_BACKUP);
    }
    pub(super) fn load_stage_colors(&mut self) {
        self.load_stage_palette(24, tables::STAGE_PALETTE_3);
        self.load_stage_palette(20, tables::STAGE_PALETTE_2);
        self.load_stage_palette(16, tables::STAGE_PALETTE_1);
        self.apply_backdrop(PALETTE_BACKUP);
    }
    fn blacken_text(&mut self) {
        self.ram[PALETTE_BUFFER..PALETTE_BUFFER + 8].fill(15);
        self.apply_backdrop(PALETTE_BUFFER);
        self.apply_backdrop(PALETTE_BACKUP);
    }
    pub(super) fn start_stage_music(&mut self) {
        let stage = self.stage();
        self.ram[MUSIC_REQUEST] = self.lookup(tables::STAGE_MUSIC, stage);
    }

    pub(super) fn set_stage_end(&mut self) {
        let end = self.ptr(CAMERA_END).wrapping_add(0xe4);
        self.put_ptr(STAGE_END, end);
    }
    /// Look up the properties of the stage.
    pub(super) fn load_stage_values(&mut self) {
        let stage = self.stage();
        let r = &mut self.ram;
        r[BOSS_WORK..BOSS_WORK + 8].fill(0);
        r[STAGE_EVENT..STAGE_EVENT + 6].fill(0);
        r[SPRITE_PASS] = 0;
        r[BOSS_ACTIVE] = if r[LEVEL] >= STAGES { 128 } else { 0 };
        self.ram[VERTICAL_WRAP] = self.lookup(tables::STAGE_WRAP, stage);
        self.ram[SUBMODE] = self.lookup(tables::STAGE_STEPS, stage);
        let width = self.lookup(tables::STAGE_WIDTHS, stage);
        self.ram[STAGE_WIDTH] = width;
        self.ram[CAMERA_END + 1] = width.wrapping_sub(1);
        self.ram[BACKDROP] = super::video::BACKDROPS[usize::from(stage)];
        let pair = stage.wrapping_mul(2);
        self.ram[STAGE_INDEX] = self.lookup(tables::STAGE_NUMBERS, pair);
        self.ram[STAGE_EXIT] = self.stage_part(stage);
        // Only the time of a fight against a boss is measured.
        self.ram[STAGE_CLOCK_RUNNING] = 128;
        if self.ram[STAGE_EXIT] != 0 {
            self.ram[STAGE_PREPARED] = 0;
            self.ram[STAGE_CLOCK_RUNNING] = 0;
        }
        self.ram[OBJ_XLO] = self.lookup(tables::INTRO_NUMBER_PLACES, pair);
        self.ram[OBJ_XHI] = 0;
        self.ram[OBJ_YHI] = 0;
        if self.ram[STAGE_CONTINUES] < 128 {
            self.set_stage_time();
        }
        // The path of a stage that scrolls by itself.
        self.ram[PATH_ACTIVE + 1..PATH_ACTIVE + 6].fill(0);
        let level = self.ram[LEVEL];
        self.ram[PATH_ACTIVE] = self.lookup(tables::STAGE_MOVES_ALONG_PATH, level);
        let path = self.data.entry(tables::STAGE_PATHS, level.into());
        self.put_ptr(STAGE_PATH_PTR, path);
        self.ram[PATH_DIRECTION] = self.read(path);
        self.ram[PATH_TIME] = self.read(path.wrapping_add(1));
    }
    fn set_stage_time(&mut self) {
        let first = self.lookup(tables::STAGE_TIME_STARTS, self.ram[LEVEL]);
        for i in 0..3 {
            self.ram[TIMER_DIGITS + usize::from(i)] =
                self.lookup(tables::STAGE_TIMES, first.wrapping_add(i));
        }
    }

    /// Return to the normal direction of gravity.
    fn stand_upright(&mut self) {
        self.ram[GRAVITY] = 0;
        self.ram[OBJ_RENDER_FLAGS] &= 0x3f;
    }
    /// Put the player on the lowest floor that has room above it.
    fn stand_on_floor(&mut self) {
        const LOWEST: u8 = 0xd0;
        self.ram[OBJ_YLO] = LOWEST;
        self.ram[OBJ_YHI] = 0;
        self.ram[ANIMATING] = 0;
        let column = COLLISION_GRID + usize::from(self.ram[OBJ_XLO] >> 4);
        let mut cell = column + 14 * 20;
        let mut floor = false;
        loop {
            let solid = self.ram[cell] >= 128;
            if floor && !solid {
                break;
            }
            floor |= solid;
            cell = cell.wrapping_sub(20) % RAM_SIZE;
            self.ram[OBJ_YLO] = self.ram[OBJ_YLO].wrapping_sub(16);
        }
        self.ram[OBJ_POSE] = 7;
        self.ram[OBJ_FRAME] = 2;
    }

    fn enter_play(&mut self) {
        for place in [MODE, SUBMODE, HUD_HIDDEN, TIMER_PAUSED] {
            self.ram[place] = 0;
        }
        if self.ram[STAGE_EXIT] == 0 {
            self.ram[HUD_HIDDEN] = 128;
            self.start_stage_music();
        }
        if self.ram[STAGE_CONTINUES] >= 128 {
            self.ram[STAGE_CONTINUES] = 0;
        } else {
            self.start_stage_music();
        }
    }
    pub(super) fn leave_for_intro(&mut self) {
        self.ram[MODE] = mode::INTRO;
        self.ram[SUBMODE] = 0;
        self.ram[CAMERA_XLO] = 0;
    }
}

impl Machine {
    /// Forget the objects and the state of the previous stage.
    pub(super) fn reset_stage(&mut self) {
        self.hw.load_text_colors();
        self.hw.keep_colors(0..16);
        self.prepare_stage();
    }
    fn prepare_stage(&mut self) {
        let h = &mut self.hw;
        h.clear_objects(2..OBJECT_SLOTS);
        h.ram[OBJ_ACTIVE] = 128;
        h.ram[SLOT_ZERO_MASK] = 128;
        h.hide_sprites();
        self.load_stage();
        let h = &mut self.hw;
        h.ram[TIMER_DIVIDER] = 60;
        h.set_stage_end();
        h.ram[CAMERA_XLO] = 0;
        h.ram[STAGE_EVENT] = 0;
        h.scroll_camera();
    }
    pub(super) fn enter_next_stage(&mut self) {
        self.hw.leave_for_intro();
        self.hw.ram[OBJ_XLO] = 0;
        self.hw.ram[TIMER_PAUSED] = 0;
        self.reset_stage();
    }
    /// The player walks out to the left of the last stage before a boss.
    pub(super) fn walk_out(&mut self) {
        let r = &mut self.hw.ram;
        r[TIMER_PAUSED] = 128;
        r[OBJ_XLO + 1] = r[OBJ_XLO + 1].wrapping_sub(8);
        r[OBJ_XLO] = r[OBJ_XLO].wrapping_sub(8);
        if r[OBJ_XLO] < 5 {
            self.enter_next_stage();
        }
    }
    /// The colors fade while the stage is left.
    pub(super) fn leave_stage(&mut self) {
        self.fade_step(false);
        self.hw.ram[TIMER_PAUSED] = 128;
        let mut next = self.hw.ram[LEVEL].wrapping_add(1);
        next = next.checked_sub(STAGES).unwrap_or(next);
        if self.hw.stage_part(next) != 0 {
            // The player stays visible on the way to another part.
            self.hw.restore_colors(8..16);
        }
        self.hw.finish_stage();
    }
    /// The same after a stage that scrolls by itself.
    pub(super) fn leave_path(&mut self) {
        self.fade_step(false);
        self.hw.ram[TIMER_PAUSED] = 128;
        self.hw.finish_stage();
        let r = &mut self.hw.ram;
        if r[SUBMODE] == 5 {
            return;
        }
        for (place, value) in [
            (TURNING, 0),
            (FACING, 128),
            (SHIELD_DIRECTION, 128),
            (JUMP_TIME, 0),
            (ANIMATING, 0),
            (OBJ_YLO, 0x90),
            (OBJ_POSE, 7),
            (OBJ_FRAME, 2),
        ] {
            r[place] = value;
        }
        self.hw.stand_upright();
    }

    pub(super) fn start_intro(&mut self) {
        self.prepare_stage();
        let h = &mut self.hw;
        h.blacken_palettes();
        h.load_text_colors();
        h.ram[SKIP_ENEMIES] = 128;
        h.ram[FADE_CHANGED] = 128;
        if h.ram[STAGE_EXIT] != 0 {
            h.ram[SCENE_STEP] = 0;
            h.show_screen(STAGE_NAME);
        } else if h.stage() != ELEVATOR_STAGE {
            h.show_screen(RED_ALERT);
        }
    }
    /// Draw the stage: in the background if it follows on the one before, and
    /// otherwise at once while the picture is off.
    pub(super) fn draw_stage(&mut self, next: Redraw) {
        if self.hw.ram[STAGE_CONTINUES] < 128 {
            return self.redraw_stage(next);
        }
        self.hw.ram[NEXT_COLUMN] = 18;
        self.hw.ram[CAMERA_COLUMN] = 0;
        self.draw_column(18);
        self.draw_columns();
    }
    /// Draw the rest of the columns, each when the one before is shown.
    fn draw_columns(&mut self) {
        loop {
            if self.hw.ram[QUEUE_WRITE] != 0 {
                self.pending = Some(Pause::Columns);
                return;
            }
            let column = self.hw.ram[NEXT_COLUMN].wrapping_sub(1);
            self.hw.ram[NEXT_COLUMN] = column;
            if column >= 128 {
                break;
            }
            self.draw_column(column);
        }
        if self.hw.ram[STAGE_INDEX] == 8 {
            self.redraw_stage(Redraw::Intro);
        } else {
            self.show_stage();
        }
    }
    fn redraw_stage(&mut self, next: Redraw) {
        let h = &mut self.hw;
        h.blank_picture();
        h.ram[CAMERA_COLUMN] = 0;
        h.ram[OBJ_RENDER_FLAGS] &= 0xbf;
        h.ram[FACING] = 128;
        h.ram[TURNING] = 0;
        let backdrop = std::mem::replace(&mut h.ram[BACKDROP_COLOR], 15);
        h.blacken_text();
        h.ram[BACKDROP_COLOR] = backdrop;
        h.ram[NEXT_COLUMN] = 31;
        self.draw_background(next, false);
    }
    /// Draw all columns. This takes two pictures, as on the console.
    pub(super) fn draw_background(&mut self, next: Redraw, mut resumed: bool) {
        loop {
            let column = self.hw.ram[NEXT_COLUMN];
            if column == 15 && !resumed {
                self.pending = Some(Pause::Background(next));
                return;
            }
            resumed = false;
            self.draw_column(column);
            self.upload_queue();
            let r = &mut self.hw.ram;
            r[QUEUE_READ] = 1;
            r[QUEUE_WRITE] = 0;
            r[NEXT_COLUMN] = column.wrapping_sub(1);
            if r[NEXT_COLUMN] >= 128 {
                break;
            }
        }
        if next == Redraw::GameOver {
            return self.show_game_over();
        }
        self.hw.blacken_text();
        self.send_palette();
        self.show_stage();
        if next == Redraw::Demo {
            self.start_demo();
        }
    }
    /// Place the player in the stage that was drawn.
    fn show_stage(&mut self) {
        let h = &mut self.hw;
        let stage = h.stage();
        for place in [
            SKIP_VIDEO,
            VELOCITY_X,
            VELOCITY_Y,
            SKIP_SPRITE_BUILD,
            PATH_X,
            PATH_X + 1,
            OBJ_DELAY,
        ] {
            h.ram[place] = 0;
        }
        h.ram[CHR_BANKS] = h.lookup(tables::STAGE_TILES, stage);
        h.ram[CHR_BANKS + 2] = 0x81;
        h.ram[CHR_DIRTY] = 0x81;
        h.ram[SLOT_ZERO_MASK] = 0x81;
        let boss = h.ram[STAGE_EXIT] == 0;
        let continues = h.ram[STAGE_CONTINUES] >= 128;
        if boss || !continues {
            let place = stage.wrapping_mul(2).wrapping_add(1);
            h.ram[OBJ_YLO] = h.lookup(tables::INTRO_NUMBER_PLACES, place);
            h.ram[CAMERA_DY] = 0;
            h.put_ptr(PUSH_Y, 0);
            h.ram[CAMERA_YLO] = 0;
            h.ram[OBJ_POSE] = 7;
            h.ram[OBJ_FRAME] = 2;
            if h.ram[OBJ_YLO] == 0 {
                h.stand_on_floor();
            }
            h.ram[HUD_HIDDEN] = 128;
        }
        h.ram[SCENE_STEP] = 0;
        h.put_ptr(CAMERA_XLO, 0);
        h.ram[JUMP_TIME] = 0;
        h.scroll_camera();
        h.scroll_effect();
        h.ram[PPU_MASK_SHADOW] &= 0xf9;
        if boss {
            h.ram[PPU_MASK_SHADOW] |= 6;
        }
        if boss || !continues {
            h.stand_upright();
        }
        if boss {
            self.prepare_boss();
        }
        let h = &mut self.hw;
        h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
        h.ram[OBJ_RENDER_FLAGS] = h.ram[OBJ_RENDER_FLAGS] & 0x7f | h.ram[GRAVITY];
        let shield = h.ram[SHIELD];
        if shield >= 128 {
            h.ram[SHIELD_DIRECTION] = shield;
            h.ram[OBJ_ACTIVE + 1] = shield;
            h.ram[OBJ_TYPE + 1] = 0x82;
            h.horizontal_shield(false);
        }
    }
    /// Scroll the new part in, while its colors appear.
    pub(super) fn scroll_stage_in(&mut self) {
        self.hw.show_first_page();
        if self.hw.ram[SCENE_STEP] == 0 {
            self.fade_step(true);
            let r = &mut self.hw.ram;
            if r[FADE_CHANGED] == 0 {
                r[SCENE_DELAY] = 1;
                r[SCENE_STEP] = 1;
                r[FADE_CHANGED] = 1;
            }
        } else {
            self.hw.ram[SCENE_DELAY] = self.hw.ram[SCENE_DELAY].wrapping_sub(1);
            if self.hw.ram[SCENE_DELAY] == 0 {
                self.hw.load_player_colors();
                self.hw.load_stage_colors();
                self.fade_step(true);
                self.hw.ram[SCENE_DELAY] = 1;
            }
        }
        let h = &mut self.hw;
        h.ram[SCROLL_X] = h.ram[SCROLL_X].wrapping_sub(4);
        h.scroll_effect();
        h.ram[CAMERA_XLO] = h.ram[CAMERA_XLO].wrapping_sub(4);
        if h.ram[CAMERA_XLO] == 0 {
            h.enter_play();
        } else {
            h.ram[STAGE_CONTINUES] = 0;
        }
    }
    /// Let the colors of the stage appear, those of the text first.
    pub(super) fn fade_stage_in(&mut self) {
        let text = self.hw.ram[SCENE_STEP] == 0;
        if !text {
            let time = self.hw.ram[SCENE_DELAY].wrapping_sub(1);
            self.hw.ram[SCENE_DELAY] = 1;
            if time != 0 {
                return;
            }
            self.hw.load_player_colors();
            self.hw.load_stage_colors();
        }
        self.fade_step(true);
        let r = &mut self.hw.ram;
        if r[FADE_CHANGED] != 0 {
            return;
        }
        if text {
            r[SCENE_DELAY] = 1;
            r[SCENE_STEP] = 1;
            r[FADE_CHANGED] = 1;
        } else {
            r[SCENE_DELAY] = 0;
            self.hw.enter_play();
        }
    }

    pub(super) fn resume(&mut self, pause: Pause) {
        match pause {
            Pause::Camera(gameplay) => self.follow_camera(gameplay),
            Pause::Columns => self.draw_columns(),
            Pause::Background(next) => self.draw_background(next, true),
        }
    }
}

impl Hardware {
    /// Go to the next stage once the colors are gone.
    fn finish_stage(&mut self) {
        if self.ram[FADE_CHANGED] >= 6 {
            return;
        }
        self.keep_colors(0..32);
        let r = &mut self.ram;
        r[LEVEL] = r[LEVEL].wrapping_add(1);
        r[SUBMODE] = r[SUBMODE].wrapping_add(1);
        r[STAGE_CONTINUES] = 128;
        for place in [
            OBJ_XHI,
            OBJ_XHI + 1,
            CAMERA_XHI,
            CAMERA_XLO,
            SCROLL_X,
            TIMER_PAUSED,
        ] {
            r[place] = 0;
        }
        self.show_first_page();
        self.clear_objects(2..OBJECT_SLOTS);
        let stage = self.stage();
        if self.stage_part(stage) != 0 {
            return;
        }
        // A boss waits. Show the warning.
        for place in [TIMER_PAUSED, HUD_HIDDEN, FACING, TURNING, SHIELD_DIRECTION] {
            self.ram[place] = 128;
        }
        self.ram[MUSIC_REQUEST] = 1;
        if stage < LAST_STAGES && stage != ELEVATOR_STAGE {
            self.show_screen(RED_ALERT);
        }
    }
}
