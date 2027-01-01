//! Controllers on Windows: Xbox pads through XInput, the DualSense and the Steam
//! Controller of 2026 directly, and any other pad through DirectInput. A thread
//! of its own looks for the others, as that can take longer than a frame.
use super::{LABELS, Pad, Reading, State};
use std::fs::File;
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::{BOOL, GUID, Interface, PCWSTR, Result};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

const TICK: Duration = Duration::from_millis(4);
const SCAN: Duration = Duration::from_secs(1);
/// XInput knows four controllers. The others are numbered after them.
const SLOTS: u32 = 4;

fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Backend {
    /// Which slots of XInput are in use. Asking for an empty one is slow.
    slots: [bool; SLOTS as usize],
    scan: Option<Instant>,
    others: Arc<Mutex<Vec<Reading>>>,
    /// Counts the times that the game asked.
    asked: Arc<AtomicU32>,
}
impl Backend {
    /// DirectInput wants a window of this process.
    pub fn start(window: &winit::window::Window) -> std::result::Result<Self, String> {
        let handle = window.window_handle().map_err(|e| e.to_string())?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return Err("unknown kind of window".into());
        };
        let window = handle.hwnd.get();
        let backend = Self {
            slots: [false; SLOTS as usize],
            scan: None,
            others: Default::default(),
            asked: Default::default(),
        };
        let (others, asked) = (backend.others.clone(), backend.asked.clone());
        let thread = std::thread::Builder::new().name("gamepads".into());
        thread
            .spawn(move || run(HWND(window as _), &others, &asked))
            .map_err(|e| e.to_string())?;
        Ok(backend)
    }
    /// A Steam Controller stays a mouse and keyboard while no one plays.
    pub fn read(&mut self, playing: bool) -> Vec<Reading> {
        if playing {
            self.asked.fetch_add(1, Relaxed);
        }
        let scan = self.scan.is_none_or(|t| t.elapsed() >= SCAN);
        if scan {
            self.scan = Some(Instant::now());
        }
        let mut found = Vec::new();
        for (slot, used) in (0..).zip(&mut self.slots) {
            if !scan && !*used {
                continue;
            }
            let state = xinput(slot);
            *used = state.is_some();
            found.extend(state.map(|state| Reading {
                id: slot,
                pad: Pad::new("Xbox Controller", LABELS),
                state,
            }));
        }
        found.extend(lock(&self.others).iter().cloned());
        found
    }
}

fn xinput(slot: u32) -> Option<State> {
    /// `XINPUT_STATE`
    #[repr(C)]
    #[derive(Default)]
    struct Packet {
        number: u32,
        buttons: u16,
        triggers: [u8; 2],
        left: [i16; 2],
        right: [i16; 2],
    }
    #[link(name = "Xinput9_1_0")]
    unsafe extern "system" {
        fn XInputGetState(index: u32, state: *mut Packet) -> u32;
    }
    let mut packet = Packet::default();
    // SAFETY: the record has the layout of XINPUT_STATE and is writable.
    (unsafe { XInputGetState(slot, &mut packet) } == 0).then_some(State {
        buttons: packet.buttons,
        triggers: packet.triggers,
        left: packet.left,
        right: packet.right,
    })
}

struct Device {
    id: u32,
    /// In lower case.
    path: String,
    pad: Pad,
    source: Source,
    /// Whether there ever was a controller.
    seen: bool,
}
/// What a thread of its own reads from a controller.
#[derive(Clone, Copy)]
enum Link {
    /// The device cannot be read any more.
    Gone,
    /// A wireless receiver may have no controller.
    Empty,
    Held(State),
}
enum Source {
    Native(Arc<Mutex<Link>>),
    DirectInput {
        device: IDirectInputDevice8W,
        /// Whether each stick has been at rest. Until then its position may be
        /// no more than a default, or it is no stick but a throttle.
        centred: [bool; 2],
    },
}
impl Source {
    fn read(&mut self) -> Link {
        match self {
            Self::Native(shared) => *lock(shared),
            Self::DirectInput { device, centred } => {
                let state = poll(device).or_else(|_| {
                    // SAFETY: the device has its data format.
                    unsafe { device.Acquire() }?;
                    poll(device)
                });
                let Ok(mut state) = state else {
                    return Link::Gone;
                };
                for (stick, centred) in [&mut state.left, &mut state.right].into_iter().zip(centred)
                {
                    *centred |= stick.iter().all(|v| v.abs() < 8000);
                    if !*centred {
                        *stick = [0; 2]
                    }
                }
                Link::Held(state.convert())
            }
        }
    }
}

