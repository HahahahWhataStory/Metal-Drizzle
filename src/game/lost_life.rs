//! A hit on the player: the armor breaks, or the robot explodes and the stage
//! starts again. Without lives the game is over, and can be continued.
use super::screens::GAME_OVER;
use super::stage_start::{NEXT_COLUMN, Redraw};
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

/// Frames that the player and the attacker flash after the hit.
const FLASH_TIME: u8 = 32;
pub(super) const ARMOR_BLINK: u8 = 180;
/// The digit zero at the start of a number is not shown.
pub(super) const BLANK: u8 = 0xf2;
/// Kinds of flames, which are placed on the screen and not in the stage.
const FLAMES: std::ops::Range<u8> = 0x35..0x37;
const EXPLOSION: u8 = 2;
/// The choice on the last screen.
const CHOICE: usize = SCENE_DELAY;
/// The pose of the emblem that rolls to the choice.
const TILT: usize = SCENE_STEP;

impl Hardware {
    fn flash_player(&mut self, time: u8) {
        let lit = time & 2 == 0 && time >= 16;
        let flags = &mut self.ram[OBJ_RENDER_FLAGS];
        *flags = *flags & 0xf0 | u8::from(lit);
        let attacker = usize::from(self.ram[ATTACKER]);
        if attacker != 0 && self.ram[COLLISION_FLAGS + attacker] & 1 == 0 {
            let flags = &mut self.ram[OBJ_RENDER_FLAGS + attacker];
            *flags = *flags & 0xf0 | 1;
        }
    }
    fn stop_flash(&mut self) {
        self.flash_player(2);
    }
    /// Whatever hit the armor explodes, unless nothing can destroy it.
    fn defeat_attacker(&mut self) {
        let r = &mut self.ram;
        let cause = match r[ATTACKER] {
            0 => r[DEFEAT_CAUSE],
            attacker => attacker,
        };
        let cause = usize::from(cause);
        if cause == 0 || r[COLLISION_FLAGS + cause] & 1 != 0 {
            return;
        }
        r[OBJ_POSE + cause] = 128;
        r[OBJ_STATE + cause] = 1;
        for field in [
            OBJ_PHASE,
            OBJ_DELAY,
            VELOCITY_X,
            VELOCITY_Y,
            COLLISION_FLAGS,
        ] {
            r[field + cause] = 0;
        }
    }
    /// Replace everything in the stage with the explosion of the player.
    pub(super) fn explode_player(&mut self) {
        self.count_death();
        let attacker = usize::from(self.ram[ATTACKER]);
        if attacker != 0 && FLAMES.contains(&self.ram[OBJ_TYPE + attacker]) {
            let (y, above) = self.ram[OBJ_YLO].overflowing_sub(self.ram[CAMERA_YLO]);
            self.ram[OBJ_YLO] = y;
            if above && y >= 240 {
                self.ram[OBJ_YHI] = 255;
            } else {
                let y = if above { y.wrapping_add(240) } else { y };
                self.ram[OBJ_YLO] = y % 240;
            }
            self.ram[VERTICAL_WRAP] = 0;
        }
        for slot in 1..OBJECT_SLOTS {
            self.remove_object(slot);
        }
        self.shift_x(0, -16);
        if self.ram[VERTICAL_WRAP] == 0 {
            self.shift_y(0, -16);
        } else {
            let (y, over) = self.ram[OBJ_YLO].overflowing_sub(16);
            self.ram[OBJ_YLO] = if over { y.wrapping_sub(16) } else { y } % 240;
            self.ram[OBJ_YHI] = 0;
        }
        for (place, value) in [
            (OBJ_DELAY, 0),
            (BLINK_TIME, 0),
            (SLOT_ZERO_MASK, 128),
            (OBJ_TYPE, EXPLOSION),
            (OBJ_POSE, 0),
            (OBJ_FRAME, 0),
            (GAME_TICK, 3),
            (OBJ_RENDER_FLAGS, 1),
            (HUD_HIDDEN, 128),
        ] {
            self.ram[place] = value;
        }
        self.use_tiles(3, 0xa3);
        self.use_explosion_tiles(0);
        self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
    }
    fn use_explosion_tiles(&mut self, part: u8) {
        let tiles = self.lookup(tables::EXPLOSION_PARTS, part.wrapping_add(5));
        self.use_tiles(4, tiles);
        let tiles = self.lookup(tables::EXPLOSION_TILES, part);
        self.use_tiles(5, tiles);
    }
    /// The explosion has five parts with a number of pictures each.
    pub(super) fn animate_explosion(&mut self) {
        let r = &mut self.ram;
        r[GAME_TICK] = r[GAME_TICK].wrapping_sub(1);
        if r[GAME_TICK] != 0 {
            return;
        }
        r[GAME_TICK] = 3;
        r[OBJ_FRAME] = r[OBJ_FRAME].wrapping_add(1);
        let (part, frame) = (r[OBJ_POSE], r[OBJ_FRAME]);
        if frame != self.lookup(tables::EXPLOSION_PARTS, part) {
            return;
        }
        let part = part.wrapping_add(1);
        self.ram[OBJ_FRAME] = 0;
        self.ram[OBJ_POSE] = part;
        if part == 5 {
            self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
            self.ram[OBJ_POSE] = 4;
            self.ram[GAME_TICK] = 60;
        } else {
            self.use_explosion_tiles(part);
        }
    }
    /// Start the stage again, or end the game.
    pub(super) fn finish_explosion(&mut self) {
        let r = &mut self.ram;
        r[GAME_TICK] = r[GAME_TICK].wrapping_sub(1);
        if r[GAME_TICK] != 0 {
            return;
        }
        r[SKIP_SPRITE_BUILD] = 128;
        r[TIMER_DIGITS..=TIMER_DIVIDER].fill(0);
        r[SUBMODE] = r[SUBMODE].wrapping_add(1);
        if let Some(lives) = r[LIVES].checked_sub(1) {
            r[LIVES] = lives;
            r[FACING] = 128;
            r[MODE] = mode::INTRO;
            for place in [TURNING, OBJ_TYPE, SUBMODE, GRAVITY] {
                r[place] = 0;
            }
        }
        r[CAMERA_YLO] = 0;
        self.leave_through_fade();
    }

