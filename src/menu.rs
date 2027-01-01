//! The port menu, opened with F2, and the question before closing. Both borrow
//! the title screen's look and draw with the cartridge's own lettering, so no
//! font ships with the source.
use crate::{
    bindings::{Bindings, Control, Device, LABELS},
    controllers::Pad,
    machine::Hardware,
    play::{
        cheats::{Cheat, Cheats},
        stage_select::STAGES,
    },
    scene::Scene,
    settings::Display,
    video::{GLYPHS, W},
};

// Palette entries used by the title screen.
const BLACK: u8 = 0x0f;
const WHITE: u8 = 0x30;
const GRAY: u8 = 0x10;
const MAGENTA: u8 = 0x15;
const BLUE: u8 = 0x11;
const BROWN: u8 = 0x17;
const SALMON: u8 = 0x26;

const LEFT: i32 = 32;
#[cfg(test)]
const ROW_WIDTH: i32 = W as i32 - 2 * LEFT;
const FIRST_ROW: i32 = 104;
const ROW_HEIGHT: i32 = 13;
/// Pages with controls have more and wider rows.
const CONTROLS_LEFT: i32 = 8;
const CONTROLS_FIRST: i32 = 92;
const CONTROLS_HEIGHT: i32 = 10;
/// Frames until the menu stops waiting for a button.
const PATIENCE: u32 = 300;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Fullscreen,
    Widescreen,
    FullMusic,
    Stage,
    Open(Page),
    Toggle(Cheat),
    Bind(Control),
    ResetControls,
    Resume,
    Quit,
}
use Action::{
    Bind, FullMusic, Fullscreen, Open, Quit, ResetControls, Resume, Stage, Toggle, Widescreen,
};

type Row = (&'static str, &'static str, Action);
const MAIN: [Row; 7] = [
    ("DISPLAY", "WINDOWED OR FULLSCREEN", Fullscreen),
    ("WIDESCREEN", "SEE MORE OF THE STAGE", Widescreen),
    ("FULL MUSIC", "EFFECTS NEVER INTERRUPT IT", FullMusic),
    ("STAGE", "LEFT, RIGHT: CHOOSE A STAGE", Stage),
    ("CONTROLS", "CHOOSE YOUR BUTTONS", Open(Page::Controls)),
    ("CHEATS", "MAKE THE GAME EASIER", Open(Page::Cheats)),
    ("RESUME", "BACK TO THE GAME", Resume),
];
const CHEATS: [Row; 5] = [
    (
        "INVINCIBILITY",
        "NO ENEMY OR BULLET COLLISION",
        Toggle(Cheat::Invincible),
    ),
    (
        "FULL POWER UP",
        "ALL WEAPONS, SHIELD AND ARMOR",
        Toggle(Cheat::FullPower),
    ),
    (
        "INFINITE LIVES",
        "NEVER RUN OUT OF GUNNERS",
        Toggle(Cheat::Lives),
    ),
    ("STOP TIMER", "TAKE YOUR TIME", Toggle(Cheat::StopTimer)),
    ("BACK", "BACK TO THE MENU", Open(Page::Main)),
];
const CONTROLS: [Row; 3] = [
    ("CONTROLLER", "", Open(Page::Controller)),
    ("KEYBOARD", "CHOOSE YOUR KEYS", Open(Page::Keyboard)),
    ("BACK", "BACK TO THE MENU", Open(Page::Main)),
];
const BIND: &str = "RIGHT: ADD   LEFT: CLEAR";
const CONTROLLER: [Row; 11] = [
    ("A", BIND, Bind(Control::A)),
    ("B", BIND, Bind(Control::B)),
    ("SELECT", BIND, Bind(Control::Select)),
    ("START", BIND, Bind(Control::Start)),
    ("UP", BIND, Bind(Control::Up)),
    ("DOWN", BIND, Bind(Control::Down)),
    ("LEFT", BIND, Bind(Control::Left)),
    ("RIGHT", BIND, Bind(Control::Right)),
    ("MENU", BIND, Bind(Control::Menu)),
    ("RESET", "BACK TO THE FIRST SETTINGS", ResetControls),
    ("BACK", "BACK TO THE CONTROLS", Open(Page::Controls)),
];
const KEYBOARD: [Row; 10] = {
    let c = CONTROLLER;
    // F2 always opens the menu.
    [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[9], c[10]]
};
const QUIT: [Row; 2] = [
    ("KEEP PLAYING", "BACK TO THE GAME", Resume),
    ("QUIT", "YOUR PROGRESS WILL BE LOST", Quit),
];

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Page {
    #[default]
    Main,
    Cheats,
    Controls,
    Controller,
    Keyboard,
    Quit,
}
impl Page {
    /// Where Back leads. Otherwise it closes the menu.
    fn parent(self) -> Option<Page> {
        match self {
            Page::Main | Page::Quit => None,
            Page::Cheats | Page::Controls => Some(Page::Main),
            Page::Controller | Page::Keyboard => Some(Page::Controls),
        }
    }
    fn binds(self) -> bool {
        matches!(self, Page::Controller | Page::Keyboard)
    }
    fn rows(self) -> &'static [Row] {
        match self {
            Page::Main => &MAIN,
            Page::Cheats => &CHEATS,
            Page::Controls => &CONTROLS,
            Page::Controller => &CONTROLLER,
            Page::Keyboard => &KEYBOARD,
            Page::Quit => &QUIT,
        }
    }
    fn heading(self) -> Option<&'static str> {
        match self {
            Page::Main => None,
            Page::Cheats => Some("CHEATS"),
            Page::Controls => Some("CONTROLS"),
            Page::Controller => Some("CONTROLLER"),
            Page::Keyboard => Some("KEYBOARD"),
            Page::Quit => Some("QUIT THE GAME?"),
        }
    }
    /// What the two main buttons do. The pad is the one in use, if any.
    fn footer(self, pad: Option<&Pad>) -> String {
        let [select, back, ..] = pad.map_or(["X", "Z", "", ""], |p| p.labels);
        let (first, second) = match self {
            Page::Main => ("SELECT", "CLOSE"),
            Page::Controller | Page::Keyboard => ("CHANGE", "BACK"),
            Page::Cheats | Page::Controls => ("SELECT", "BACK"),
            Page::Quit => ("SELECT", "CANCEL"),
        };
        let back = if self == Page::Main && pad.is_none() {
            "F2"
        } else {
            back
        };
        format!("{select}: {first}   {back}: {second}")
    }
}