/// Ends when the game no longer listens.
fn run(window: HWND, out: &Arc<Mutex<Vec<Reading>>>, asked: &Arc<AtomicU32>) {
    let input = direct_input()
        .inspect_err(|e| eprintln!("DirectInput: {e}"))
        .ok();
    let mut devices: Vec<Device> = Vec::new();
    let mut next = SLOTS;
    let mut attached = Vec::new();
    let mut checked: Option<Instant> = None;
    // Look twice after each change, as a new device may not be ready at once.
    let mut looks = 2;
    while Arc::strong_count(out) > 1 {
        if checked.is_none_or(|t| t.elapsed() >= SCAN) {
            checked = Some(Instant::now());
            let now = paths();
            if now != attached {
                attached = now;
                looks = 2
            }
            if looks > 0 {
                looks -= 1;
                find_native(&attached, asked, &mut devices);
                if let Some(input) = &input {
                    find(input, window, &mut devices)
                }
                for device in devices.iter_mut().filter(|d| d.id == 0) {
                    device.id = next;
                    next += 1
                }
            }
        }
        let mut found = Vec::new();
        devices.retain_mut(|device| match device.source.read() {
            Link::Held(state) => {
                device.seen = true;
                found.push(Reading {
                    id: device.id,
                    pad: device.pad.clone(),
                    state,
                });
                true
            }
            Link::Empty => true,
            Link::Gone => {
                // Do not try forever what never worked.
                if device.seen {
                    looks = 2
                }
                false
            }
        });
        *lock(out) = found;
        std::thread::sleep(TICK)
    }
}

fn direct_input() -> Result<IDirectInput8W> {
    let mut input: Option<IDirectInput8W> = None;
    // SAFETY: the pointer receives the interface which the identifier names.
    unsafe {
        DirectInput8Create(
            GetModuleHandleW(None)?.into(),
            DIRECTINPUT_VERSION,
            &IDirectInput8W::IID,
            &mut input as *mut _ as _,
            None,
        )?
    };
    Ok(input.expect("DirectInput8Create succeeded"))
}

/// Paths of all HID devices, in lower case. Quick, unlike EnumDevices.
fn paths() -> Vec<String> {
    const HID: GUID = GUID::from_u128(0x4d1e55b2_f16f_11cf_88cb_001111000030);
    const PRESENT: CM_GET_DEVICE_INTERFACE_LIST_FLAGS = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    let mut size = 0;
    // SAFETY: both calls only write to what they are given.
    let list = unsafe {
        if CM_Get_Device_Interface_List_SizeW(&mut size, &HID, PCWSTR::null(), PRESENT)
            != CR_SUCCESS
        {
            return Vec::new();
        }
        let mut list = vec![0; size as usize];
        // It fails if a device came in between. The next look will do.
        if CM_Get_Device_Interface_ListW(&HID, PCWSTR::null(), &mut list, PRESENT) != CR_SUCCESS {
            list.clear()
        }
        list
    };
    list.split(|&c| c == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf16_lossy(path).to_ascii_lowercase())
        .collect()
}

