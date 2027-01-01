//! Solid objects that move: they carry the player, push them, or crush them
//! between two walls.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
};

/// Sides of the player that something presses on, in [`CONTACT`].
const ABOVE: u8 = 0x10;
const BELOW: u8 = 0x20;
const LEFT: u8 = 0x40;
const RIGHT: u8 = 0x80;
/// The place in a jump from which the player falls.
const FALLING: u8 = 0x1e;
const LANDING: u8 = 0x1a;
/// A longer push than this moves the player to the wrong side.
const LONGEST_PUSH: u8 = 8;

/// The size of a distance whose high byte only tells the sign.
fn length(distance: u16) -> u8 {
    if distance < 0x8000 {
        distance as u8
    } else {
        (distance as u8).wrapping_neg()
    }
}

#[derive(Clone, Copy)]
struct Span {
    start: u16,
    end: u16,
}

impl Hardware {
    fn span(&self, start: usize, end: usize) -> Span {
        Span {
            start: self.ptr(start),
            end: self.ptr(end),
        }
    }
    /// The player's box. In the air it reaches one pixel further up and down.
    fn measure_player(&mut self) {
        let (x, y) = self.object_position(0);
        self.put_ptr(TARGET_LEFT, x.wrapping_add(4));
        self.put_ptr(TARGET_RIGHT, x.wrapping_add(0x1b));
        let air = self.ram[JUMP_TIME] != 0;
        let mut wraps = false;
        let (top, bottom) = if self.ram[VERTICAL_WRAP] == 0 {
            let reach = u16::from(air);
            (y.wrapping_sub(reach), y.wrapping_add(0x1f + reach))
        } else {
            let mut top = y & 255;
            let mut bottom = top + 0x1f;
            if bottom >= 240 {
                bottom -= 240;
                wraps = true;
            }
            if air {
                if top == 0 {
                    top = 240;
                    wraps = !wraps;
                }
                top -= 1;
                bottom += 1;
                if bottom == 240 {
                    bottom = 0;
                    wraps = !wraps;
                }
            }
            (top, bottom)
        };
        self.put_ptr(TARGET_TOP, top);
        self.put_ptr(TARGET_BOTTOM, bottom);
        self.ram[TARGET_WRAPS] = if wraps { 128 } else { 0 };
    }
    /// Whether the player touches the object whose box was loaded.
    fn player_touches(&self) -> bool {
        let object = self.span(PLAYER_LEFT, PLAYER_RIGHT);
        let player = self.span(TARGET_LEFT, TARGET_RIGHT);
        let beside = if object.start < 0x8000 && object.start >= player.start {
            object.start > player.end
        } else {
            object.end >= 0x8000 || object.end < player.start
        };
        if beside {
            return false;
        }
        let object = self.span(PLAYER_TOP, PLAYER_BOTTOM);
        let player = self.span(TARGET_TOP, TARGET_BOTTOM);
        if self.ram[VERTICAL_WRAP] != 0 {
            let (top, bottom) = (object.start as u8, object.end as u8);
            let (player_top, player_bottom) = (player.start as u8, player.end as u8);
            if self.ram[TARGET_WRAPS] >= 128 {
                return top >= player_top
                    || top <= player_bottom
                    || bottom >= player_top
                    || bottom < player_bottom
                    || bottom < top;
            }
            if top >= bottom {
                return top < player_top || top <= player_bottom || bottom >= player_top;
            }
        }
        if object.start < 0x8000 && object.start >= player.start {
            return object.start <= player.end;
        }
        if object.end >= 0x8000 {
            return false;
        }
        object.end >= player.start
            // The top of the picture, which the object passes.
            || object.end >> 8 == player.start >> 8
                && (object.end as u8) < object.start as u8
                && object.start < 0x8000
    }

    fn crush_player(&mut self) {
        let r = &mut self.ram;
        r[MODE] = mode::LOST_LIFE;
        r[SUBMODE] = 0;
        r[NMI_COUNT] = 0;
        r[HEALTH] = 0;
        r[DEFEAT_CAUSE] = 0;
        r[PRIORITY_SOUND] = 8;
    }
    /// Note the side that is pressed. Two opposite ones crush the player.
    fn press(&mut self, side: u8, opposite: u8) {
        if self.ram[CONTACT] & opposite != 0 {
            self.crush_player();
            if matches!(side, LEFT | RIGHT) {
                return;
            }
        }
        self.ram[CONTACT] |= side;
    }
    /// Move the player by the push, and add it to those of other objects.
    fn push_player(&mut self) {
        let (x, y) = self.object_position(0);
        let (dx, dy) = (self.ptr(PUSH_X), self.ptr(PUSH_Y));
        self.set_object_x(0, x.wrapping_add(dx));
        self.set_object_y(0, y.wrapping_add(dy));
        self.put_ptr(CARRIED_X, self.ptr(CARRIED_X).wrapping_add(dx));
        self.put_ptr(CARRIED_Y, self.ptr(CARRIED_Y).wrapping_add(dy));
    }