    /// Do not show zeros at the start of a number. The last digit stays.
    pub(super) fn blank_zeros(&mut self, number: usize, digits: usize) {
        let digits = self.ram[number + 1..number + digits].iter_mut().rev();
        digits
            .take_while(|digit| **digit == 0)
            .for_each(|digit| *digit = BLANK);
    }
    pub(super) fn start_game_over(&mut self) {
        self.ram[SUBMODE] = self.ram[SUBMODE].wrapping_add(1);
        self.hide_sprites();
        self.ram[SCENE_STEP] = 0;
        self.ram[CAMERA_X_FRACTION] = 0;
        // The seventh digit of the score is usually blank.
        let mut millions = self.ram[SCORE_DIGITS + 6];
        if millions == 0 {
            self.blank_zeros(SCORE_DIGITS, 6);
            millions = BLANK;
        }
        self.ram[BONUS_SUM] = millions;
        if self.ram[STAGE_EXIT] == 0 {
            // Continue before the boss.
            self.ram[LEVEL] = self.ram[LEVEL].wrapping_sub(1);
        }
        self.show_screen(GAME_OVER);
    }

    /// Make some of the kept palettes darker than in the stage.
    fn darken(&mut self, colors: std::ops::Range<usize>) {
        for color in &mut self.ram[PALETTE_BACKUP + colors.start..PALETTE_BACKUP + colors.end] {
            *color = color.checked_sub(16).unwrap_or(15);
        }
        self.ram[FADE_CHANGED] = 128;
    }
    /// The stage passes slowly behind the last menu.
    fn drift(&mut self) {
        if self.ram[PATH_ACTIVE] >= 128 {
            self.advance_path();
        } else {
            let (fraction, carry) = self.ram[CAMERA_X_FRACTION].overflowing_add(128);
            self.ram[CAMERA_X_FRACTION] = fraction;
            let x = u16::from(self.ram[SCROLL_X]) + 1 + u16::from(carry);
            self.ram[SCROLL_X] = x as u8;
            self.ram[CAMERA_XLO] = x as u8;
            if x > 255 {
                self.ram[PPU_CTRL_SHADOW] ^= 1;
            }
        }
        self.scroll_effect();
    }
    fn draw_emblem(&mut self) {
        let first = self.lookup(tables::HIGH_NIBBLES, self.ram[TILT]);
        for i in 0..16 {
            let tile = self.lookup(tables::EMBLEM_TILES, first.wrapping_add(i));
            self.ram[OAM_TILE + 4 * usize::from(i)] = tile;
        }
    }
    fn roll_to_choice(&mut self) {
        let tilt = self.ram[TILT];
        self.ram[TILT] = match self.ram[CHOICE] {
            128.. if tilt != 5 => tilt.wrapping_add(1),
            ..=127 if tilt != 0 => tilt - 1,
            _ => return,
        };
        self.draw_emblem();
    }
    fn choose_next(&mut self) {
        let r = &mut self.ram;
        if r[PAD1] & SELECT != 0 {
            if r[BUTTON_LATCH] & SELECT == 0 {
                r[BUTTON_LATCH] |= SELECT;
                r[CHOICE] ^= 128;
            }
            return;
        }
        r[BUTTON_LATCH] &= !SELECT;
        if r[PAD1] & DOWN != 0 {
            r[CHOICE] = 128;
        } else if r[PAD1] & UP != 0 {
            r[CHOICE] = 0;
        }
    }
}

