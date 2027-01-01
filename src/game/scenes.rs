//! The title sequence and the ending. A script moves the camera, draws, and
//! starts one of the scenes below, which then runs every frame for a time.
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables::{self, Table},
};

/// Frames until the script goes on, in two bytes.
const WAIT: usize = SCORE_DIGITS;
/// The camera's speed: three bytes for x and three for y, lowest first.
const SPEED: usize = SCORE_DIGITS + 2;
/// The scene that runs until the script goes on.
const SCENE: usize = PLAYER_DRIFT;
/// Frames or steps within a scene.
const STEP: usize = OAM_BOUNDARY;
const CREDITS: u8 = 0x1c;
/// The stars fly out from here. They are the last 56 sprites.
const STARS: std::ops::Range<usize> = 8..64;
const ENDING_MUSIC: u8 = 0x38;
const SECOND_ENDING_MUSIC: u8 = 0x3a;
const HIDDEN: u8 = 240;
const BLANK_TILE: u8 = 0x7f;

/// The colors of the light and the flames.
const FLASH_COLORS: std::ops::Range<usize> = PALETTE_BUFFER + 28..PALETTE_BUFFER + 31;

impl Hardware {
    /// Start the scenes, which have modes of their own.
    pub(super) fn start_scenes(&mut self) {
        let r = &mut self.ram;
        r[RETURN_MODE] = r[MODE];
        r[RETURN_SUBMODE] = r[SUBMODE];
        r[MODE] = 0;
        r[SUBMODE] = 0;
        r[SCORE_DIGITS..SCORE_DIGITS + 14].fill(0);
        r[HUD_HIDDEN] = 128;
        r[SKIP_SPRITE_BUILD] = 128;
        r[MODE_GROUP] = 1;
        let number = r[SCREEN_NUMBER];
        let script = self.data.entry(tables::SCENE_SCRIPTS, number.into());
        self.put_ptr(SCRIPT_PTR, script);
    }
    fn end_scene(&mut self) {
        self.ram[STEP] = 0;
        self.resume_script();
    }
    fn resume_script(&mut self) {
        self.ram[SUBMODE] = 0;
        self.put_ptr(WAIT, 0);
    }
    /// Whether the time of the last command is over.
    fn script_due(&mut self) -> bool {
        let time = self.ptr(WAIT);
        self.put_ptr(WAIT, time.saturating_sub(1));
        time == 0
    }

    fn move_scene(&mut self) {
        let r = &mut self.ram;
        let number = |at: usize, r: &[u8]| u32::from_le_bytes([r[at], r[at + 1], r[at + 2], 0]);
        let x = number(CAMERA_X_FRACTION, r).wrapping_add(number(SPEED, r));
        r[CAMERA_X_FRACTION..=CAMERA_XHI].copy_from_slice(&x.to_le_bytes()[..3]);
        // The picture has 240 rows, so a page ends sixteen rows early.
        let speed = u16::from_le_bytes([r[SPEED + 3], r[SPEED + 4]]);
        let place = u16::from_le_bytes([r[CAMERA_Y_FRACTION], r[CAMERA_YLO]]);
        let (place, over) = place.overflowing_add(speed);
        let [fraction, mut y] = place.to_le_bytes();
        let mut pages = r[SPEED + 5];
        if over {
            y = y.wrapping_add(16);
            pages = pages.wrapping_add(1);
        }
        if y >= 240 {
            y -= 240;
            pages = pages.wrapping_add(1);
        }
        r[CAMERA_Y_FRACTION] = fraction;
        r[CAMERA_YLO] = y;
        r[CAMERA_YHI] = r[CAMERA_YHI].wrapping_add(pages);
        r[SCROLL_X] = r[CAMERA_XLO];
        r[SCROLL_Y] = y;
        self.show_first_page();
        let page = (self.ram[CAMERA_YHI] & 1) << 1 | self.ram[CAMERA_XHI] & 1;
        self.ram[PPU_CTRL_SHADOW] |= page;
    }