/// What the menu shows about the controls.
pub struct Controls<'a> {
    pub bindings: &'a Bindings,
    /// The controller used last.
    pub pad: Option<&'a Pad>,
    /// Whether the player used it more recently than the keyboard.
    pub in_use: bool,
    /// Whether controllers can work at all.
    pub available: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Input {
    Up,
    Down,
    Left,
    Right,
    Select,
    /// Return to the previous page, or to the game.
    Back,
    /// Return to the game.
    Close,
}
/// What the menu asks the rest of the program to do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Request {
    StartStage(u8),
    ToggleFullscreen,
    ToggleWidescreen,
    ToggleFullMusic,
    Unbind(Device, Control),
    ResetControls(Device),
    Quit,
}
#[derive(Default)]
pub struct Menu {
    pub open: bool,
    page: Page,
    row: usize,
    stage: u8,
    /// The kind of controller whose buttons the menu shows.
    pub pad: Device,
    waiting: Option<Waiting>,
}
/// The next button or key belongs to the selected control.
struct Waiting {
    add: bool,
    frames: u32,
}

impl Menu {
    pub fn show(&mut self, current_stage: Option<u8>) {
        self.turn_to(Page::Main);
        self.stage = current_stage.unwrap_or(self.stage);
    }
    pub fn ask_to_quit(&mut self) {
        self.turn_to(Page::Quit);
    }
    fn turn_to(&mut self, page: Page) {
        // Going back returns to the row that led here.
        let from = Open(self.page);
        let back = self.open && self.page.parent() == Some(page);
        let row = page.rows().iter().position(|r| back && r.2 == from);
        self.row = row.unwrap_or(0);
        self.page = page;
        self.open = true;
        self.waiting = None;
    }
    fn device(&self) -> Device {
        match self.page {
            Page::Keyboard => Device::Keyboard,
            _ => self.pad,
        }
    }
    /// The control that waits for a button, and whether it keeps its others.
    pub fn waiting(&self) -> Option<(Device, Control, bool)> {
        match (&self.waiting, self.action()) {
            (Some(waiting), Bind(control)) => Some((self.device(), control, waiting.add)),
            _ => None,
        }
    }
    pub fn stop_waiting(&mut self) {
        self.waiting = None;
    }
    /// Count a frame. A page without a working controller must not get stuck.
    pub fn wait(&mut self) {
        if let Some(waiting) = &mut self.waiting {
            waiting.frames += 1;
            if waiting.frames > PATIENCE {
                self.waiting = None;
            }
        }
    }
    pub fn choosing_stage(&self) -> bool {
        self.action() == Stage
    }
    fn action(&self) -> Action {
        self.page.rows()[self.row].2
    }
    pub fn press(&mut self, input: Input, cheats: &mut Cheats) -> Option<Request> {
        let rows = self.page.rows().len();
        match (input, self.action()) {
            (Input::Up, _) => self.row = (self.row + rows - 1) % rows,
            (Input::Down, _) => self.row = (self.row + 1) % rows,
            (Input::Back, _) if let Some(page) = self.page.parent() => self.turn_to(page),
            (Input::Back | Input::Close, _) | (Input::Select, Resume) => self.open = false,
            (Input::Select | Input::Right, Bind(_)) => {
                let add = input == Input::Right;
                self.waiting = Some(Waiting { add, frames: 0 });
            }
            (Input::Left, Bind(control)) => return Some(Request::Unbind(self.device(), control)),
            (Input::Select, ResetControls) => return Some(Request::ResetControls(self.device())),
            (Input::Left, Stage) => self.stage = (self.stage + STAGES - 1) % STAGES,
            (Input::Right, Stage) => self.stage = (self.stage + 1) % STAGES,
            (Input::Select, Stage) => {
                self.open = false;
                return Some(Request::StartStage(self.stage));
            }
            (Input::Select, Open(page)) => self.turn_to(page),
            (Input::Select, Quit) => return Some(Request::Quit),
            (_, Toggle(cheat)) => cheats.toggle(cheat),
            (_, Fullscreen) => return Some(Request::ToggleFullscreen),
            (_, Widescreen) => return Some(Request::ToggleWidescreen),
            (_, FullMusic) => return Some(Request::ToggleFullMusic),
            (Input::Left | Input::Right, Open(_) | ResetControls | Resume | Quit) => {}
        }
        None
    }