impl Machine {
    /// Flash for a moment, and then lose the armor or the game.
    pub(super) fn take_hit(&mut self) {
        let time = self.hw.ram[NMI_COUNT];
        if time < FLASH_TIME {
            return self.hw.flash_player(time);
        }
        let armored = self.hw.ram[HEALTH] >= 128;
        if armored {
            let r = &mut self.hw.ram;
            r[HEALTH] = 0;
            r[OBJ_TYPE] = 0;
            r[BLINK_TIME] = ARMOR_BLINK;
            r.copy_within(SAVED_MODE..SAVED_SUBMODE + 1, MODE);
            r[SLOT_ZERO_MASK] = 128;
            self.hw.defeat_attacker();
        } else {
            self.hw.ram[FACING] = 128;
            self.hw.ram[TURNING] = 0;
        }
        // The colors without armor, or those of the explosion.
        for i in 0..4 {
            let place = usize::from(i);
            if armored {
                let color = self.hw.lookup(tables::PLAYER_COLORS, 4 + i);
                self.hw.ram[PALETTE_BUFFER + 12 + place] = color;
                self.hw.ram[PALETTE_BACKUP + 12 + place] = color;
            } else {
                self.hw.ram[PALETTE_BUFFER + 8 + place] =
                    self.hw.lookup(tables::PLAYER_COLORS, 8 + i);
            }
        }
        if armored {
            self.hw.ram[PALETTE_BUFFER + 15] = self.hw.ram[BACKDROP_COLOR];
            self.hw.ram[PALETTE_BACKUP + 15] = self.hw.ram[BACKDROP_COLOR];
        }
        self.send_palette();
        self.hw.stop_flash();
        self.actor_frame();
        if !armored {
            let r = &mut self.hw.ram;
            r[PRIORITY_SOUND] = 9;
            r[MUSIC_REQUEST] = 1;
            r[SUBMODE] = r[SUBMODE].wrapping_add(1);
            self.hw.flash_player(self.hw.ram[NMI_COUNT]);
        }
    }