    /// React to an object that the player touches.
    fn meet_object(&mut self, slot: usize) {
        self.put_ptr(PUSH_X, 0);
        self.put_ptr(PUSH_Y, 0);
        let r = &mut self.ram;
        r[PREVIOUS_TARGET_DY] = r[TARGET_DY];
        r[TARGET_DX] = r[VELOCITY_X + slot];
        r[TARGET_DY] = r[VELOCITY_Y + slot];
        let (own, other) = (r[VELOCITY_Y] as i8, r[VELOCITY_Y + slot] as i8);
        if own == other {
            if own == 0 {
                r[TARGET_DY] = r[PREVIOUS_TARGET_DY];
            }
            return self.move_along(slot);
        }
        // In a looping stage the object may be on the other side of the seam.
        let seam =
            r[VERTICAL_WRAP] != 0 && r[TARGET_WRAPS] >= 128 && r[PLAYER_TOP] >= r[PLAYER_BOTTOM];
        let falling = other > own;
        let push = if falling {
            if seam {
                self.put_ptr(TARGET_TOP, self.ptr(TARGET_TOP).wrapping_sub(240));
            }
            self.ptr(PLAYER_BOTTOM).wrapping_sub(self.ptr(TARGET_TOP))
        } else {
            if seam {
                self.put_ptr(TARGET_BOTTOM, self.ptr(TARGET_BOTTOM).wrapping_add(240));
            }
            self.ptr(PLAYER_TOP).wrapping_sub(self.ptr(TARGET_BOTTOM))
        };
        // They met from the side unless the speeds explain the distance.
        let difference = (own as u8).wrapping_sub(other as u8);
        let explained = if difference < 128 {
            length(push) <= difference
        } else {
            length(push).wrapping_neg() >= difference
        };
        if !explained {
            self.ram[TARGET_DY] = self.ram[PREVIOUS_TARGET_DY];
            return self.push_aside(slot);
        }
        self.put_ptr(PUSH_Y, push);
        if falling {
            self.press(ABOVE, BELOW);
        } else {
            self.press(BELOW, ABOVE);
        }
        self.push_vertically(slot);
    }
    fn push_vertically(&mut self, slot: usize) {
        let inverted = self.ram[OBJ_RENDER_FLAGS] >= 128;
        let push = self.ram[PUSH_Y];
        if push != 0 && (push >= 128) != inverted {
            // Stand on the object.
            if !matches!(self.ram[JUMP_TIME], 0 | FALLING | LANDING) {
                self.ram[SOUND_EFFECT] = 7;
            }
            self.ram[JUMP_TIME] = 0;
            self.ram[PUSHED] = 128;
            self.ram[BUTTON_LATCH] &= 0xcf;
            let speed = self.ram[VELOCITY_X + slot] as i8;
            self.put_ptr(PUSH_X, i16::from(speed) as u16);
        } else if push != 0 {
            self.ram[JUMP_TIME] = FALLING;
            self.ram[BUTTON_LATCH] &= 0xcf;
        }
        self.push_player();
    }
    /// The object and the player move up or down at the same speed.
    fn move_along(&mut self, slot: usize) {
        match self.ram[JUMP_TIME] {
            0 => {
                let standing = if self.ram[GRAVITY] < 128 {
                    self.ram[TARGET_BOTTOM] == self.ram[PLAYER_TOP]
                } else {
                    self.ram[TARGET_TOP] == self.ram[PLAYER_BOTTOM]
                };
                if !standing {
                    self.push_aside(slot);
                }
            }
            LANDING => self.ram[JUMP_TIME] = 0,
            FALLING => {
                let back = (self.ram[VELOCITY_X] as i8).wrapping_neg();
                self.put_ptr(PUSH_X, i16::from(back) as u16);
                self.push_player();
            }
            _ => self.push_aside(slot),
        }
    }
    /// Keep the player beside the object.
    fn push_aside(&mut self, slot: usize) {
        let (own, other) = (
            self.ram[VELOCITY_X] as i8,
            self.ram[VELOCITY_X + slot] as i8,
        );
        let (object, player) = (self.ptr(PLAYER_LEFT), self.ptr(TARGET_LEFT));
        let right = match own {
            0 if other == 0 || object == player => return self.push_player(),
            0 => object < player,
            _ if own == other => own > 0,
            _ => other > own,
        };
        let push = if right {
            self.press(LEFT, RIGHT);
            let edge = self.ptr(PLAYER_RIGHT);
            edge.wrapping_sub(player).wrapping_add(1)
        } else {
            self.press(RIGHT, LEFT);
            let edge = self.ptr(TARGET_RIGHT);
            object.wrapping_sub(edge).wrapping_sub(1)
        };
        let near = length(push) < LONGEST_PUSH;
        self.put_ptr(PUSH_X, if near { push } else { 0 });
        self.push_player();
    }

