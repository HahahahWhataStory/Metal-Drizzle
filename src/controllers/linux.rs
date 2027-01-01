//! Controllers on Linux, through SDL 2, which is part of the program.
use super::{LABELS, Pad, Reading, State};
use sdl2::{
    GameControllerSubsystem, JoystickSubsystem,
    controller::{Axis, Button, GameController},
};
use std::time::{Duration, Instant};

const SCAN: Duration = Duration::from_secs(1);

pub struct Backend {
    controllers: GameControllerSubsystem,
    _joysticks: JoystickSubsystem,
    open: Vec<GameController>,
    scan: Option<Instant>,
}
impl Backend {
    pub fn start(_: &winit::window::Window) -> Result<Self, String> {
        // Leave Control+C in the terminal alone.
        sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
        // SDL does not know the game's window.
        sdl2::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
        let sdl = sdl2::init()?;
        let controllers = sdl.game_controller()?;
        let joysticks = sdl.joystick()?;
        // Nothing reads the event queue.
        controllers.set_event_state(false);
        joysticks.set_event_state(false);
        Ok(Self {
            controllers,
            _joysticks: joysticks,
            open: Vec::new(),
            scan: None,
        })
    }
    pub fn read(&mut self, _: bool) -> Vec<Reading> {
        self.controllers.update();
        self.open.retain(GameController::attached);
        if self.scan.is_none_or(|t| t.elapsed() >= SCAN) {
            self.scan = Some(Instant::now());
            self.find();
        }
        let read = |pad: &GameController| Reading {
            id: pad.instance_id(),
            pad: Pad::new(pad.name(), LABELS),
            state: state(|b| pad.button(b), |a| pad.axis(a)),
        };
        self.open.iter().map(read).collect()
    }
    fn find(&mut self) {
        for index in 0..self.controllers.num_joysticks().unwrap_or(0) {
            if self.controllers.is_game_controller(index)
                && let Ok(pad) = self.controllers.open(index)
                && !self
                    .open
                    .iter()
                    .any(|p| p.instance_id() == pad.instance_id())
            {
                self.open.push(pad);
            }
        }
    }
}

fn state(button: impl Fn(Button) -> bool, axis: impl Fn(Axis) -> i16) -> State {
    use Button::*;
    const ORDER: [(u16, Button); 14] = [
        (0, DPadUp),
        (1, DPadDown),
        (2, DPadLeft),
        (3, DPadRight),
        (4, Start),
        (5, Back),
        (6, LeftStick),
        (7, RightStick),
        (8, LeftShoulder),
        (9, RightShoulder),
        (12, A),
        (13, B),
        (14, X),
        (15, Y),
    ];
    let held = ORDER.iter().filter(|(_, b)| button(*b));
    State {
        buttons: held.fold(0, |all, (bit, _)| all | 1 << bit),
        triggers: [Axis::TriggerLeft, Axis::TriggerRight].map(|a| (axis(a).max(0) >> 7) as u8),
        left: [axis(Axis::LeftX), axis(Axis::LeftY).saturating_neg()],
        right: [axis(Axis::RightX), axis(Axis::RightY).saturating_neg()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pad_axes_and_buttons() {
        let state = state(
            |b| matches!(b, Button::Start | Button::A | Button::RightShoulder),
            |a| match a {
                Axis::LeftY => i16::MIN,
                Axis::TriggerLeft => i16::MAX,
                _ => 0,
            },
        );
        assert_eq!(state.buttons, 0x1210);
        assert_eq!(state.left, [0, i16::MAX]);
        assert_eq!(state.triggers, [255, 0]);
    }
}
