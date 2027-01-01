//! Gameplay, pause and gravity-relative animation selection.
use super::stage_start::{Gameplay, Pause};
use crate::machine::{Hardware, Machine};
use crate::ram::button::*;
use crate::ram::*;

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
    fn player_contacts(&mut self) {
        const SOLID: u8 = 32;
        self.hw.ram[CARRIED_X..=CARRIED_Y + 1].fill(0);
        for slot in (3..OBJECT_SLOTS).rev() {
            let r = &self.hw.ram;
            if r[OBJ_ACTIVE + slot] != 0 && r[COLLISION_FLAGS + slot] & SOLID != 0 {
                self.carry_player(slot);
            }
        }
    }
    /// One frame of the game. A full queue can pause it, so that what follows
    /// needs to know who asked for it.
    pub(super) fn gameplay(&mut self, gameplay: Gameplay) {
        self.hw.ram[TARGET_DX..=TARGET_DY].fill(0);
        self.hw.ram[CONTACT] = 0;
        if self.hw.ram[PATH_ACTIVE] >= 128 {
            self.follow_stage_path();
        }
        self.hw.move_player();
        self.player_contacts();
        if let Some(column) = self.hw.ride_platform() {
            self.hw.request_column(column);
            if self.hw.ram[QUEUE_READ] == 0 {
                self.pending = Some(Pause::Camera(gameplay));
                return;
            }
            self.stream_column();
        }
        self.finish_gameplay(gameplay);
    }
    /// Draw the column that had to wait for the queue.
    pub(super) fn follow_camera(&mut self, gameplay: Gameplay) {
        self.stream_column();
        self.finish_gameplay(gameplay);
    }
    fn finish_gameplay(&mut self, gameplay: Gameplay) {
        self.hw.finish_ride();
        if self.hw.ptr(PUSH_Y) != 0 {
            self.hw.check_platform_crush();
        }
        self.hw.advance_jump();
        self.refresh_objects();
        self.hw.advance_player_frame();
        if self.start_pressed() {
            let r = &mut self.hw.ram;
            r.copy_within(MODE..=SUBMODE, SAVED_MODE);
            r[PRIORITY_SOUND] = 0x11;
            r[TIMER_PAUSED] = 128;
            r[MODE] = mode::PAUSE;
            r[SUBMODE] = 0;
            r[SOUND_COMMAND] = 0;
        }
        self.hw.animate_player();
        self.hw.update_weapons();
        self.hw.ram[PUSHED] = 0;
        self.hw.scroll_effect();
        self.hw.scroll_camera();
        self.actor_frame();
        match gameplay {
            Gameplay::Play => {}
            Gameplay::Demo => self.finish_demo_frame(),
            Gameplay::Cleared(clearing) => self.finish_cleared(clearing),
        }
    }
}

impl Hardware {
    /// Apply platform motion on top of the player's own, then follow with the
    /// camera. Returns the column that comes into view.
    fn ride_platform(&mut self) -> Option<u8> {
        let drift = i16::from(self.ram[PLAYER_DRIFT] as i8);
        let total = self.ptr(CARRIED_X).wrapping_add_signed(drift);
        self.ram[VELOCITY_X] = total as u8;
        if total == 0 {
            return None;
        }
        // Only the low byte moves the player, so 128 to 255 also counts as left.
        let right = (256..0x8000).contains(&total) || total < 128;
        self.check_wall(right);
        self.track_camera(right)
    }
    pub(super) fn move_player(&mut self) {
        self.walk();
        if self.ram[JUMP_TIME] == 0 {
            self.check_support();
        }
        self.apply_gravity();
        self.move_vertically();
        let dx = self.ram[VELOCITY_X] as i8;
        if dx != 0 {
            self.check_wall(dx > 0);
        }
        self.check_landing();
    }
    pub(super) fn advance_player_frame(&mut self) {
        let r = &mut self.ram;
        if r[OBJ_ACTIVE] >= 128 && r[ANIMATING] >= 128 && r[GAME_TICK] & r[ANIMATION_MASK] == 0 {
            r[OBJ_FRAME] = r[OBJ_FRAME].wrapping_add(1) & 7;
        }
    }
    pub(super) fn animate_player(&mut self) {
        if self.ram[FLIPPING_GRAVITY] >= 128 {
            return self.flip_player();
        }
        let r = &mut self.ram;
        if r[OBJ_POSE] == 7 && r[OBJ_FRAME] >= 5 {
            r[OBJ_FRAME] = 3;
            r[ANIMATING] = 0;
        }
        if r[TURNING] < 128 {
            Machine::player_animation(r);
        }
    }
    /// Turn the robot over in the middle of its somersault. With the gravity
    /// attack the enemies turn over as well, when it ends.
    fn flip_player(&mut self) {
        const SOMERSAULT: u8 = 4;
        const ATTACK: u8 = 5;
        const ATTACKED: u8 = 255;
        let r = &mut self.ram;
        let frame = r[OBJ_FRAME];
        let turn = match r[OBJ_POSE] {
            _ if r[JUMP_TIME] == 0 => {
                if std::mem::take(&mut r[FLIPPING_GRAVITY]) != ATTACKED {
                    self.turn_enemies_over();
                }
                true
            }
            SOMERSAULT => {
                if frame >= 5 {
                    r[OBJ_POSE] = 7;
                    r[OBJ_FRAME] = 4;
                }
                frame == 3
            }
            ATTACK => {
                if frame == 5 {
                    r[OBJ_FRAME] = 3;
                    if std::mem::replace(&mut r[FLIPPING_GRAVITY], ATTACKED) != ATTACKED {
                        self.turn_enemies_over();
                    }
                }
                frame == 2
            }
            _ => {
                if frame >= 5 {
                    r[OBJ_FRAME] = 3;
                    r[FLIPPING_GRAVITY] = 0;
                    r[ANIMATING] = 0;
                    self.turn_enemies_over();
                }
                false
            }
        };
        if turn {
            self.ram[OBJ_RENDER_FLAGS] = self.ram[OBJ_RENDER_FLAGS] & 127 | self.ram[GRAVITY];
        }
    }
    fn turn_enemies_over(&mut self) {
        let r = &mut self.ram;
        for slot in 1..OBJECT_SLOTS {
            if r[OBJ_ACTIVE + slot] >= 128 && r[COLLISION_FLAGS + slot] >= 128 {
                r[OBJ_RENDER_FLAGS + slot] ^= 128;
                r[JUMP_TIME + slot] = 0;
            }
        }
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