    /// Read a page of the tile memory into the list of sprites.
    fn read_page(&mut self, page: u8) {
        self.video.write(6, page);
        self.video.write(6, 0);
        self.video.read(7);
        for i in 0..256 {
            self.ram[OAM_Y + i] = self.video.read(7);
        }
    }
    /// Copy one screen of the background to another.
    fn copy_screen(&mut self, to: u8) {
        for i in 0..4 {
            self.read_page(self.lookup(tables::SCENE_PAGES, 0).wrapping_add(i));
            let page = self.lookup(tables::SCENE_PAGES, to.wrapping_add(4));
            self.video.write(6, page.wrapping_add(i));
            self.video.write(6, 0);
            for place in OAM_Y..COLLISION_GRID {
                self.video.write(7, self.ram[place]);
            }
            self.hide_sprites();
        }
    }
    /// Draw a picture from tiles that follow each other.
    fn draw_picture(&mut self, number: u8) {
        let first = self.lookup(tables::SCENE_PICTURE_STARTS, number);
        let [lo, hi, width, height, mut tile] =
            [0, 1, 2, 3, 4].map(|i| self.lookup(tables::SCENE_PICTURES, first.wrapping_add(i)));
        let mut place = u16::from_le_bytes([lo, hi]);
        for _ in 0..height {
            for byte in place.to_be_bytes() {
                self.video.write(6, byte);
            }
            for _ in 0..width {
                self.video.write(7, tile);
                tile = tile.wrapping_add(1);
            }
            place = place.wrapping_add(32);
        }
    }

    /// Move every star away from the middle. New ones start there.
    fn move_stars(&mut self) {
        for star in STARS {
            let place = OAM_Y + 4 * star;
            let speed = |table| self.lookup(table, star as u8);
            let (dy, dx) = (speed(tables::STAR_SPEED_Y), speed(tables::STAR_SPEED_X));
            loop {
                let y = self.ram[place].wrapping_add(dy);
                if (8..0xe8).contains(&y) {
                    self.ram[place] = y;
                    let x = self.ram[place + 3].wrapping_add(dx);
                    if (8..0xf8).contains(&x) {
                        self.ram[place + 3] = x;
                        break;
                    }
                }
                self.ram[place] = 0x78;
                self.ram[place + 3] = 0x7c;
            }
        }
    }
    /// Flash the flame of the ship.
    fn flash(&mut self) {
        self.ram[SPRITE_PASS] = self.ram[SPRITE_PASS].wrapping_add(1);
        let dark = self.ram[SPRITE_PASS] & 1 != 0;
        for (i, color) in FLASH_COLORS.enumerate() {
            self.ram[color] = if dark {
                15
            } else {
                self.lookup(tables::FLASH_COLORS, i as u8)
            };
        }
        if self.ram[PALETTE_PENDING] < 128 {
            self.queue_palette();
        }
    }
    /// Put some sprites of a table at the start of the list.
    fn show_sprites(&mut self, table: Table, sprites: u8) {
        for i in 0..4 * sprites {
            self.ram[OAM_Y + usize::from(i)] = self.lookup(table, i);
        }
    }
    fn set_sprite_tiles(&mut self, table: Table, first: u8) {
        for i in 0..6 {
            self.ram[OAM_TILE + 4 * usize::from(i)] = self.lookup(table, first.wrapping_add(i));
        }
    }
    fn hide_first_sprites(&mut self, sprites: usize) {
        self.ram[OAM_Y..OAM_Y + 4 * sprites].fill(HIDDEN);
    }
    fn count_step(&mut self) -> u8 {
        self.ram[STEP] = self.ram[STEP].wrapping_add(1);
        self.ram[STEP]
    }