fn find(input: &IDirectInput8W, window: HWND, devices: &mut Vec<Device>) {
    unsafe extern "system" fn add(
        found: *mut DIDEVICEINSTANCEW,
        list: *mut std::ffi::c_void,
    ) -> BOOL {
        // SAFETY: DirectInput passes a valid record, and the list given below.
        unsafe { (*list.cast::<Vec<DIDEVICEINSTANCEW>>()).push(*found) };
        true.into()
    }
    let mut found: Vec<DIDEVICEINSTANCEW> = Vec::new();
    // SAFETY: the callback only runs during the call, while the list exists.
    let result = unsafe {
        input.EnumDevices(
            DI8DEVCLASS_GAMECTRL,
            Some(add),
            &mut found as *mut _ as _,
            DIEDFL_ATTACHEDONLY,
        )
    };
    if let Err(e) = result {
        eprintln!("DirectInput: {e}")
    }
    for d in found {
        // Wheels, pedals and the like rest in positions that would hold a
        // direction. Many simple pads call themselves joysticks.
        let kind = d.dwDevType & 0xff;
        if [
            DI8DEVTYPE_GAMEPAD,
            DI8DEVTYPE_JOYSTICK,
            DI8DEVTYPE_1STPERSON,
        ]
        .contains(&kind)
            && let Ok(Some(device)) = open(input, window, &d, devices)
        {
            devices.push(device)
        }
    }
}

/// Properties are numbers in place of pointers, as with MAKEDIPROP.
const RANGE: *const GUID = 4 as _;
const GUID_AND_PATH: *const GUID = 12 as _;

fn header<T>() -> DIPROPHEADER {
    DIPROPHEADER {
        dwSize: size_of::<T>() as u32,
        dwHeaderSize: size_of::<DIPROPHEADER>() as u32,
        dwObj: 0,
        dwHow: DIPH_DEVICE,
    }
}

/// None for a controller that XInput reads, or that is open already.
fn open(
    input: &IDirectInput8W,
    window: HWND,
    d: &DIDEVICEINSTANCEW,
    devices: &[Device],
) -> Result<Option<Device>> {
    let mut device = None;
    // SAFETY: the identifier comes from EnumDevices.
    unsafe { input.CreateDevice(&d.guidInstance, &mut device, None)? };
    let device: IDirectInputDevice8W = device.expect("CreateDevice succeeded");
    let mut place = DIPROPGUIDANDPATH {
        diph: header::<DIPROPGUIDANDPATH>(),
        guidClass: GUID::zeroed(),
        wszPath: [0; 260],
    };
    // SAFETY: the header gives the size of the whole record.
    unsafe { device.GetProperty(GUID_AND_PATH, &mut place as *mut _ as _)? };
    let end = place.wszPath.iter().position(|&c| c == 0).unwrap_or(260);
    let path = String::from_utf16_lossy(&place.wszPath[..end]).to_ascii_lowercase();
    if path.contains("ig_") || devices.iter().any(|p| p.path == path) {
        return Ok(None);
    }
    let end = d.tszProductName.iter().position(|&c| c == 0);
    let name = &d.tszProductName[..end.unwrap_or(260)];
    let name = String::from_utf16_lossy(name);
    let mut objects = Joystick::objects();
    let mut format = DIDATAFORMAT {
        dwSize: size_of::<DIDATAFORMAT>() as u32,
        dwObjSize: size_of::<DIOBJECTDATAFORMAT>() as u32,
        dwFlags: DIDF_ABSAXIS,
        dwDataSize: size_of::<Joystick>() as u32,
        dwNumObjs: objects.len() as u32,
        rgodf: objects.as_mut_ptr(),
    };
    let mut range = DIPROPRANGE {
        diph: header::<DIPROPRANGE>(),
        lMin: -32768,
        lMax: 32767,
    };
    // SAFETY: the format describes Joystick and is copied during the call. The
    // header gives the size of the range. The window is open.
    unsafe {
        device.SetDataFormat(&mut format)?;
        device.SetCooperativeLevel(window, DISCL_BACKGROUND | DISCL_NONEXCLUSIVE)?;
        // A pad without axes has no range.
        let _ = device.SetProperty(RANGE, &mut range as *mut _ as _);
        device.Acquire()?;
    }
    Ok(Some(Device {
        id: 0,
        path,
        pad: Pad::new(name, LABELS),
        source: Source::DirectInput {
            device,
            centred: [false; 2],
        },
        seen: false,
    }))
}

