//! Pair 0 gameplay, pause and gravity-relative animation selection.
use crate::ram::button::*;
use crate::ram::*;
use crate::{machine::Machine, routines::at};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    kind: u8,
    frame: u8,
    playing: bool,
}
impl Pose {
    fn new(kind: u8, frame: u8) -> Self {
        Self {
            kind,
            frame,
            playing: true,
        }
    }
    fn aiming(self, air: bool, moving: bool) -> Self {
        if moving && !air {
            return match (self.kind, self.frame) {
                (1, _) | (2, 0) => Self {
                    playing: true,
                    ..self
                },
                (2, 1) => Self::new(1, 0),
                _ => Self::new(2, 0),
            };
        }
        let start = if air { 4 } else { 0 };
        if self.kind != 2 || self.frame < start || (!air && self.frame > 2) {
            Self::new(2, start)
        } else {
            Self {
                playing: self.frame != start + 2,
                ..self
            }
        }
    }
    fn crouching(self, air: bool) -> Self {
        if self.kind != 3 || (air && self.frame < 3) {
            return Self::new(3, if air { 4 } else { 0 });
        }
        if air {
            return Self {
                playing: self.frame != 6,
                ..self
            };
        }
        if matches!(self.frame, 2 | 6) {
            Self {
                kind: 3,
                frame: 2,
                playing: false,
            }
        } else {
            self
        }
    }
    fn neutral(self, air: bool, moving: bool) -> Self {
        match (air, moving, self.kind) {
            (true, _, _) => Self {
                kind: 7,
                frame: 3,
                playing: false,
            },
            (_, true, 0) => self,
            (_, true, _) => Self::new(0, 0),
            (_, false, 7) => Self {
                playing: self.playing && self.frame != 2,
                ..self
            },
            _ => Self::new(7, 0),
        }
    }
}