    /// Wait for Start on the score, and let its colors change. The scene that
    /// shows the bonus does the same.
    pub(super) fn wait_on_score(&mut self) {
        let h = &mut self.hw;
        if h.ram[PAD1] & START != 0 {
            h.ram[BUTTON_LATCH] = START;
            h.ram[MUSIC_REQUEST] = 1;
            h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
            return h.leave_through_fade();
        }
        h.ram[SCENE_STEP] = h.ram[SCENE_STEP].wrapping_add(1);
        let first = h.ram[SCENE_STEP] & 0x1c;
        for i in 0..4 {
            let color = h.lookup(tables::SCORE_COLORS, first + i);
            h.ram[PALETTE_BUFFER + 23 - usize::from(i)] = color;
        }
        self.send_palette();
    }
    pub(super) fn prepare_game_over(&mut self) {
        let step = self.hw.ram[SUBMODE];
        self.load_stage();
        self.hw.ram[SUBMODE] = step;
        self.hw.blank_picture();
        self.hw.ram[NEXT_COLUMN] = 31;
        self.draw_background(Redraw::GameOver, false);
    }
    /// The background of the last menu is ready.
    pub(super) fn show_game_over(&mut self) {
        let h = &mut self.hw;
        for place in [
            SKIP_VIDEO,
            SCROLL_X,
            SCROLL_Y,
            GRAVITY,
            WEAPON,
            SHIELD,
            GRAVITY_ATTACK,
            SCENE_DELAY,
            SCENE_STEP,
        ] {
            h.ram[place] = 0;
        }
        h.scroll_effect();
        h.ram[CHR_BANKS + 2..CHR_BANKS + 6].copy_from_slice(&[0x78, 0x79, 0x7a, 0x7b]);
        let tiles = h.lookup(tables::STAGE_TILES, h.stage());
        h.use_tiles(0, tiles);
        h.ram[PPU_CTRL_SHADOW] &= 0xfe;
        h.blacken_palettes();
        h.load_text_colors();
        for i in 0..8 {
            h.ram[PALETTE_BACKUP + 8 + usize::from(i)] = h.lookup(tables::GAME_OVER_COLORS, i);
        }
        h.darken(28..32);
        h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    }
    /// Fade in the text, and then the rest of the stage.
    pub(super) fn fade_game_over_in(&mut self) {
        self.hw.drift();
        if self.hw.ram[SCENE_STEP] == 0 {
            self.fade_step(true);
            let h = &mut self.hw;
            if h.ram[FADE_CHANGED] == 0 {
                h.ram[SCENE_DELAY] = 1;
                h.ram[SCENE_STEP] = 1;
                h.load_stage_colors();
                h.darken(16..28);
            }
            return;
        }
        self.hw.ram[SCENE_DELAY] = self.hw.ram[SCENE_DELAY].wrapping_sub(1);
        if self.hw.ram[SCENE_DELAY] == 0 {
            self.fade_step(true);
            let h = &mut self.hw;
            if h.ram[FADE_CHANGED] == 0 {
                h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
                h.ram[TILT] = 0;
                for i in 0..64 {
                    h.ram[OAM_Y + usize::from(i)] = h.lookup(tables::GAME_OVER_SPRITES, i);
                }
                h.draw_emblem();
                h.ram[MUSIC_REQUEST] = 0x39;
            }
        }
        self.hw.ram[SCENE_DELAY] = 1;
    }
    /// Continue from this stage, or return to the title.
    pub(super) fn game_over_menu(&mut self) {
        let h = &mut self.hw;
        h.drift();
        h.roll_to_choice();
        if h.ram[PAD1] & START == 0 {
            h.ram[BUTTON_LATCH] &= !START;
        }
        if h.ram[PAD1] & START == 0 || h.ram[BUTTON_LATCH] & START != 0 {
            return h.choose_next();
        }
        h.hide_sprites();
        h.ram[PRIORITY_SOUND] = 1;
        h.ram[MUSIC_REQUEST] = 1;
        h.ram[SUBMODE] = 0;
        if h.ram[CHOICE] >= 128 {
            h.ram[MODE] = mode::TITLE;
            return h.restart_title();
        }
        h.ram[LIVES] = 2;
        // The game-over backdrop uses the preceding stage. Retry the fight itself.
        if h.extra.rush {
            h.ram[LEVEL] += 1;
        }
        h.ram[MODE] = mode::INTRO;
        h.ram[OBJ_TYPE] = 0;
        // The score keeps the last two digits, as far as they were shown.
        h.keep_points(|r| {
            r[SECOND_SCORE..SECOND_SCORE + 6].fill(0);
            r[SCORE_DIGITS + 2..SCORE_DIGITS + 7].fill(0);
            if r[SCORE_DIGITS + 1].wrapping_sub(10) >= 128 {
                r[SCORE_DIGITS + 1] = 0;
            }
        });
        h.leave_through_fade();
    }
}