/// What DirectInput fills in, as told by objects().
#[repr(C)]
#[derive(Default)]
struct Joystick {
    left: [i32; 2],
    right: [i32; 2],
    hat: u32,
    buttons: [u8; 12],
}
impl Joystick {
    /// Parts that a pad lacks stay 0.
    fn objects() -> [DIOBJECTDATAFORMAT; 17] {
        const OPTIONAL: u32 = 0x8000_0000;
        std::array::from_fn(|i| {
            let (pguid, offset, kind): (*const GUID, _, _) = match i {
                0 => (&GUID_XAxis, std::mem::offset_of!(Self, left), DIDFT_AXIS),
                1 => (
                    &GUID_YAxis,
                    std::mem::offset_of!(Self, left) + 4,
                    DIDFT_AXIS,
                ),
                // Where most pads have their right stick.
                2 => (&GUID_ZAxis, std::mem::offset_of!(Self, right), DIDFT_AXIS),
                3 => (
                    &GUID_RzAxis,
                    std::mem::offset_of!(Self, right) + 4,
                    DIDFT_AXIS,
                ),
                4 => (&GUID_POV, std::mem::offset_of!(Self, hat), DIDFT_POV),
                _ => (
                    std::ptr::null(),
                    std::mem::offset_of!(Self, buttons) + i - 5,
                    DIDFT_BUTTON,
                ),
            };
            DIOBJECTDATAFORMAT {
                pguid,
                dwOfs: offset as u32,
                dwType: kind | DIDFT_ANYINSTANCE | OPTIONAL,
                dwFlags: 0,
            }
        })
    }
    /// Most pads number their buttons like this. For others there is the
    /// bindings menu: each of the twelve has a name to bind.
    fn convert(&self) -> State {
        const ORDER: [u16; 12] = [
            0x4000, 0x1000, 0x2000, 0x8000, // X A B Y
            0x100, 0x200, 0, 0, // LB RB, and the triggers below
            0x20, 0x10, 0x40, 0x80, // Back, Start and the sticks
        ];
        let down = |i: usize| self.buttons[i] & 0x80 != 0;
        let mut buttons = 0;
        for (i, bit) in ORDER.into_iter().enumerate() {
            if down(i) {
                buttons |= bit
            }
        }
        // Hundredths of a degree, clockwise from the top.
        if self.hat & 0xffff != 0xffff {
            buttons |= hat((self.hat + 2250) / 4500 % 8)
        }
        let axis = |v: i32| v.clamp(-32767, 32767) as i16;
        State {
            buttons,
            triggers: [6, 7].map(|i| if down(i) { 255 } else { 0 }),
            left: [axis(self.left[0]), -axis(self.left[1])],
            right: [axis(self.right[0]), -axis(self.right[1])],
        }
    }
}

fn poll(device: &IDirectInputDevice8W) -> Result<Joystick> {
    let mut state = Joystick {
        hat: u32::MAX,
        ..Default::default()
    };
    // SAFETY: the size is that of the record, which has the device's format.
    unsafe {
        device.Poll()?;
        device.GetDeviceState(size_of::<Joystick>() as u32, &mut state as *mut _ as _)?;
    }
    Ok(state)
}