impl Machine {
    fn start_pressed(&mut self) -> bool {
        let r = &mut self.hw.ram;
        let fresh = r[PAD1] & START != 0 && r[BUTTON_LATCH] & START == 0;
        r[BUTTON_LATCH] = (r[BUTTON_LATCH] & !START) | (r[PAD1] & START);
        fresh
    }
    pub(super) fn pause_menu(&mut self, enter: bool) {
        if enter {
            if self.hw.ram[SOUND_EFFECT] < 128 {
                self.hw.ram[SOUND_EFFECT] = 1;
                self.hw.ram[SUBMODE] = 1;
            }
        } else if self.start_pressed() {
            let r = &mut self.hw.ram;
            r.copy_within(SAVED_MODE..SAVED_SUBMODE + 1, MODE);
            r[SKIP_AUDIO] = 0;
            r[TIMER_PAUSED] = 0;
            r[PRIORITY_SOUND] = 0x11;
            if r[PAD1] == START | SELECT {
                r[GRAVITY_CONTROL_INVERSE] = r[GRAVITY_CONTROL];
                r[GRAVITY_CONTROL] ^= 128
            }
        } else {
            self.hw.ram[SKIP_AUDIO] = 128
        }
    }
    fn player_animation(r: &mut [u8]) {
        let pad = r[PAD1];
        let moving = pad & SIDEWAYS != 0;
        let air = r[JUMP_TIME] != 0;
        let down = if r[GRAVITY] >= 128 { UP } else { DOWN };
        let aim = if pad & DOWN != 0 { DOWN } else { pad & UP };
        let current = Pose {
            kind: r[OBJ_POSE],
            frame: r[OBJ_FRAME],
            playing: r[ANIMATING] >= 128,
        };
        let next = if aim == 0 {
            current.neutral(air, moving)
        } else if aim == down {
            if current.kind == 3 && !air {
                r[OBJ_STATE] = 128
            }
            current.crouching(air)
        } else {
            current.aiming(air, moving)
        };
        r[OBJ_POSE] = next.kind;
        r[OBJ_FRAME] = next.frame;
        r[ANIMATING] = if next.playing { 128 } else { 0 };
    }
    fn player_contacts(&mut self) -> Result<(), String> {
        self.hw.ram[CARRIED_X..=CARRIED_Y + 1].fill(0);
        for slot in (3..24).rev() {
            if self.hw.ram[OBJ_ACTIVE + slot] != 0 && self.hw.ram[COLLISION_FLAGS + slot] & 32 != 0
            {
                self.reg.x = slot as u8;
                self.call(at::COMMON_DCF7, at::MODES_8BEE)?;
                self.call(at::MODES_8BF9, at::MODES_8BF1)?;
            }
        }
        self.reg.x = 2;
        Ok(())
    }
    pub(super) fn gameplay(&mut self) -> Result<u16, String> {
        self.hw.ram[TARGET_DX..=TARGET_DY].fill(0);
        self.hw.ram[CONTACT] = 0;
        if self.hw.ram[PATH_ACTIVE] >= 128 {
            self.call(at::MODES_9ED7, at::MODES_AD9D)?
        }
        self.hw.walk();
        if self.hw.ram[JUMP_TIME] == 0 {
            self.hw.check_support();
        }
        self.apply_gravity();
        self.hw.move_vertically();
        let dx = self.hw.ram[VELOCITY_X] as i8;
        if dx != 0 {
            self.hw.check_wall(dx > 0);
        }
        self.hw.check_landing();
        self.player_contacts()?;
        // Camera movement can fill the tile queue. Return through the frame
        // dispatcher so the vblank upload can resume this phase next frame.
        self.reg.save_return(&mut self.hw, at::MODES_ADB7);
        Ok(at::MODES_AB53)
    }
    /// Apply platform motion on top of the player's own, then follow with the
    /// camera. Column uploads can suspend here, so the rest runs at $AB87.
    pub(super) fn ride_platform(&mut self) -> u16 {
        let r = &mut self.hw.ram;
        let drift = i16::from(r[PLAYER_DRIFT] as i8);
        r[DIGIT_SCRATCH] = if drift < 0 { 255 } else { 0 };
        let total = u16::from_le_bytes([r[CARRIED_X], r[CARRIED_X + 1]]).wrapping_add_signed(drift);
        r[VELOCITY_X] = total as u8;
        if total == 0 {
            return at::MODES_AB87;
        }
        // Only the low byte moves the player, so 128 to 255 also counts as left.
        let right = (256..0x8000).contains(&total) || total < 128;
        self.hw.check_wall(right);
        self.reg.save_return(&mut self.hw, at::MODES_AB87);
        if right {
            at::MODES_BBB1
        } else {
            at::MODES_BC04
        }
    }
    pub(super) fn after_camera(&mut self) -> Result<u16, String> {
        if self.hw.ptr(PUSH_Y) != 0 {
            self.hw.check_platform_crush();
        }
        self.advance_jump();
        self.refresh_objects()?;
        let r = &mut self.hw.ram;
        if r[OBJ_ACTIVE] >= 128 && r[ANIMATING] >= 128 && r[GAME_TICK] & r[ANIMATION_MASK] == 0 {
            r[OBJ_FRAME] = r[OBJ_FRAME].wrapping_add(1) & 7;
        }
        if self.start_pressed() {
            let r = &mut self.hw.ram;
            r.copy_within(MODE..HANDLER_PTR, SAVED_MODE);
            r[PRIORITY_SOUND] = 0x11;
            r[TIMER_PAUSED] = 128;
            r[MODE] = mode::PAUSE;
            r[SUBMODE] = 0;
            r[SOUND_COMMAND] = 0;
        }
        if self.hw.ram[FLIPPING_GRAVITY] >= 128 {
            return Ok(at::MODES_ACD3);
        }
        let r = &mut self.hw.ram;
        if r[OBJ_POSE] == 7 && r[OBJ_FRAME] >= 5 {
            r[OBJ_FRAME] = 3;
            r[ANIMATING] = 0;
        }
        if self.hw.ram[TURNING] < 128 {
            Self::player_animation(&mut self.hw.ram)
        }
        Ok(at::MODES_AF7D)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crouch_follows_gravity() {
        let mut ram = [0; RAM_SIZE];
        ram[PAD1] = DOWN;
        Machine::player_animation(&mut ram);
        assert_eq!(ram[OBJ_POSE], 3);
        ram[GRAVITY] = 128;
        Machine::player_animation(&mut ram);
        assert_eq!(ram[OBJ_POSE], 2);
    }
}