    /// Two sprites fly off to one side and turn.
    fn fly_off(&mut self, right: bool) {
        let mut step = self.count_step();
        if step == 6 {
            step = 0;
            self.ram[STEP] = 0;
        }
        let tiles = tables::FLYING_OFF_TILES;
        // The one in front reaches the edge first.
        let (front, other) = if right { (4, 0) } else { (0, 4) };
        for (sprite, tile) in [(0, 0), (4, 1)] {
            self.ram[OAM_TILE + sprite] = self.lookup(tiles, step.wrapping_mul(2) | tile);
            self.ram[OAM_Y + sprite] = self.ram[OAM_Y + sprite].wrapping_add(1);
        }
        let dx: i8 = if right { 2 } else { -2 };
        self.ram[OAM_X + other] = self.ram[OAM_X + other].wrapping_add_signed(dx);
        match self.ram[OAM_X + front].checked_add_signed(dx) {
            Some(x) => self.ram[OAM_X + front] = x,
            None => {
                self.hide_first_sprites(2);
                self.end_scene();
            }
        }
    }
    /// A short animation that leaves two sprites behind.
    fn transform(&mut self, rest: Table) {
        let step = self.count_step();
        if step == 18 {
            self.hide_first_sprites(8);
            self.show_sprites(rest, 2);
            self.end_scene();
        } else if step & 1 == 0 {
            let picture = self.lookup(tables::TRANSFORM_PICTURES, step / 2);
            let first = self.lookup(tables::PICTURE_TILE_STARTS, picture);
            self.set_sprite_tiles(tables::TRANSFORM_TILES, first);
        }
    }
    /// Show a table of sprites and nothing else.
    fn replace_sprites(&mut self, table: Table, sprites: u8) {
        self.hide_sprites();
        self.show_sprites(table, sprites);
        self.end_scene();
    }
    /// Draw one end of the beam of light with two parts of a tile row.
    fn queue_beam(&mut self, left: [u8; 2], right: [u8; 2], ends: [&[u8]; 2]) {
        for (place, tiles) in [(left, ends[0]), (right, ends[1])] {
            self.queue(&[3, place[0], place[1]]);
            self.queue(tiles);
            self.queue(&[0xff]);
        }
        self.close_queue();
    }
    /// A beam of light grows from the middle of the screen to both sides.
    fn grow_beam(&mut self) {
        let step = self.ram[STEP];
        let (tiles, pixels) = ((step & 0x78) >> 3, step & 7);
        self.queue_beam(
            [0x21, 0xdf + tiles],
            [0x21, 0xff - tiles],
            [&[BLANK_TILE, 0xc0 + pixels], &[0xcf - pixels, BLANK_TILE]],
        );
    }
    /// Erase a part of the rows that the staff's names fill, one per frame.
    fn queue_blank_row(&mut self, place: u16, width: usize) {
        let [hi, lo] = place.to_be_bytes();
        self.queue(&[3, hi, lo]);
        self.queue(&[BLANK_TILE; 32][..width]);
        self.queue(&[0xff]);
    }
    /// Clear the names of the staff, two rows at a time.
    fn clear_names(&mut self) {
        self.move_stars();
        for place in [0x21ce, 0x21ee, 0x220e] {
            self.queue_blank_row(place, 4);
        }
        let row = self.ram[STEP].wrapping_mul(2);
        let places = tables::NAME_PLACES;
        let place = [0, 1].map(|i| self.lookup(places, row.wrapping_add(i)));
        let place = u16::from_le_bytes(place);
        // The original swaps the bytes of the upper row, which so remains.
        self.queue_blank_row(place.swap_bytes(), 32);
        self.queue_blank_row(place.wrapping_add(32), 32);
        self.close_queue();
        if self.count_step() == 15 {
            self.ram[MUSIC_REQUEST] = if self.ram[BOSS_ACTIVE] < 128 {
                ENDING_MUSIC
            } else {
                SECOND_ENDING_MUSIC
            };
            self.end_scene();
        }
    }
    /// Show the password that leads to the second loop of the game.
    fn show_ending_password(&mut self) {
        const SPACE: u8 = 0x24;
        self.move_stars();
        let digits: [u8; 10] = self.ram[COLLISION_GRID..COLLISION_GRID + 10]
            .try_into()
            .unwrap();
        self.queue(&[3, 0x26, 0xaa]);
        self.queue(&digits[..3]);
        self.queue(&[SPACE]);
        self.queue(&digits[3..7]);
        self.queue(&[SPACE]);
        self.queue(&digits[7..]);
        self.queue(&[0xff, 4, 0x27, 0xe0, 8]);
        self.queue(&[0xff; 8]);
        self.close_queue();
        self.end_scene();
    }
}

impl Machine {
    /// Run the script when its time has come.
    pub(super) fn scene_script(&mut self) {
        self.hw.move_scene();
        self.continue_script();
    }
    fn continue_script(&mut self) {
        if self.hw.script_due() {
            self.run_script();
        }
    }
    /// Run a scene. When it has a time limit, the script goes on after it.
    pub(super) fn scene_frame(&mut self, limited: bool) {
        if limited && self.hw.script_due() {
            self.hw.resume_script();
        }
        self.hw.move_scene();
        self.run_scene(self.hw.ram[SCENE]);
    }

