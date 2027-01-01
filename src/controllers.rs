//! Game controllers, read through what each system offers. All of them report the
//! same buttons and axes, as on an Xbox controller.
use crate::bindings::{Device, LABELS, Labels, Source};
use crate::ram::button::A;
#[cfg(target_os = "linux")]
#[path = "controllers/linux.rs"]
mod backend;
#[cfg(target_os = "macos")]
#[path = "controllers/mac.rs"]
mod backend;
#[cfg(windows)]
#[path = "controllers/windows.rs"]
mod backend;

/// An axis counts as pressed from the first value, until it is below the second.
const PRESS: i32 = 16000;
const RELEASE: i32 = 12000;
/// The numbers of the buttons in [`Source`], in the order of the bits in [`State`].
const BUTTONS: [Option<u8>; 16] = [
    Some(11), // D-pad up, down, left and right
    Some(12),
    Some(13),
    Some(14),
    Some(6), // Start and Back
    Some(4),
    Some(7), // Sticks
    Some(8),
    Some(9), // LB and RB
    Some(10),
    None,
    None,
    Some(0), // A, B, X and Y
    Some(1),
    Some(2),
    Some(3),
];

/// What the menu says about a controller.
#[derive(Clone, PartialEq, Debug)]
pub struct Pad {
    pub device: Device,
    pub name: String,
    pub labels: Labels,
}
impl Pad {
    fn new(name: impl Into<String>, labels: Labels) -> Self {
        Self {
            device: Device::Gamepad,
            name: name.into(),
            labels,
        }
    }
}
/// The bits of the buttons are those of XInput. Up and right are positive.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct State {
    buttons: u16,
    triggers: [u8; 2],
    left: [i16; 2],
    right: [i16; 2],
}
impl State {
    /// Everything that is down. A held axis needs a little less to stay so.
    fn down(&self, before: &[Source]) -> Vec<Source> {
        let buttons = BUTTONS.iter().enumerate();
        let buttons = buttons.filter(|(bit, _)| self.buttons >> bit & 1 != 0);
        let mut down: Vec<_> = buttons.filter_map(|(_, n)| n.map(Source::Button)).collect();
        // Down is positive in the bindings.
        let [[x, y], [right_x, right_y]] = [self.left, self.right].map(|s| s.map(i32::from));
        let [left, right] = self.triggers.map(|t| i32::from(t) * 128);
        for (n, value) in (0..).zip([x, -y, right_x, -right_y, left, right]) {
            let source = Source::Axis(n, value > 0);
            let held = before.contains(&source);
            if value.abs() > if held { RELEASE } else { PRESS } {
                down.push(source);
            }
        }
        down
    }
}
/// A controller that is connected, as its system reports it.
#[derive(Clone)]
struct Reading {
    /// Stays the same for as long as it is connected.
    id: u32,
    pad: Pad,
    state: State,
}

struct Controller {
    id: u32,
    pad: Pad,
    /// What is down.
    down: Vec<Source>,
}

#[derive(Default)]
pub struct Controllers {
    backend: Option<backend::Backend>,
    open: Vec<Controller>,
    /// The one used last.
    last: Option<u32>,
    players: [Option<u32>; 2],
}
impl Controllers {
    pub fn start(window: &winit::window::Window) -> Result<Self, String> {
        Ok(Self {
            backend: Some(backend::Backend::start(window)?),
            ..Default::default()
        })
    }
    /// Read all controllers. Returns what was just pressed.
    pub fn poll(&mut self, playing: bool) -> Vec<(Device, Source)> {
        let found = self.backend.as_mut().map(|b| b.read(playing));
        self.update(found.unwrap_or_default())
    }
    fn update(&mut self, found: Vec<Reading>) -> Vec<(Device, Source)> {
        self.open.retain(|c| found.iter().any(|r| r.id == c.id));
        let mut pressed = Vec::new();
        for Reading { id, pad, state } in found {
            let i = self.open.iter().position(|c| c.id == id);
            let i = i.unwrap_or_else(|| {
                let down = Vec::new();
                self.open.push(Controller { id, pad, down });
                self.open.len() - 1
            });
            let c = &mut self.open[i];
            let down = state.down(&c.down);
            let fresh = down.iter().filter(|s| !c.down.contains(s));
            let before = pressed.len();
            pressed.extend(fresh.map(|&s| (c.pad.device, s)));
            if pressed.len() > before {
                self.last = Some(id);
            }
            c.down = down;
        }
        pressed
    }
    pub fn clear_players(&mut self) {
        self.players = [None; 2];
    }

