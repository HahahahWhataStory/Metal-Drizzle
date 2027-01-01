//! Game controllers, read through SDL 3. It knows XInput and DirectInput on
//! Windows, the systems' own interfaces on macOS and Linux, and talks directly
//! to controllers such as Steam's and Sony's.
//!
//! SDL is loaded when the game starts. Without it, only the keyboard works.
use crate::bindings::{Device, LABELS, Labels, Source, WAYS};
use libloading::Library;
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    path::PathBuf,
};

/// Frames between two searches for new controllers.
const SEARCH: u32 = 30;
/// An axis counts as pressed from the first value, until it is below the second.
const PRESS: i32 = 16000;
const RELEASE: i32 = 12000;
const GAMEPAD: u32 = 0x2000;
const GAMEPAD_BUTTONS: u8 = 26;
const GAMEPAD_AXES: u8 = 6;
/// The third of six unspecified buttons. Valve reports touch sensors from here.
const SENSORS: u8 = 22;
const VALVE: u16 = 0x28de;
const HORI: u16 = 0x0f0d;

macro_rules! sdl {
    ($(fn $name:ident($($argument:ty),*) $(-> $result:ty)?;)*) => {
        /// The functions in use, declared as in SDL's headers.
        #[allow(non_snake_case)]
        struct Sdl {
            $($name: unsafe extern "C" fn($($argument),*) $(-> $result)?,)*
            // The functions are valid for as long as this exists.
            _library: Library,
        }
        impl Sdl {
            fn load(library: Library) -> Result<Self, libloading::Error> {
                // SAFETY: the names and types match the headers of SDL 3.
                unsafe {
                    Ok(Self {
                        $($name: *library.get(concat!("SDL_", stringify!($name), "\0").as_bytes())?,)*
                        _library: library,
                    })
                }
            }
        }
    };
}
sdl! {
    fn SetHint(*const c_char, *const c_char) -> bool;
    fn InitSubSystem(u32) -> bool;
    fn QuitSubSystem(u32);
    fn GetError() -> *const c_char;
    fn free(*mut c_void);
    fn SetJoystickEventsEnabled(bool);
    fn SetGamepadEventsEnabled(bool);
    fn UpdateGamepads();
    fn GetJoysticks(*mut c_int) -> *mut u32;
    fn IsGamepad(u32) -> bool;
    fn OpenGamepad(u32) -> *mut c_void;
    fn CloseGamepad(*mut c_void);
    fn GetGamepadJoystick(*mut c_void) -> *mut c_void;
    fn GetGamepadButton(*mut c_void, c_int) -> bool;
    fn GetGamepadAxis(*mut c_void, c_int) -> i16;
    fn GetGamepadButtonLabel(*mut c_void, c_int) -> c_int;
    fn OpenJoystick(u32) -> *mut c_void;
    fn CloseJoystick(*mut c_void);
    fn JoystickConnected(*mut c_void) -> bool;
    fn GetJoystickName(*mut c_void) -> *const c_char;
    fn GetJoystickVendor(*mut c_void) -> u16;
    fn GetNumJoystickButtons(*mut c_void) -> c_int;
    fn GetNumJoystickAxes(*mut c_void) -> c_int;
    fn GetNumJoystickHats(*mut c_void) -> c_int;
    fn GetJoystickButton(*mut c_void, c_int) -> bool;
    fn GetJoystickAxis(*mut c_void, c_int) -> i16;
    fn GetJoystickAxisInitialState(*mut c_void, c_int, *mut i16) -> bool;
    fn GetJoystickHat(*mut c_void, c_int) -> u8;
}

