//! Which keys and controller buttons do what, and their names in the menu and
//! in the settings file.
use serde_json::{Map, Value};
use winit::keyboard::KeyCode;

/// The first eight are in the order of the NES controller's bits.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Control {
    A,
    B,
    Select,
    Start,
    Up,
    Down,
    Left,
    Right,
    /// Opens the port menu. The keyboard always uses F2 for this.
    Menu,
}
use Control::{A, B, Down, Left, Menu, Right, Select, Start, Up};
pub const CONTROLS: [(Control, &str); 9] = [
    (A, "a"),
    (B, "b"),
    (Select, "select"),
    (Start, "start"),
    (Up, "up"),
    (Down, "down"),
    (Left, "left"),
    (Right, "right"),
    (Menu, "menu"),
];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Device {
    Keyboard,
    /// A controller with a known layout.
    #[default]
    Gamepad,
    /// Any other. Its buttons only have numbers.
    Joystick,
}
const DEVICES: [(Device, &str); 3] = [
    (Device::Keyboard, "keyboard"),
    (Device::Gamepad, "gamepad"),
    (Device::Joystick, "joystick"),
];

/// Something to press.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Key(KeyCode),
    /// Numbered as in SDL, which the first settings files came from.
    Button(u8),
    /// One direction of an axis. Down and right are positive.
    Axis(u8, bool),
    Hat(u8, Way),
}
use Source::{Axis, Button, Hat, Key};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Up,
    Right,
    Down,
    Left,
}
pub const WAYS: [(Way, &str); 4] = [
    (Way::Up, "up"),
    (Way::Right, "right"),
    (Way::Down, "down"),
    (Way::Left, "left"),
];

/// Names of the bottom, right, left and top button, which differ by brand.
pub type Labels = [&'static str; 4];
pub const LABELS: Labels = ["A", "B", "X", "Y"];
const BUTTONS: [&str; 22] = [
    "BACK",
    "GUIDE",
    "START",
    "LS CLICK",
    "RS CLICK",
    "LB",
    "RB",
    "DPAD UP",
    "DPAD DOWN",
    "DPAD LEFT",
    "DPAD RIGHT",
    "MISC 1",
    "R PADDLE 1",
    "L PADDLE 1",
    "R PADDLE 2",
    "L PADDLE 2",
    "TOUCHPAD",
    "MISC 2",
    "MISC 3",
    "MISC 4",
    "MISC 5",
    "MISC 6",
];
/// The negative and the positive direction of each axis.
const AXES: [[&str; 2]; 6] = [
    ["LS LEFT", "LS RIGHT"],
    ["LS UP", "LS DOWN"],
    ["RS LEFT", "RS RIGHT"],
    ["RS UP", "RS DOWN"],
    ["LT", "LT"],
    ["RT", "RT"],
];

impl Source {
    /// The name in the menu.
    pub fn label(self, device: Device, labels: &Labels) -> String {
        let known = match self {
            Key(key) => return key_label(key),
            Button(n) if device == Device::Gamepad => labels
                .iter()
                .chain(&BUTTONS)
                .nth(n.into())
                .map(|l| l.to_string()),
            Axis(n, positive) if device == Device::Gamepad => AXES
                .get(usize::from(n))
                .map(|a| a[usize::from(positive)].to_string()),
            _ => None,
        };
        known.unwrap_or_else(|| match self {
            Key(key) => key_label(key),
            Button(n) => format!("BUTTON {}", u32::from(n) + 1),
            Axis(n, positive) => {
                let end = if positive { "HIGH" } else { "LOW" };
                format!("AXIS {} {end}", u32::from(n) + 1)
            }
            Hat(n, way) => format!("HAT {} {}", u32::from(n) + 1, way_name(way).to_uppercase()),
        })
    }
    /// The name in the settings file.
    fn write(self) -> Value {
        match self {
            Key(key) => serde_json::to_value(key).unwrap_or_default(),
            Button(n) => format!("button {n}").into(),
            Axis(n, positive) => format!("axis {n} {}", if positive { "+" } else { "-" }).into(),
            Hat(n, way) => format!("hat {n} {}", way_name(way)).into(),
        }
    }
    fn read(value: &Value, device: Device) -> Option<Self> {
        if device == Device::Keyboard {
            let key = serde_json::from_value(value.clone()).ok()?;
            return bindable(key).then_some(Key(key));
        }
        let words: Vec<&str> = value.as_str()?.split(' ').collect();
        match words[..] {
            ["button", n] => Some(Button(n.parse().ok()?)),
            ["axis", n, sign @ ("+" | "-")] => Some(Axis(n.parse().ok()?, sign == "+")),
            ["hat", n, name] => {
                let way = WAYS.iter().find(|w| w.1 == name)?.0;
                Some(Hat(n.parse().ok()?, way))
            }
            _ => None,
        }
    }
}
fn way_name(way: Way) -> &'static str {
    WAYS[way as usize].1
}
/// Escape and F2 always belong to the menu, so that it stays within reach.
pub fn bindable(key: KeyCode) -> bool {
    !matches!(key, KeyCode::Escape | KeyCode::F2)
}
fn key_label(key: KeyCode) -> String {
    let name = format!("{key:?}");
    // Sides and arrows read better in front.
    for (prefix, suffix) in [("Key", ""), ("Digit", ""), ("Arrow", " ARROW")] {
        if let Some(rest) = name.strip_prefix(prefix) {
            return rest.to_uppercase() + suffix;
        }
    }
    for (suffix, prefix) in [("Left", "LEFT "), ("Right", "RIGHT ")] {
        if let Some(rest) = name.strip_suffix(suffix) {
            return prefix.to_string() + &rest.to_uppercase();
        }
    }
    let mut label = String::new();
    for c in name.chars() {
        if c.is_uppercase() && label.ends_with(|c: char| c.is_ascii_uppercase()) && label.len() > 1
        {
            label.push(' ');
        }
        label.push(c.to_ascii_uppercase());
    }
    label
}