    /// Run the commands of the script up to the next one that takes time.
    fn run_script(&mut self) {
        loop {
            let h = &mut self.hw;
            match h.script_byte() & 15 {
                0 => {
                    let variable = h.script_byte();
                    if variable < 128 {
                        let value = h.script_byte();
                        h.ram[indexed(SOUND_EFFECT, variable)] = value;
                    } else {
                        let mask = h.ram[PPU_MASK_SHADOW] & 7;
                        h.ram[PPU_MASK_SHADOW] = mask | variable & 0x1f;
                        self.send_palette();
                    }
                    return;
                }
                1 => return h.set_wait(),
                2 => h.set_script_tiles(),
                3 => return h.start_script_fade(),
                4 => {
                    let picture = h.script_byte();
                    h.ram[SCREEN_NUMBER] = picture;
                    h.draw_picture(picture);
                }
                5 => {
                    h.blank_picture();
                    let page = h.script_byte().wrapping_add(16);
                    h.read_page(page);
                }
                6 => match h.script_byte() {
                    palette @ 128.. => h.load_script_colors(PALETTE_BACKUP, palette),
                    palette => h.load_script_colors(PALETTE_BUFFER, palette),
                },
                7 => {
                    for place in [CAMERA_XHI, CAMERA_XLO, CAMERA_YHI, CAMERA_YLO] {
                        h.ram[place] = h.script_byte();
                    }
                }
                8 => {
                    for i in 0..6 {
                        h.ram[SPEED + i] = h.script_byte();
                    }
                }
                9 => {
                    let place = [h.script_byte(), h.script_byte()];
                    h.queue(&[3, place[0], place[1]]);
                    h.queue_script_text();
                }
                10 => {
                    h.ram[SCENE] = h.script_byte();
                    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
                    return;
                }
                11 => {
                    h.ram[SCENE] = 0;
                    h.ram[SUBMODE] = 2;
                    return h.set_wait();
                }
                12 => h.blank_picture(),
                13 => {
                    h.blank_picture();
                    let to = h.script_byte();
                    h.copy_screen(to);
                }
                14 => {
                    h.fill_from_script();
                    for _ in 0..64 {
                        h.video.write(7, 0);
                    }
                }
                _ => {
                    h.ram[MODE] = h.ram[RETURN_MODE];
                    h.ram[SUBMODE] = h.ram[RETURN_SUBMODE];
                    h.ram[MODE_GROUP] = 0;
                    return;
                }
            }
        }
    }