    /// The names of what a control uses, as far as they fit.
    fn sources(&self, control: Control, controls: &Controls, room: usize) -> String {
        let device = self.device();
        let pad = controls.pad.filter(|p| p.device == device);
        let labels = pad.map_or(&LABELS, |p| &p.labels);
        let sources = controls.bindings.of(device, control).iter();
        let names: Vec<_> = sources.map(|s| s.label(device, labels)).collect();
        for shown in (1..=names.len()).rev() {
            let more = if shown < names.len() { ", .." } else { "" };
            let text = names[..shown].join(", ") + more;
            if text.len() <= room {
                return text;
            }
        }
        let first = names.first().map_or("-", |n| n);
        first[..first.len().min(room)].to_string()
    }
    fn help(&self, controls: &Controls) -> String {
        let (_, help, action) = self.page.rows()[self.row];
        if self.waiting.is_some() {
            return "ESCAPE: CANCEL".into();
        }
        if action != Open(Page::Controller) {
            return help.into();
        }
        match controls.pad {
            _ if !controls.available => "INSTALL SDL3 TO USE CONTROLLERS".into(),
            None => "NO CONTROLLER CONNECTED".into(),
            Some(pad) => {
                let name = pad.name.to_uppercase();
                let known = |c: &char| *c == ' ' || u8::try_from(*c).is_ok_and(is_glyph);
                let name: String = name.chars().filter(known).take(30).collect();
                let name = name.trim();
                if name.is_empty() { "CONNECTED" } else { name }.into()
            }
        }
    }