type Set = [Vec<Source>; CONTROLS.len()];
#[derive(Clone, PartialEq, Debug)]
pub struct Bindings([Set; DEVICES.len()]);

impl Default for Bindings {
    fn default() -> Self {
        Self(DEVICES.map(|(device, _)| defaults(device)))
    }
}
fn defaults(device: Device) -> Set {
    CONTROLS.map(|(control, _)| {
        let hat = |way, axis, positive| vec![Hat(0, way), Axis(axis, positive)];
        match (device, control) {
            (Device::Keyboard, A) => vec![Key(KeyCode::KeyX)],
            (Device::Keyboard, B) => vec![Key(KeyCode::KeyZ)],
            (Device::Keyboard, Select) => vec![Key(KeyCode::ShiftRight)],
            (Device::Keyboard, Start) => vec![Key(KeyCode::Enter)],
            (Device::Keyboard, Up) => vec![Key(KeyCode::ArrowUp)],
            (Device::Keyboard, Down) => vec![Key(KeyCode::ArrowDown)],
            (Device::Keyboard, Left) => vec![Key(KeyCode::ArrowLeft)],
            (Device::Keyboard, Right) => vec![Key(KeyCode::ArrowRight)],
            (Device::Keyboard, Menu) => vec![],
            // Jump at the bottom and fire on the left, where a thumb reaches both.
            (Device::Gamepad, A) => vec![Button(0)],
            (Device::Gamepad, B) => vec![Button(2)],
            (Device::Gamepad, Select) => vec![Button(4)],
            (Device::Gamepad, Start) => vec![Button(6)],
            (Device::Gamepad, Up) => vec![Button(11), Axis(1, false)],
            (Device::Gamepad, Down) => vec![Button(12), Axis(1, true)],
            (Device::Gamepad, Left) => vec![Button(13), Axis(0, false)],
            (Device::Gamepad, Right) => vec![Button(14), Axis(0, true)],
            (Device::Gamepad, Menu) => vec![Button(9)],
            (Device::Joystick, A) => vec![Button(0)],
            (Device::Joystick, B) => vec![Button(1)],
            (Device::Joystick, Select) => vec![Button(2)],
            (Device::Joystick, Start) => vec![Button(3)],
            (Device::Joystick, Up) => hat(Way::Up, 1, false),
            (Device::Joystick, Down) => hat(Way::Down, 1, true),
            (Device::Joystick, Left) => hat(Way::Left, 0, false),
            (Device::Joystick, Right) => hat(Way::Right, 0, true),
            (Device::Joystick, Menu) => vec![Button(4)],
        }
    })
}

impl Bindings {
    pub fn of(&self, device: Device, control: Control) -> &[Source] {
        &self.0[device as usize][control as usize]
    }
    /// What something does in the game.
    pub fn control(&self, device: Device, source: Source) -> Option<Control> {
        let is_it = |c: &&(Control, _)| self.of(device, c.0).contains(&source);
        CONTROLS.iter().find(is_it).map(|c| c.0)
    }
    /// The NES controller's buttons, given what is down.
    pub fn pad(&self, device: Device, down: impl Fn(Source) -> bool) -> u8 {
        let set = &self.0[device as usize];
        (0..8).fold(0, |pad, i| {
            pad | u8::from(set[i].iter().any(|&s| down(s))) << i
        })
    }
    /// Use something for a control, next to or instead of what it already has.
    /// It stops doing anything else.
    pub fn bind(&mut self, device: Device, control: Control, source: Source, add: bool) {
        let set = &mut self.0[device as usize];
        for sources in &mut *set {
            sources.retain(|&s| s != source);
        }
        let sources = &mut set[control as usize];
        if !add {
            sources.clear();
        }
        sources.push(source);
    }
    pub fn clear(&mut self, device: Device, control: Control) {
        self.0[device as usize][control as usize].clear();
    }
    pub fn reset(&mut self, device: Device) {
        self.0[device as usize] = defaults(device);
    }