    pub(super) fn run_scene(&mut self, number: u8) {
        let h = &mut self.hw;
        match number {
            0 if h.ram[PAD1] & (START | SELECT) != 0 => h.skip_title(),
            0 | 0x11 => {}
            1 | 2 => {
                h.video.horizontal = number == 2;
                h.resume_script();
            }
            3 | 4 => self.fade_scene(number == 3),
            5 => {
                // Thirty-two sprites drift down to the left.
                for sprite in 0..32 {
                    let (y, x) = (OAM_Y + 4 * sprite, OAM_X + 4 * sprite);
                    h.ram[y] = h.ram[y].wrapping_add(1);
                    h.ram[x] = h.ram[x].wrapping_sub(1);
                }
                h.resume_script();
            }
            6 => self.open_with_beam(),
            7 => {
                let picture = (h.count_step() & 0x1c) >> 2;
                let first = h.lookup(tables::PICTURE_TILE_STARTS, picture);
                if first == 24 {
                    return h.end_scene();
                }
                h.set_sprite_tiles(tables::LAUNCH_TILES, first);
                for sprite in 0..6 {
                    h.ram[OAM_ATTR + 4 * sprite] = 0;
                }
            }
            8 => h.replace_sprites(tables::SCENE_08_SPRITES, 6),
            9 => {
                h.hide_sprites();
                for i in 0..224 {
                    h.ram[OAM_Y + 32 + usize::from(i)] = h.lookup(tables::SCENE_09_SPRITES, i);
                }
                h.resume_script();
            }
            10 => match h.count_step() {
                17 => h.end_scene(),
                step if step & 1 != 0 => {
                    for sprite in 0..6 {
                        h.ram[OAM_ATTR + 4 * sprite] ^= 2;
                    }
                }
                _ => {}
            },
            11 => self.close_with_beam(),
            12 => {
                h.move_stars();
                for i in 0..13 {
                    h.ram[VRAM_QUEUE + usize::from(i)] = h.lookup(tables::SCENE_12_UPLOAD, i);
                }
                h.ram[QUEUE_WRITE] = 12;
                h.ram[QUEUE_READ] = 0;
                h.flash();
                h.end_scene();
            }
            13 => {
                let step = h.count_step();
                h.flash();
                h.move_stars();
                let bank = h.lookup(tables::SCENE_13_TILES, (step & 0x38) >> 3);
                h.use_tiles(0, bank);
                if step == 63 {
                    h.ram[FADE_THROUGH_WHITE] = 0;
                    h.end_scene();
                }
            }
            14 => {
                let step = h.count_step();
                h.flash();
                if step == 30 {
                    h.end_scene();
                }
            }
            15 => {
                // The second loop skips the story.
                if h.ram[BOSS_ACTIVE] >= 128 {
                    let script = h.data.entry(tables::ENDING_SCRIPT, 0);
                    h.put_ptr(SCRIPT_PTR, script);
                }
                h.ram[SCENE] = CREDITS;
                h.move_stars();
                self.roll_credits();
            }
            16 => {
                h.ram[FADE_THROUGH_WHITE] = 0;
                h.move_stars();
                self.fade_scene(false);
            }
            18 => h.transform(tables::TRANSFORM_REST),
            26 => h.transform(tables::TRANSFORM_BACK_REST),
            19 => h.fly_off(true),
            25 => h.fly_off(false),
            20 => self.roll_credits(),
            21 => h.replace_sprites(tables::SCENE_21_SPRITES, 6),
            27 => h.replace_sprites(tables::SCENE_27_SPRITES, 6),
            22 => self.wait_for_start(),
            23 => h.show_ending_password(),
            24 => {
                // Every sprite goes behind the background.
                h.video.horizontal = true;
                for sprite in 0..64 {
                    h.ram[OAM_ATTR + 4 * sprite] |= 0x20;
                }
                h.end_scene();
            }
            CREDITS => {
                h.move_stars();
                self.roll_credits();
            }
            29 => h.clear_names(),
            _ => self.restart = true,
        }
    }
    fn fade_scene(&mut self, entering: bool) {
        self.fade_step(entering);
        if self.hw.ram[FADE_CHANGED] == 0 {
            self.hw.resume_script();
        }
    }
    /// The script continues while the stars fly, until its pause ends.
    fn roll_credits(&mut self) {
        let place = self.hw.ptr(SCRIPT_PTR);
        if self.hw.read(place) != 0xff {
            self.continue_script();
        } else if self.hw.script_due() {
            self.hw.script_byte();
            self.hw.end_scene();
        }
    }
    /// Light fills the sky from a growing beam.
    fn open_with_beam(&mut self) {
        self.hw.move_stars();
        let step = self.hw.count_step();
        if step >= 0xa0 {
            self.hw.ram[FADE_THROUGH_WHITE] = 128;
            self.fade_step(true);
        }
        let h = &mut self.hw;
        if h.ram[PALETTE_BUFFER + 31] == 15 {
            for i in 0..4 {
                let color = h.lookup(tables::FLASH_COLORS, i);
                for palette in [12, 28] {
                    h.ram[PALETTE_BUFFER + palette + usize::from(i)] = color;
                    h.ram[PALETTE_BACKUP + palette + usize::from(i)] = color;
                }
            }
        }
        h.flash();
        if step < 128 {
            return;
        }
        h.grow_beam();
        if step >= 0xef {
            h.end_scene();
        }
    }
    fn close_with_beam(&mut self) {
        let step = self.hw.count_step();
        if step >= 8 {
            self.hw.ram[FADE_THROUGH_WHITE] = 128;
            self.fade_step(false);
            self.hw.restore_colors(28..31);
        }
        let h = &mut self.hw;
        h.flash();
        if step < 15 {
            h.queue_beam([0x21, 0xee - step], [0x21, 0xf1 + step], [&[0xc0], &[0xcf]]);
        } else if h.ram[FADE_CHANGED] < 8 {
            h.end_scene();
        }
    }
    /// The colors of the last words change until Start is pressed.
    fn wait_for_start(&mut self) {
        let h = &mut self.hw;
        h.move_stars();
        if h.ram[PAD1] & START != 0 {
            h.ram[MUSIC_REQUEST] = 1;
            return h.end_scene();
        }
        let step = (h.count_step() & 0x38) >> 3;
        for (color, value) in [
            (30, h.lookup(tables::TITLE_GLOW_COLORS, step)),
            (26, h.lookup(tables::TITLE_GLOW_COLORS_2, step)),
            (22, 0x3c),
            (18, 0x3c),
            (20, 0x15),
            (16, 0x15),
        ] {
            h.ram[PALETTE_BUFFER + color] = value;
        }
        self.send_palette();
    }
}

impl Hardware {
    fn set_wait(&mut self) {
        self.ram[WAIT] = self.script_byte();
        self.ram[WAIT + 1] = self.script_byte();
    }
    /// Leave the scenes before the title, and show its menu.
    pub(super) fn skip_title(&mut self) {
        let script = self.data.entry(tables::SCENE_SKIP, 0);
        self.put_ptr(SCRIPT_PTR, script);
        self.ram[MUSIC_REQUEST] = 1;
        self.resume_script();
    }
}