impl Sdl {
    fn find() -> Result<Self, String> {
        let names: &[&str] = if cfg!(windows) {
            &["SDL3.dll"]
        } else if cfg!(target_os = "macos") {
            &[
                "libSDL3.0.dylib",
                "/opt/homebrew/lib/libSDL3.0.dylib",
                "/usr/local/lib/libSDL3.0.dylib",
                "/Library/Frameworks/SDL3.framework/SDL3",
            ]
        } else {
            &["libSDL3.so.0"]
        };
        // A copy next to the game goes first.
        let program = std::env::current_exe().unwrap_or_default();
        let beside = program.with_file_name(names[0]);
        let paths = [beside].into_iter().chain(names.iter().map(PathBuf::from));
        for path in paths {
            // SAFETY: loading SDL runs no code that depends on this program.
            if let Ok(library) = unsafe { Library::new(&path) } {
                return Self::load(library).map_err(|e| e.to_string());
            }
        }
        Err(format!("{} not found", names[0]))
    }
    fn text(&self, text: *const c_char) -> String {
        if text.is_null() {
            return String::new();
        }
        // SAFETY: SDL returns valid strings, and this copies them at once.
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}

/// What the menu says about a controller.
#[derive(Clone, PartialEq, Debug)]
pub struct Pad {
    pub device: Device,
    pub name: String,
    pub labels: Labels,
}
struct Controller {
    id: u32,
    pad: Pad,
    /// Null if the layout is unknown.
    gamepad: *mut c_void,
    joystick: *mut c_void,
    buttons: Vec<u8>,
    axes: u8,
    hats: u8,
    /// What is down.
    down: Vec<Source>,
}
impl Controller {
    fn open(sdl: &Sdl, id: u32) -> Option<Self> {
        // SAFETY: SDL checks the number, and both handles are checked before
        // use. They stay valid until `close`.
        unsafe {
            let known = (sdl.IsGamepad)(id);
            let gamepad = if known {
                (sdl.OpenGamepad)(id)
            } else {
                std::ptr::null_mut()
            };
            let joystick = match (known, gamepad.is_null()) {
                (true, true) => return None,
                (true, false) => (sdl.GetGamepadJoystick)(gamepad),
                (false, _) => (sdl.OpenJoystick)(id),
            };
            if joystick.is_null() {
                return None;
            }
            let count = |n: c_int| n.clamp(0, 255) as u8;
            let mut labels = LABELS;
            let (mut buttons, mut axes, mut hats) = ((0..GAMEPAD_BUTTONS).collect(), 6, 0);
            if known {
                for (i, label) in labels.iter_mut().enumerate() {
                    *label = match (sdl.GetGamepadButtonLabel)(gamepad, i as c_int) {
                        1 => "A",
                        2 => "B",
                        3 => "X",
                        4 => "Y",
                        5 => "CROSS",
                        6 => "CIRCLE",
                        7 => "SQUARE",
                        8 => "TRIANGLE",
                        _ => continue,
                    };
                }
                if matches!((sdl.GetJoystickVendor)(joystick), VALVE | HORI) {
                    // Holding the controller would already press these.
                    buttons = (0..SENSORS).collect();
                }
            } else {
                buttons = (0..count((sdl.GetNumJoystickButtons)(joystick))).collect();
                axes = count((sdl.GetNumJoystickAxes)(joystick));
                hats = count((sdl.GetNumJoystickHats)(joystick));
            }
            let device = if known {
                Device::Gamepad
            } else {
                Device::Joystick
            };
            Some(Self {
                id,
                pad: Pad {
                    device,
                    name: sdl.text((sdl.GetJoystickName)(joystick)),
                    labels,
                },
                gamepad,
                joystick,
                buttons,
                axes: if known { GAMEPAD_AXES } else { axes },
                hats,
                down: Vec::new(),
            })
        }
    }
    fn close(&self, sdl: &Sdl) {
        // SAFETY: the handles are open, and no one uses them afterwards.
        unsafe {
            if self.gamepad.is_null() {
                (sdl.CloseJoystick)(self.joystick);
            } else {
                (sdl.CloseGamepad)(self.gamepad);
            }
        }
    }
    /// How far an axis is from its rest.
    fn axis(&self, sdl: &Sdl, n: u8) -> i32 {
        // SAFETY: the handles are open.
        unsafe {
            if !self.gamepad.is_null() {
                return (sdl.GetGamepadAxis)(self.gamepad, n.into()).into();
            }
            let mut rest = 0;
            (sdl.GetJoystickAxisInitialState)(self.joystick, n.into(), &mut rest);
            // Triggers rest at one end. Sticks can start a little off center.
            let rest = if i32::from(rest).abs() > PRESS {
                i32::from(rest)
            } else {
                0
            };
            i32::from((sdl.GetJoystickAxis)(self.joystick, n.into())) - rest
        }
    }
    /// Update what is down, and return what was not down before.
    fn read(&mut self, sdl: &Sdl) -> Vec<Source> {
        let mut down = Vec::new();
        // SAFETY: the handles are open.
        unsafe {
            for &n in &self.buttons {
                let on = if self.gamepad.is_null() {
                    (sdl.GetJoystickButton)(self.joystick, n.into())
                } else {
                    (sdl.GetGamepadButton)(self.gamepad, n.into())
                };
                if on {
                    down.push(Source::Button(n));
                }
            }
            for n in 0..self.hats {
                let hat = (sdl.GetJoystickHat)(self.joystick, n.into());
                let on = WAYS.iter().enumerate().filter(|w| hat >> w.0 & 1 != 0);
                down.extend(on.map(|(_, w)| Source::Hat(n, w.0)));
            }
        }
        for n in 0..self.axes {
            let value = self.axis(sdl, n);
            let source = Source::Axis(n, value > 0);
            let held = self.down.contains(&source);
            if value.abs() > if held { RELEASE } else { PRESS } {
                down.push(source);
            }
        }
        let fresh = down.iter().copied().filter(|s| !self.down.contains(s));
        let fresh = fresh.collect();
        self.down = down;
        fresh
    }
}

pub struct Controllers {
    sdl: Sdl,
    open: Vec<Controller>,
    /// Those that cannot be opened.
    refused: Vec<u32>,
    wait: u32,
    /// The one used last.
    last: u32,
    players: [Option<u32>; 2],
}
impl Controllers {
    pub fn start() -> Result<Self, String> {
        let sdl = Sdl::find()?;
        // SAFETY: the strings are valid, and the calls are in SDL's order.
        unsafe {
            for (hint, value) in [
                // Leave Control+C in the terminal alone.
                (c"SDL_NO_SIGNAL_HANDLERS", c"1"),
                // SDL does not know the game's window.
                (c"SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", c"1"),
                // Both generations of the Steam Controller.
                (c"SDL_JOYSTICK_HIDAPI_STEAM", c"1"),
            ] {
                (sdl.SetHint)(hint.as_ptr(), value.as_ptr());
            }
            if !(sdl.InitSubSystem)(GAMEPAD) {
                return Err(sdl.text((sdl.GetError)()));
            }
            // Nothing reads the event queue.
            (sdl.SetJoystickEventsEnabled)(false);
            (sdl.SetGamepadEventsEnabled)(false);
        }
        Ok(Self {
            sdl,
            open: Vec::new(),
            refused: Vec::new(),
            wait: 0,
            last: 0,
            players: [None; 2],
        })
    }
    /// Read all controllers. Returns what was just pressed.
    pub fn poll(&mut self) -> Vec<(Device, Source)> {
        let sdl = &self.sdl;
        // SAFETY: SDL is running.
        unsafe { (sdl.UpdateGamepads)() };
        self.open.retain(|c| {
            // SAFETY: the handle is open.
            let connected = unsafe { (sdl.JoystickConnected)(c.joystick) };
            if !connected {
                c.close(sdl);
            }
            connected
        });
        if self.wait == 0 {
            self.wait = SEARCH;
            self.search();
        }
        self.wait -= 1;
        let mut pressed = Vec::new();
        for c in &mut self.open {
            let fresh = c.read(&self.sdl);
            if !fresh.is_empty() {
                self.last = c.id;
            }
            pressed.extend(fresh.into_iter().map(|s| (c.pad.device, s)));
        }
        pressed
    }
    fn search(&mut self) {
        let mut count = 0;
        // SAFETY: SDL returns null or a list of that length, which it gives away.
        let ids = unsafe {
            let list = (self.sdl.GetJoysticks)(&mut count);
            if list.is_null() {
                return;
            }
            let ids = std::slice::from_raw_parts(list, count.max(0) as usize).to_vec();
            (self.sdl.free)(list.cast());
            ids
        };
        for id in ids {
            if self.open.iter().any(|c| c.id == id) || self.refused.contains(&id) {
                continue;
            }
            match Controller::open(&self.sdl, id) {
                Some(controller) => self.open.push(controller),
                None => self.refused.push(id),
            }
        }
    }
    pub fn clear_players(&mut self) {
        self.players = [None; 2];
    }