/// D-pad bits of one of eight directions, clockwise from the top.
fn hat(direction: u32) -> u16 {
    [1, 9, 8, 10, 2, 6, 4, 5]
        .get(direction as usize)
        .copied()
        .unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Model {
    DualSense,
    Steam,
}
impl Model {
    fn of(path: &str) -> Option<Self> {
        let is = |vendor: &str, product: &str| {
            // By cable or receiver, and by Bluetooth.
            path.contains(&format!("vid_{vendor}&pid_{product}"))
                || path.contains(&format!("{vendor}_pid&{product}"))
        };
        // The second is the DualSense Edge.
        if ["0ce6", "0df2"].iter().any(|p| is("054c", p)) {
            return Some(Self::DualSense);
        }
        // By cable and by Bluetooth.
        if ["1302", "1303"].iter().any(|p| is("28de", p)) {
            return Some(Self::Steam);
        }
        // Two kinds of receiver, with one interface for each controller.
        let slot = (2..=5).any(|i| path.contains(&format!("&mi_{i:02}")));
        (slot && ["1304", "1305"].iter().any(|p| is("28de", p))).then_some(Self::Steam)
    }
    fn pad(self) -> Pad {
        match self {
            Self::DualSense => Pad::new("DualSense", ["CROSS", "CIRCLE", "SQUARE", "TRIANGLE"]),
            Self::Steam => Pad::new("Steam Controller", LABELS),
        }
    }
}

/// Pads that cannot be opened here are left to DirectInput.
fn find_native(paths: &[String], asked: &Arc<AtomicU32>, devices: &mut Vec<Device>) {
    for path in paths {
        if let Some(model) = Model::of(path)
            && !devices.iter().any(|d| d.path == *path)
            && let Some(source) = native(model, path, asked.clone())
        {
            devices.push(Device {
                id: 0,
                path: path.clone(),
                pad: model.pad(),
                source,
                seen: false,
            })
        }
    }
}

/// Sizes of the input and feature reports.
fn report_sizes(file: &File) -> Option<[usize; 2]> {
    let mut data = PHIDP_PREPARSED_DATA::default();
    let mut caps = HIDP_CAPS::default();
    // SAFETY: the handle is open, and the data is freed once, after its use.
    let status = unsafe {
        if !HidD_GetPreparsedData(HANDLE(file.as_raw_handle()), &mut data) {
            return None;
        }
        let status = HidP_GetCaps(data, &mut caps);
        HidD_FreePreparsedData(data);
        status
    };
    let sizes = [caps.InputReportByteLength, caps.FeatureReportByteLength];
    (status == HIDP_STATUS_SUCCESS).then_some(sizes.map(usize::from))
}

/// A read waits for the next report, so each pad gets a thread. It ends with
/// the first error, when the pad is gone.
fn native(model: Model, path: &str, asked: Arc<AtomicU32>) -> Option<Source> {
    // Windows keeps the keyboard and mouse of a Steam Controller to itself.
    let mut file = File::open(path).ok()?;
    let [input, feature] = report_sizes(&file)?;
    if input == 0 {
        return None;
    }
    let shared = Arc::new(Mutex::new(Link::Empty));
    let out = shared.clone();
    let thread = std::thread::Builder::new().name("gamepad".into());
    thread
        .spawn(move || {
            let mut report = vec![0; input];
            let (mut quiet, mut last) = (None, asked.load(Relaxed));
            while let Ok(size) = file.read(&mut report) {
                let report = &report[..size];
                let state = match model {
                    Model::DualSense => decode_dualsense(report),
                    Model::Steam => decode_steam(report),
                };
                if let Some(state) = state {
                    *lock(&out) = Link::Held(state);
                    let now = asked.load(Relaxed);
                    if model == Model::Steam
                        && now != last
                        && quiet.is_none_or(|t: Instant| t.elapsed() >= QUIET)
                    {
                        quiet = Some(Instant::now());
                        last = now;
                        silence(&file, feature)
                    }
                } else if model == Model::Steam && matches!(report, [0x46 | 0x79, 1, ..]) {
                    // The controller has left its receiver.
                    *lock(&out) = Link::Empty
                }
            }
            *lock(&out) = Link::Gone
        })
        .ok()?;
    Some(Source::Native(shared))
}

/// A Steam Controller goes back to being a mouse and keyboard by itself, some
/// seconds after the last request to stop. So ask while the game is played.
const QUIET: Duration = Duration::from_secs(3);
fn silence(file: &File, size: usize) {
    // Report 1: set settings, three bytes, SETTING_LIZARD_MODE, off.
    let request = [1, 0x87, 3, 9, 0, 0];
    let mut report = vec![0; size.max(request.len())];
    report[..request.len()].copy_from_slice(&request);
    // SAFETY: the handle is open and the size is that of the report. If it
    // fails, the next request may not.
    unsafe {
        HidD_SetFeature(
            HANDLE(file.as_raw_handle()),
            report.as_ptr() as _,
            report.len() as u32,
        )
    };
}

/// The layout is that of TritonMTUNoQuat_t in SDL. The reports by cable, by
/// Bluetooth and with newer firmware only differ after the sticks.
fn decode_steam(report: &[u8]) -> Option<State> {
    if !matches!(report.first()?, 0x42 | 0x45 | 0x47) || report.len() < 18 {
        return None;
    }
    let short = |at: usize| i16::from_le_bytes([report[at], report[at + 1]]);
    let held = u32::from_le_bytes(report[2..6].try_into().unwrap());
    let mut buttons = 0;
    for (bit, button) in [
        (0, 0x1000), // A
        (1, 0x2000), // B
        (2, 0x4000), // X
        (3, 0x8000), // Y
        (5, 0x80),   // Right stick
        (6, 0x10),   // Start
        (9, 0x200),  // R1
        (10, 2),     // D-pad
        (11, 8),
        (12, 4),
        (13, 1),
        (14, 0x20),  // Back
        (15, 0x40),  // Left stick
        (19, 0x100), // L1
    ] {
        if held & (1 << bit) != 0 {
            buttons |= button
        }
    }
    let trigger = |at| (short(at).max(0) >> 7) as u8;
    Some(State {
        buttons,
        triggers: [trigger(6), trigger(8)],
        left: [short(10), short(12)],
        right: [short(14), short(16)],
    })
}

fn decode_dualsense(report: &[u8]) -> Option<State> {
    // Places of the sticks, the buttons and the triggers.
    let (stick, keys, triggers) = match (report.first()?, report.len()) {
        // USB.
        (1, 64) => (1, 8, 5),
        // Bluetooth, before and after a program asked for the full report.
        (1, _) => (1, 5, 8),
        (0x31, _) => (2, 9, 6),
        _ => return None,
    };
    let pair = |at: usize| Some([*report.get(at)?, *report.get(at + 1)?]);
    let [right_x, right_y] = pair(stick + 2)?;
    let ([x, y], [face, rest], [left, right]) = (pair(stick)?, pair(keys)?, pair(triggers)?);
    let mut buttons = hat(u32::from(face & 15));
    for (byte, bit, button) in [
        (face, 0x10, 0x4000), // Square
        (face, 0x20, 0x1000), // Cross
        (face, 0x40, 0x2000), // Circle
        (face, 0x80, 0x8000), // Triangle
        (rest, 0x01, 0x100),  // L1
        (rest, 0x02, 0x200),  // R1
        (rest, 0x10, 0x20),   // Create
        (rest, 0x20, 0x10),   // Options
        (rest, 0x40, 0x40),   // L3
        (rest, 0x80, 0x80),   // R3
    ] {
        if byte & bit != 0 {
            buttons |= button
        }
    }
    let axis = |v: u8| (i16::from(v) - 128) * 255;
    Some(State {
        buttons,
        triggers: [left, right],
        left: [axis(x), -axis(y)],
        right: [axis(right_x), -axis(right_y)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dualsense_reports() {
        // The same state in each form: stick right, Cross, D-pad up and left,
        // Options, R2.
        let mut usb = [0; 64];
        usb[..10].copy_from_slice(&[1, 255, 128, 128, 128, 0, 255, 9, 0x27, 0x28]);
        let mut simple = [0; 78];
        simple[..10].copy_from_slice(&[1, 255, 128, 128, 128, 0x27, 0x28, 4, 0, 255]);
        let mut full = [0; 78];
        full[..11].copy_from_slice(&[0x31, 16, 255, 128, 128, 128, 0, 255, 9, 0x27, 0x28]);
        for report in [&usb[..], &simple, &simple[..10], &full] {
            let state = decode_dualsense(report).unwrap();
            assert_eq!(state.buttons & !0xc00, 0x1015);
            assert_eq!(state.triggers, [0, 255]);
            assert!(state.left[0] > 32000 && state.left[1] == 0);
        }
        // The stick at the top is positive.
        usb[2] = 0;
        assert!(decode_dualsense(&usb).unwrap().left[1] > 32000);
        for report in [&[][..], &[1, 2], &[5; 64]] {
            assert!(decode_dualsense(report).is_none());
        }
    }
    #[test]
    fn steam_reports() {
        let report = |id, held: u32, axes: [i16; 6]| {
            let mut report = [0; 54];
            report[0] = id;
            report[2..6].copy_from_slice(&held.to_le_bytes());
            for (i, v) in axes.into_iter().enumerate() {
                report[6 + 2 * i..][..2].copy_from_slice(&v.to_le_bytes())
            }
            decode_steam(&report)
        };
        for id in [0x42, 0x45, 0x47] {
            let state = report(id, 1 | 1 << 14, [32767, 0, 1, 2, 3, 4]).unwrap();
            assert_eq!(state.buttons, 0x1020);
            assert_eq!(state.triggers, [255, 0]);
            assert_eq!((state.left, state.right), ([1, 2], [3, 4]));
        }
        // Touching the sticks, pads and grips presses nothing.
        assert_eq!(report(0x42, 0xfff7_0190, [0; 6]).unwrap().buttons, 0);
        assert!(report(0x43, u32::MAX, [0; 6]).is_none());
        assert!(decode_steam(&[]).is_none() && decode_steam(&[0x42; 17]).is_none());
    }
    #[test]
    fn models() {
        let of = |path: &str| Model::of(path);
        let (sony, steam) = (Some(Model::DualSense), Some(Model::Steam));
        assert_eq!(of(r"\\?\hid#vid_054c&pid_0ce6&mi_03#a&0#{4d}"), sony);
        assert_eq!(of(r"\\?\hid#{00001124}_vid&0002054c_pid&0df2#a#{4d}"), sony);
        assert_eq!(of(r"\\?\hid#vid_054c&pid_09cc&mi_03#a&0#{4d}"), None);
        assert_eq!(of(r"\\?\hid#vid_28de&pid_1302&mi_00&col03#a#{4d}"), steam);
        assert_eq!(
            of(r"\\?\hid#{00001812}_dev_vid&0228de_pid&1303#a#{4d}"),
            steam
        );
        assert_eq!(of(r"\\?\hid#vid_28de&pid_1304&mi_02#a#{4d}"), steam);
        assert_eq!(of(r"\\?\hid#vid_28de&pid_1304&mi_01#a#{4d}"), None);
    }
    #[test]
    fn joystick_state() {
        let pad = |hat, button: Option<usize>| {
            let mut buttons = [0; 12];
            if let Some(i) = button {
                buttons[i] = 0x80
            }
            let state = Joystick {
                left: [-32768, -32768],
                hat,
                buttons,
                ..Default::default()
            };
            state.convert()
        };
        // Up is positive.
        assert_eq!(pad(u32::MAX, None).left, [-32767, 32767]);
        for center in [u32::MAX, 0xffff] {
            assert_eq!(pad(center, None).buttons, 0);
        }
        for (i, held) in [1, 9, 8, 10, 2, 6, 4, 5].into_iter().enumerate() {
            assert_eq!(pad(i as u32 * 4500, None).buttons, held);
        }
        assert_eq!(pad(35999, None).buttons, 1);
        // Every button has a place of its own.
        let all = (0..12).fold(0, |all, i| {
            let state = pad(u32::MAX, Some(i));
            let triggers =
                u16::from(state.triggers[0] & 1) << 10 | u16::from(state.triggers[1] & 1) << 11;
            let bit = state.buttons | triggers;
            assert_eq!((bit.count_ones(), all & bit), (1, 0));
            all | bit
        });
        assert_eq!(all, 0xfff0);
    }
}