    pub fn write(&self) -> Value {
        let sets = DEVICES.iter().map(|&(device, name)| {
            let controls = CONTROLS
                .iter()
                .filter(|c| (device, c.0) != (Device::Keyboard, Menu));
            let set = controls.map(|&(control, name)| {
                let sources = self.of(device, control).iter().map(|s| s.write());
                (name.to_string(), sources.collect())
            });
            (name.to_string(), Value::Object(set.collect()))
        });
        Value::Object(sets.collect::<Map<_, _>>())
    }
    /// A control that is missing or makes no sense keeps its default.
    pub fn read(file: &Value) -> Self {
        let mut bindings = Self::default();
        for (device, name) in DEVICES {
            for (control, label) in CONTROLS {
                if (device, control) == (Device::Keyboard, Menu) {
                    continue;
                }
                let Some(list) = file[name][label].as_array() else {
                    continue;
                };
                let known: Vec<_> = list
                    .iter()
                    .filter_map(|s| Source::read(s, device))
                    .collect();
                if list.is_empty() || !known.is_empty() {
                    bindings.0[device as usize][control as usize] = known;
                }
            }
        }
        bindings
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const KEYBOARD: Device = Device::Keyboard;
    const GAMEPAD: Device = Device::Gamepad;

    #[test]
    fn a_button_does_one_thing() {
        let mut b = Bindings::default();
        b.bind(GAMEPAD, B, Button(0), false);
        assert_eq!(b.of(GAMEPAD, A), []);
        assert_eq!(b.of(GAMEPAD, B), [Button(0)]);
        b.bind(GAMEPAD, B, Axis(5, true), true);
        b.bind(GAMEPAD, B, Button(0), true);
        assert_eq!(b.of(GAMEPAD, B), [Axis(5, true), Button(0)]);
        assert_eq!(b.control(GAMEPAD, Button(0)), Some(B));
        assert_eq!(b.pad(GAMEPAD, |s| s == Axis(5, true)), 2);
        // Devices are separate.
        assert_eq!(b.of(Device::Joystick, A), [Button(0)]);
        b.clear(GAMEPAD, B);
        assert_eq!(b.pad(GAMEPAD, |_| true), 0b1111_1100);
        b.reset(GAMEPAD);
        assert_eq!(b, Bindings::default());
    }
    #[test]
    fn bindings_survive_the_settings_file() {
        let mut b = Bindings::default();
        assert_eq!(Bindings::read(&b.write()), b);
        b.bind(KEYBOARD, Up, Key(KeyCode::KeyW), true);
        b.bind(Device::Joystick, Menu, Hat(1, Way::Left), false);
        b.bind(GAMEPAD, A, Axis(4, true), false);
        b.clear(GAMEPAD, Select);
        assert_eq!(Bindings::read(&b.write()), b);
        // Mistakes only affect the control they belong to.
        let file = json!({"gamepad": {"a": ["button x"], "b": 3, "start": ["button 7", "?"]},
            "keyboard": {"a": ["Escape"], "b": ["KeyQ"]}, "joystick": []});
        let read = Bindings::read(&file);
        let mut expected = Bindings::default();
        expected.bind(GAMEPAD, Start, Button(7), false);
        expected.bind(KEYBOARD, B, Key(KeyCode::KeyQ), false);
        assert_eq!(read, expected);
        assert_eq!(Bindings::read(&Value::Null), Bindings::default());
    }
    #[test]
    fn names_are_short_and_have_glyphs() {
        let shown = |source: Source, device| source.label(device, &LABELS);
        assert_eq!(shown(Key(KeyCode::ArrowUp), KEYBOARD), "UP ARROW");
        assert_eq!(shown(Key(KeyCode::ShiftRight), KEYBOARD), "RIGHT SHIFT");
        assert_eq!(shown(Key(KeyCode::Digit1), KEYBOARD), "1");
        assert_eq!(shown(Key(KeyCode::PageDown), KEYBOARD), "PAGE DOWN");
        assert_eq!(shown(Key(KeyCode::F12), KEYBOARD), "F12");
        assert_eq!(shown(Button(3), GAMEPAD), "Y");
        assert_eq!(shown(Button(14), GAMEPAD), "DPAD RIGHT");
        assert_eq!(shown(Axis(5, true), GAMEPAD), "RT");
        assert_eq!(shown(Button(3), Device::Joystick), "BUTTON 4");
        let sources = (0..=255).flat_map(|n| [Button(n), Axis(n, false), Hat(n, Way::Right)]);
        for source in sources {
            for device in [GAMEPAD, Device::Joystick] {
                let label = shown(source, device);
                let glyph = |c| c == b' ' || crate::video::GLYPHS.contains(&c);
                assert!(label.len() <= 13 && label.bytes().all(glyph), "{label}");
            }
        }
    }
}