    /// Keep a controller in its slot when the other disconnects. With one
    /// controller at match start, the keyboard takes the first seat.
    /// If any button will do, those without a use count as A.
    pub fn battle_inputs(&mut self, bindings: &crate::bindings::Bindings, any: bool) -> [u8; 2] {
        for slot in &mut self.players {
            if !self.open.iter().any(|c| Some(c.id) == *slot) {
                *slot = None;
            }
        }
        for c in &self.open {
            if self.players.contains(&Some(c.id)) {
                continue;
            }
            let i = if self.open.len() == 1 {
                1
            } else if self.players[0].is_none() {
                0
            } else {
                1
            };
            if self.players[i].is_none() {
                self.players[i] = Some(c.id);
            }
        }
        self.players.map(|id| {
            let Some(c) = self.open.iter().find(|c| Some(c.id) == id) else {
                return 0;
            };
            let pad = bindings.pad(c.pad.device, |s| c.down.contains(&s));
            let button = c.down.iter().any(|s| matches!(s, Source::Button(_)));
            if any && pad == 0 && button { A } else { pad }
        })
    }
    pub fn is_down(&self, device: Device, source: Source) -> bool {
        let mut same = self.open.iter().filter(|c| c.pad.device == device);
        same.any(|c| c.down.contains(&source))
    }
    /// The controller used last, or else any.
    pub fn pad(&self) -> Option<&Pad> {
        let last = self.open.iter().find(|c| Some(c.id) == self.last);
        last.or(self.open.first()).map(|c| &c.pad)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::Bindings;

    const BOTTOM: u16 = 0x1000;
    fn reading(id: u32, state: State) -> Reading {
        let pad = Pad::new("Test", LABELS);
        Reading { id, pad, state }
    }
    fn buttons(buttons: u16) -> State {
        State {
            buttons,
            ..Default::default()
        }
    }

    #[test]
    fn controllers_come_and_go() {
        let bindings = Bindings::default();
        let mut c = Controllers::default();
        let pad =
            |c: &Controllers| bindings.pad(Device::Gamepad, |s| c.is_down(Device::Gamepad, s));

        assert_eq!(
            c.update(vec![reading(4, buttons(0)), reading(0, buttons(0))]),
            []
        );
        let held = || vec![reading(4, buttons(BOTTOM)), reading(0, buttons(0))];
        assert_eq!(c.update(held()), [(Device::Gamepad, Source::Button(0))]);
        assert_eq!(c.update(held()), [], "only once");
        assert_eq!((c.last, pad(&c)), (Some(4), 1));

        // Each player has a controller, and keeps it when the other one leaves.
        assert_eq!(c.battle_inputs(&bindings, false), [1, 0]);
        c.update(vec![reading(0, buttons(BOTTOM))]);
        assert_eq!(c.battle_inputs(&bindings, false), [0, 1]);
        // A single one at the start leaves the first seat to the keyboard.
        c.clear_players();
        assert_eq!(c.battle_inputs(&bindings, false), [0, 1]);

        // Y has no use, except where any button will do.
        c.update(vec![reading(0, buttons(0x8000))]);
        assert_eq!(c.battle_inputs(&bindings, false), [0, 0]);
        assert_eq!(c.battle_inputs(&bindings, true), [0, 1]);

        // A controller that leaves lets go of everything.
        c.update(Vec::new());
        assert!(pad(&c) == 0 && c.pad().is_none());
    }
    #[test]
    fn sticks_have_slack() {
        let bindings = Bindings::default();
        let mut c = Controllers::default();
        let mut push = |left| {
            let state = State {
                left,
                ..Default::default()
            };
            c.update(vec![reading(0, state)]);
            bindings.pad(Device::Gamepad, |s| c.is_down(Device::Gamepad, s))
        };
        // Diagonals, and a little slack before a direction ends.
        assert_eq!(push([-14000, 0]), 0);
        assert_eq!(push([-23000, -23000]), 0b0110_0000);
        assert_eq!(push([-14000, -11000]), 0b0100_0000);
        assert_eq!(push([0, i16::MIN]), 0b0010_0000);
        assert_eq!(push([0, i16::MAX]), 0b0001_0000);
    }
    #[test]
    fn all_buttons_keep_their_numbers() {
        let state = State {
            buttons: u16::MAX,
            triggers: [255; 2],
            ..Default::default()
        };
        let down = state.down(&[]);
        // All but the Xbox button, which the systems keep to themselves.
        for n in (0..15).filter(|&n| n != 5) {
            assert!(down.contains(&Source::Button(n)), "{n}");
        }
        assert!(down.contains(&Source::Axis(4, true)) && down.contains(&Source::Axis(5, true)));
        assert_eq!(down.len(), 16);
    }
}