    /// Keep a controller in its slot when the other disconnects. With one
    /// controller at match start, the keyboard takes the first seat.
    pub fn battle_inputs(&mut self, bindings: &crate::bindings::Bindings) -> [u8; 2] {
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
            self.open
                .iter()
                .find(|c| Some(c.id) == id)
                .map_or(0, |c| bindings.pad(c.pad.device, |s| c.down.contains(&s)))
        })
    }
    pub fn is_down(&self, device: Device, source: Source) -> bool {
        let mut same = self.open.iter().filter(|c| c.pad.device == device);
        same.any(|c| c.down.contains(&source))
    }
    /// The controller used last, or else any.
    pub fn pad(&self) -> Option<&Pad> {
        let last = self.open.iter().find(|c| c.id == self.last);
        last.or(self.open.first()).map(|c| &c.pad)
    }
}
impl Drop for Controllers {
    /// Gives controllers back in their normal state. Steam's act as a mouse and
    /// a keyboard again.
    fn drop(&mut self) {
        for c in &self.open {
            c.close(&self.sdl);
        }
        // SAFETY: everything is closed.
        unsafe { (self.sdl.QuitSubSystem)(GAMEPAD) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::{Bindings, Way};

    /// `SDL_VirtualJoystickDesc`
    #[repr(C)]
    struct Virtual {
        version: u32,
        kind: u16,
        padding: u16,
        vendor: u16,
        product: u16,
        axes: u16,
        buttons: u16,
        balls: u16,
        hats: u16,
        touchpads: u16,
        sensors: u16,
        padding2: [u16; 2],
        button_mask: u32,
        axis_mask: u32,
        name: *const c_char,
        pointers: [usize; 11],
    }
    type Set<T> = unsafe extern "C" fn(*mut c_void, c_int, T) -> bool;

    fn plug_in(c: &Controllers, known: bool, vendor: u16, product: u16) -> u32 {
        let description = Virtual {
            version: size_of::<Virtual>() as u32,
            kind: known.into(),
            padding: 0,
            vendor,
            product,
            axes: 6,
            buttons: 26,
            balls: 0,
            hats: u16::from(!known),
            touchpads: 0,
            sensors: 0,
            padding2: [0; 2],
            button_mask: if known { (1 << 26) - 1 } else { 0 },
            axis_mask: if known { 63 } else { 0 },
            name: c"Test".as_ptr(),
            pointers: [0; 11],
        };
        assert_eq!(size_of::<Virtual>(), 136);
        let library = &c.sdl._library;
        let id = unsafe {
            let attach = library.get(b"SDL_AttachVirtualJoystick\0").unwrap();
            let attach: libloading::Symbol<unsafe extern "C" fn(*const Virtual) -> u32> = attach;
            attach(&description)
        };
        assert_ne!(id, 0, "{}", c.sdl.text(unsafe { (c.sdl.GetError)() }));
        id
    }
    fn set<T>(c: &Controllers, id: u32, what: &str, n: c_int, value: T) {
        let joystick = c.open.iter().find(|o| o.id == id).unwrap().joystick;
        unsafe {
            let name = format!("SDL_SetJoystickVirtual{what}\0");
            let set: libloading::Symbol<Set<T>> = c.sdl._library.get(name.as_bytes()).unwrap();
            assert!(set(joystick, n, value));
        }
    }
    /// One test, as SDL exists once per program.
    #[test]
    #[ignore = "requires SDL 3"]
    fn controllers_come_and_go() {
        let mut c = Controllers::start().unwrap();
        c.poll();
        let first = c.open.len();
        let bindings = Bindings::default();
        let search = |c: &mut Controllers| {
            for _ in 0..=SEARCH {
                c.poll();
            }
        };
        let pad = |c: &Controllers, device| bindings.pad(device, |s| c.is_down(device, s));

        let gamepad = plug_in(&c, true, 0x54c, 0xce6);
        let steam = plug_in(&c, true, VALVE, 0x1302);
        let stick = plug_in(&c, false, 0x1234, 0x5678);
        search(&mut c);
        assert_eq!(c.open.len(), first + 3);
        let device = |id| c.open.iter().find(|o| o.id == id).unwrap().pad.device;
        assert_eq!(device(gamepad), Device::Gamepad);
        assert_eq!(device(steam), Device::Gamepad);
        assert_eq!(device(stick), Device::Joystick);

        set(&c, gamepad, "Button", 0, true);
        assert_eq!(c.poll(), [(Device::Gamepad, Source::Button(0))]);
        assert_eq!(c.poll(), [], "only once");
        assert_eq!(c.last, gamepad);
        assert_eq!(pad(&c, Device::Gamepad), 1);
        if first == 0 {
            set(&c, steam, "Button", 0, true);
            c.poll();
            assert_eq!(c.battle_inputs(&bindings), [1, 1]);
            set(&c, steam, "Button", 0, false);
            c.poll();
            assert_eq!(c.battle_inputs(&bindings), [1, 0]);
        }
        // Diagonals, and a little slack before a direction ends.
        set(&c, gamepad, "Axis", 0, -23000i16);
        set(&c, gamepad, "Axis", 1, 23000i16);
        assert_eq!(c.poll().len(), 2);
        assert_eq!(pad(&c, Device::Gamepad), 0b0110_0001);
        set(&c, gamepad, "Axis", 0, -14000i16);
        set(&c, gamepad, "Axis", 1, 11000i16);
        c.poll();
        assert_eq!(pad(&c, Device::Gamepad), 0b0100_0001);

        // Touching the grips of a Steam Controller presses nothing. Paddles do.
        set(&c, steam, "Button", 25, true);
        set(&c, steam, "Button", 22, true);
        assert_eq!(c.poll(), []);
        set(&c, steam, "Button", 16, true);
        assert_eq!(c.poll(), [(Device::Gamepad, Source::Button(16))]);

        set(&c, stick, "Hat", 0, 1u8 | 2);
        set(&c, stick, "Button", 1, true);
        let pressed = c.poll();
        for source in [
            Source::Hat(0, Way::Up),
            Source::Hat(0, Way::Right),
            Source::Button(1),
        ] {
            assert!(pressed.contains(&(Device::Joystick, source)));
        }
        assert_eq!(pad(&c, Device::Joystick), 0b1001_0010);

        // A controller that leaves lets go of everything.
        unsafe {
            let name = b"SDL_DetachVirtualJoystick\0";
            let detach: libloading::Symbol<unsafe extern "C" fn(u32) -> bool> =
                c.sdl._library.get(name).unwrap();
            assert!(detach(stick) && detach(gamepad));
        }
        c.poll();
        assert_eq!(c.open.len(), first + 1);
        assert_eq!(pad(&c, Device::Joystick), 0);
        assert_eq!(pad(&c, Device::Gamepad), 0);
    }
}