    /// Move the stage along its path: a direction and a time for each step.
    /// Returns whether the picture reached another column.
    fn step_path(&mut self) -> bool {
        let direction = self.ram[PATH_DIRECTION];
        self.ram[PATH_DX] = self.lookup(tables::PATH_SPEED_X, direction);
        self.ram[PATH_DY] = self.lookup(tables::PATH_SPEED_Y, direction);
        let x = self.ptr(PATH_X).wrapping_add(1);
        self.put_ptr(PATH_X, x);
        let column = (x >> 4) as u8;
        self.ram[PATH_COLUMN] = column;
        let previous = std::mem::replace(&mut self.ram[PATH_LAST_COLUMN], column);
        previous != column
    }
    /// The stage takes objects with it that stand still, and leaves behind
    /// those outside the picture.
    fn drag_objects(&mut self) {
        const ATTACHED: u8 = 0x10;
        let r = &mut self.ram;
        for slot in 4..OBJECT_SLOTS {
            let (active, visible) = (r[OBJ_ACTIVE + slot], r[VISIBLE + slot] >= 128);
            let still = r[VELOCITY_X + slot] == 0 && r[VELOCITY_Y + slot] == 0;
            if active == 0 {
                continue;
            }
            if r[COLLISION_FLAGS + slot] & ATTACHED == 0 {
                if !visible && still && active >= 128 {
                    r[OBJ_XHI + slot] = 128;
                }
            } else if !visible && active >= 128 {
                r[OBJ_XHI + slot] = 128;
            } else if still {
                r[VELOCITY_X + slot] = r[PATH_DX];
                r[VELOCITY_Y + slot] = r[PATH_DY];
            }
        }
    }
    /// Move the path's background without the path, behind a menu.
    pub(super) fn advance_path(&mut self) {
        // The original skips 0 here instead of turning to the next page.
        self.ram[PATH_X] = self.ram[PATH_X].checked_add(1).unwrap_or(1);
        self.ram[PATH_DIRECTION] = 0;
    }
    /// Take the next step of the path when the current one is over.
    fn continue_path(&mut self) {
        self.ram[PATH_TIME] = self.ram[PATH_TIME].wrapping_sub(1);
        if self.ram[PATH_TIME] != 0 {
            return;
        }
        self.ram[PATH_STEP] = self.ram[PATH_STEP].wrapping_add(1);
        let step = u16::from(self.ram[PATH_STEP].wrapping_mul(2));
        let place = self.ptr(STAGE_PATH_PTR).wrapping_add(step);
        let direction = self.read(place);
        if direction < 128 {
            self.ram[PATH_DIRECTION] = direction;
            self.ram[PATH_TIME] = self.read(place.wrapping_add(1));
            return;
        }
        // The path is over, and with it the stage.
        self.finish_actors(true);
        if self.ram[STAGE_EXIT] == 0 && self.ram[STAGE_INDEX] == 4 {
            self.ram[SUBMODE] = 4;
            self.ram[MODE] = mode::BOSS_DEFEAT;
            self.put_ptr(STAGE_CLOCK_SECONDS, 0);
        } else {
            self.ram[SUBMODE] = 5;
        }
    }
}

impl Machine {
    /// Let a solid object act on the player.
    pub(super) fn carry_player(&mut self, slot: usize) {
        self.hw.load_bounds(slot);
        self.hw.measure_player();
        if self.hw.player_touches() {
            self.hw.meet_object(slot);
        }
    }
    pub(super) fn follow_stage_path(&mut self) {
        if self.hw.step_path() {
            self.load_path_objects();
            self.send_palette();
        }
        self.hw.drag_objects();
        self.hw.continue_path();
    }
}