    pub fn draw(&self, hw: &Hardware, display: Display, controls: &Controls, width: u32) -> Scene {
        // Quads in front come first.
        let mut scene = Scene::plain(width, BLACK);
        let binds = self.page.binds();
        let (mut first, height, margin, help) = if binds {
            (CONTROLS_FIRST, CONTROLS_HEIGHT, CONTROLS_LEFT, 205)
        } else {
            (FIRST_ROW, ROW_HEIGHT, LEFT, 192)
        };
        let row_width = W as i32 - 2 * margin;
        let left = (width as i32 - row_width) / 2;
        let right = left + row_width;
        let heading = self.page.heading();
        // A long list needs the room below the title.
        let title = heading.filter(|_| binds).unwrap_or("METAL DRIZZLE");
        scene.centered(48, title, MAGENTA, 2);
        if let Some(heading) = heading.filter(|_| !binds) {
            scene.centered(FIRST_ROW - 4, heading, WHITE, 1);
            first += ROW_HEIGHT;
        }
        for (i, &(label, _, action)) in self.page.rows().iter().enumerate() {
            let y = first + i as i32 * height;
            let selected = i == self.row;
            let color = if selected { WHITE } else { BROWN };
            scene.text((left + 4, y), label, color, 1);
            let on = |on| (if on { "ON" } else { "OFF" }.to_string(), on);
            let state = match action {
                Toggle(cheat) => Some(on(hw.cheats.is_on(cheat))),
                Widescreen => Some(on(display.widescreen)),
                FullMusic => Some(on(display.full_music)),
                Fullscreen if display.fullscreen => Some(("FULLSCREEN".into(), false)),
                Fullscreen => Some(("WINDOWED".into(), false)),
                Stage => Some((hw.stage_name(self.stage), false)),
                Bind(_) if selected && self.waiting.is_some() => {
                    let keyboard = self.page == Page::Keyboard;
                    let wanted = if keyboard { "KEY" } else { "BUTTON" };
                    Some((format!("PRESS A {wanted}"), true))
                }
                Bind(control) => {
                    let room = row_width as usize / 8 - 2 - label.len();
                    Some((self.sources(control, controls, room), false))
                }
                Open(_) | ResetControls | Resume | Quit => None,
            };
            if let Some((state, lit)) = state {
                let at = (right - 4 - 8 * state.len() as i32, y);
                scene.text(at, &state, if lit { WHITE } else { color }, 1);
            }
            if selected {
                scene.centered(help, &self.help(controls), SALMON, 1);
                let bar = (height - 1).min(11);
                let above = (bar - 7) / 2;
                scene.fill([left, y - above], [row_width as u32, bar as u32], BLUE);
            }
        }
        let pad = controls.pad.filter(|_| controls.in_use);
        scene.centered(216, &self.page.footer(pad), WHITE, 1);
        for (top, color) in [(16, WHITE), (72, WHITE), (32, GRAY), (80, GRAY)] {
            let height = if top == 16 { 16 } else { 8 };
            scene.fill([0, top], [width, height], color);
        }
        scene
    }
}
fn is_glyph(c: u8) -> bool {
    GLYPHS.contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;
    const PAGES: [Page; 6] = [
        Page::Main,
        Page::Cheats,
        Page::Controls,
        Page::Controller,
        Page::Keyboard,
        Page::Quit,
    ];

    #[test]
    fn main_page_asks_for_changes() {
        let mut menu = Menu::default();
        let mut cheats = Cheats::default();
        menu.show(Some(0));
        let mut press = |input| menu.press(input, &mut cheats);
        assert_eq!(press(Input::Select), Some(Request::ToggleFullscreen));
        press(Input::Down);
        assert_eq!(press(Input::Right), Some(Request::ToggleWidescreen));
        press(Input::Down);
        assert_eq!(press(Input::Select), Some(Request::ToggleFullMusic));
        press(Input::Down);
        press(Input::Left);
        assert_eq!(press(Input::Select), Some(Request::StartStage(STAGES - 1)));
        assert!(!menu.open);
        menu.show(None);
        menu.press(Input::Up, &mut cheats);
        menu.press(Input::Select, &mut cheats);
        assert!(!menu.open, "resume");
    }
    #[test]
    fn cheats_have_a_page_of_their_own() {
        let mut menu = Menu::default();
        let mut cheats = Cheats::default();
        menu.show(None);
        for _ in 0..5 {
            menu.press(Input::Down, &mut cheats);
        }
        menu.press(Input::Select, &mut cheats);
        assert_eq!(menu.page, Page::Cheats);
        menu.press(Input::Select, &mut cheats);
        assert!(cheats.is_on(Cheat::Invincible));
        menu.press(Input::Left, &mut cheats);
        assert!(!cheats.is_on(Cheat::Invincible));
        menu.press(Input::Back, &mut cheats);
        assert!(menu.open && menu.page == Page::Main && menu.row == 5);
        menu.press(Input::Select, &mut cheats);
        menu.press(Input::Close, &mut cheats);
        assert!(!menu.open);
    }
    #[test]
    fn quitting_takes_a_deliberate_choice() {
        let mut menu = Menu::default();
        let mut cheats = Cheats::default();
        for cancel in [Input::Select, Input::Back, Input::Close] {
            menu.ask_to_quit();
            assert_eq!(menu.press(cancel, &mut cheats), None);
            assert!(!menu.open);
        }
        menu.ask_to_quit();
        menu.press(Input::Down, &mut cheats);
        assert_eq!(menu.press(Input::Select, &mut cheats), Some(Request::Quit));
    }
    #[test]
    fn controls_wait_for_a_button() {
        let mut menu = Menu::default();
        let mut cheats = Cheats::default();
        menu.show(None);
        let mut press = |menu: &mut Menu, input| menu.press(input, &mut cheats);
        for input in [Input::Down; 4].into_iter().chain([Input::Select; 2]) {
            press(&mut menu, input);
        }
        assert_eq!(menu.page, Page::Controller);
        press(&mut menu, Input::Down);
        assert_eq!(menu.waiting(), None);
        press(&mut menu, Input::Select);
        let b = (Device::Gamepad, Control::B);
        assert_eq!(menu.waiting(), Some((b.0, b.1, false)));
        menu.stop_waiting();
        press(&mut menu, Input::Right);
        assert_eq!(menu.waiting(), Some((b.0, b.1, true)));
        for _ in 0..=PATIENCE {
            menu.wait();
        }
        assert_eq!(menu.waiting(), None);
        let unbind = Some(Request::Unbind(b.0, b.1));
        assert_eq!(press(&mut menu, Input::Left), unbind);
        press(&mut menu, Input::Back);
        assert!(menu.page == Page::Controls && menu.row == 0);
        press(&mut menu, Input::Down);
        press(&mut menu, Input::Select);
        for _ in 0..2 {
            press(&mut menu, Input::Up);
        }
        let reset = Some(Request::ResetControls(Device::Keyboard));
        assert_eq!(press(&mut menu, Input::Select), reset);
        press(&mut menu, Input::Back);
        press(&mut menu, Input::Back);
        assert!(menu.open && menu.page == Page::Main && menu.row == 4);
    }
    #[test]
    fn long_lists_of_buttons_are_cut() {
        let mut bindings = Bindings::default();
        let menu = Menu::default();
        let shown = |bindings: &Bindings, room| {
            let controls = Controls {
                bindings,
                pad: None,
                in_use: false,
                available: true,
            };
            menu.sources(Control::Right, &controls, room)
        };
        assert_eq!(shown(&bindings, 24), "DPAD RIGHT, LS RIGHT");
        assert_eq!(shown(&bindings, 19), "DPAD RIGHT, ..");
        assert_eq!(shown(&bindings, 4), "DPAD");
        bindings.clear(Device::Gamepad, Control::Right);
        assert_eq!(shown(&bindings, 24), "-");
    }
    #[test]
    fn labels_fit_and_have_glyphs() {
        let sony = Pad {
            device: Device::Gamepad,
            name: String::new(),
            labels: ["CROSS", "CIRCLE", "SQUARE", "TRIANGLE"],
        };
        for page in PAGES {
            let rows = page.rows().iter().flat_map(|r| [r.0, r.1]);
            let texts = rows.chain(page.heading()).map(String::from);
            for text in texts.chain([page.footer(None), page.footer(Some(&sony))]) {
                assert!(text.len() * 8 <= W, "{text}");
                assert!(text.bytes().all(|c| c == b' ' || is_glyph(c)));
            }
            if page.binds() {
                let last = CONTROLS_FIRST + CONTROLS_HEIGHT * (page.rows().len() as i32 - 1);
                assert!(last + 8 < 205);
                continue;
            }
            for &(label, _, action) in page.rows() {
                let state = match action {
                    Fullscreen => "FULLSCREEN",
                    Stage => "7-7 BOSS",
                    Toggle(_) | Widescreen | FullMusic => "OFF",
                    _ => "",
                };
                assert!((label.len() + state.len() + 1) * 8 + 8 <= ROW_WIDTH as usize);
            }
            let heading = i32::from(page.heading().is_some());
            let last = FIRST_ROW + ROW_HEIGHT * (page.rows().len() as i32 - 1 + heading);
            assert!(last + 9 <= 192);
        }
    }
}
