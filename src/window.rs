//! The window, the keyboard and the pace of the game.
use crate::{
    audio,
    bindings::{self, Control, Device, Source, Way},
    controllers::Controllers,
    game::MAX_WIDTH,
    gpu::Screen,
    machine::Machine,
    menu::{Controls, Input, Menu, Request},
    scene::Scene,
    settings::{Display, Settings},
    trace,
    video::{H, W},
};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

const PERIOD: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// Most game frames to catch up on between two pictures.
const MOST_LATE: u32 = 3;
/// Narrowest widescreen view, for 16:10 displays.
const WIDE: u32 = 384;
/// Frames until a held direction repeats in the menu, and between repeats.
const REPEAT: [u32; 2] = [24, 4];

struct App {
    game: Machine,
    graphics: Option<wgpu::Backends>,
    screen: Option<(Arc<Window>, Screen)>,
    sound: Option<audio::Output>,
    trace: Option<trace::Recorder>,
    menu: Menu,
    controllers: Option<Controllers>,
    bindings: bindings::Bindings,
    /// Whether the player used a controller more recently than the keyboard.
    pad_in_use: bool,
    /// A direction held on a controller in the menu, and for how long.
    repeat: Option<(Device, Source, u32)>,
    focused: bool,
    widescreen: bool,
    full_music: bool,
    /// The settings file and what it holds.
    settings_file: PathBuf,
    saved: Settings,
    /// Whether Alt, or Option on a Mac, is down.
    alt: bool,
    /// The window should take the shape of the picture once it is not fullscreen.
    reshape: bool,
    /// The game started in fullscreen, so the window never had a size of its own.
    unsized_window: bool,
    down: HashSet<KeyCode>,
    /// Keys pressed since the last frame, and whether the keyboard repeated them.
    pressed: Vec<(KeyCode, bool)>,
    /// Buttons held when the menu closes reach the game only once released.
    held: [u8; 2],
    deadline: Instant,
    result: Result<(), String>,
}

pub fn events() -> Result<EventLoop<()>, String> {
    EventLoop::new().map_err(|e| e.to_string())
}
pub fn run(
    events: EventLoop<()>,
    game: Machine,
    graphics: Option<wgpu::Backends>,
    settings_file: PathBuf,
) -> Result<(), String> {
    let trace = if cfg!(debug_assertions) {
        trace::Recorder::create()
            .map_err(|e| eprintln!("Continuing without a trace: {e}"))
            .ok()
    } else {
        None
    };
    let saved = Settings::load(&settings_file);
    let mut app = App {
        game,
        graphics,
        screen: None,
        sound: audio::Output::open()
            .map_err(|e| eprintln!("Continuing without sound: {e}"))
            .ok(),
        trace,
        menu: Menu::default(),
        controllers: None,
        bindings: saved.bindings.clone(),
        pad_in_use: false,
        repeat: None,
        focused: true,
        widescreen: saved.display.widescreen,
        full_music: saved.display.full_music,
        alt: false,
        reshape: saved.display.fullscreen,
        unsized_window: saved.display.fullscreen,
        settings_file,
        saved,
        down: HashSet::new(),
        pressed: Vec::new(),
        held: [0; 2],
        deadline: Instant::now(),
        result: Ok(()),
    };
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    app.result
}

/// The width of a picture that fills the window, within what the game can show.
fn view_width(window: PhysicalSize<u32>, widescreen: bool) -> u32 {
    if !widescreen {
        return W as u32;
    }
    // Even, so that the original picture can sit in the middle.
    let width = (H as u32 * window.width).div_ceil(window.height.max(1));
    width.next_multiple_of(2).clamp(WIDE, MAX_WIDTH)
}

/// What a controller does in the menu. Gamepads always work the same way there,
/// so that no choice of buttons can lock the player out.
fn menu_input(bindings: &bindings::Bindings, device: Device, source: Source) -> Option<Input> {
    let fixed = match (device, source) {
        (Device::Gamepad, Source::Button(n)) => match n {
            0 => Some(Input::Select),
            1 => Some(Input::Back),
            11 => Some(Input::Up),
            12 => Some(Input::Down),
            13 => Some(Input::Left),
            14 => Some(Input::Right),
            _ => None,
        },
        (_, Source::Axis(0, right)) => Some(if right { Input::Right } else { Input::Left }),
        (_, Source::Axis(1, down)) => Some(if down { Input::Down } else { Input::Up }),
        (_, Source::Hat(_, way)) => Some(match way {
            Way::Up => Input::Up,
            Way::Down => Input::Down,
            Way::Left => Input::Left,
            Way::Right => Input::Right,
        }),
        _ => None,
    };
    fixed.or_else(|| match (device, bindings.control(device, source)?) {
        (_, Control::Menu) => Some(Input::Close),
        (Device::Joystick, control) => match control {
            Control::A => Some(Input::Select),
            Control::B => Some(Input::Back),
            Control::Up => Some(Input::Up),
            Control::Down => Some(Input::Down),
            Control::Left => Some(Input::Left),
            Control::Right => Some(Input::Right),
            _ => None,
        },
        _ => None,
    })
}

impl App {
    /// Create the window on the first call.
    fn open(&mut self, events: &ActiveEventLoop) -> Result<(), String> {
        let width = if self.widescreen { MAX_WIDTH } else { W as u32 };
        let fullscreen = self.saved.display.fullscreen;
        let attributes = Window::default_attributes()
            .with_title("Metal Drizzle")
            .with_inner_size(LogicalSize::new(2 * width, 2 * H as u32))
            .with_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)))
            .with_min_inner_size(LogicalSize::new(W as u32, H as u32));
        let window = events.create_window(attributes);
        let window = Arc::new(window.map_err(|e| e.to_string())?);
        window.set_cursor_visible(!fullscreen);
        let screen = Screen::open(window.clone(), self.graphics, &self.game.hw.video.chr)?;
        self.controllers = Controllers::start(&window)
            .map_err(|e| eprintln!("Continuing without controllers: {e}"))
            .ok();
        self.screen = Some((window, screen));
        self.deadline = Instant::now();
        Ok(())
    }
    fn fullscreen(&self) -> bool {
        let window = self.screen.as_ref().map(|s| &s.0);
        window.is_some_and(|w| w.fullscreen().is_some())
    }
    /// One sixtieth of a second. Returns false when the player quits.
    fn step(&mut self) -> Result<bool, String> {
        let keys = std::mem::take(&mut self.pressed);
        let mut buttons = self
            .controllers
            .as_mut()
            .map_or(Vec::new(), |c| c.poll(self.focused));
        if !self.focused {
            buttons.clear();
        }
        if let Some(&(device, _)) = buttons.last() {
            self.pad_in_use = true;
            self.menu.pad = device;
        } else if !keys.is_empty() {
            self.pad_in_use = false;
        }
        if self.menu.open {
            self.held = [255; 2];
            return Ok(self.use_menu(&keys, &buttons));
        }
        let opens =
            |&(device, source)| self.bindings.control(device, source) == Some(Control::Menu);
        if keys.contains(&(KeyCode::Escape, false)) {
            self.menu.ask_to_quit();
        } else if keys.contains(&(KeyCode::F2, false)) || buttons.iter().any(opens) {
            self.menu.show(self.game.hw.current_stage());
        }
        if self.menu.open {
            // The game stands still. Its sound fades out as the queue empties.
            return Ok(true);
        }
        // A short tap can begin and end between two frames.
        let keyboard = self.bindings.pad(Device::Keyboard, |source| {
            let on = |key| self.down.contains(key) || keys.iter().any(|k| k.0 == *key);
            matches!(source, Source::Key(key) if on(&key))
        });
        let mut pads = [keyboard, 0];
        let battle = self.game.hw.extra.battling();
        let any = self.game.hw.extra.getting_ready();
        if let Some(controllers) = self.controllers.as_mut().filter(|_| self.focused) {
            if battle {
                let [one, two] = controllers.battle_inputs(&self.bindings, any);
                pads[0] |= one;
                pads[1] = two;
            } else {
                controllers.clear_players();
                for device in [Device::Gamepad, Device::Joystick] {
                    pads[0] |= self
                        .bindings
                        .pad(device, |source| controllers.is_down(device, source));
                }
            }
        }
        for (pad, held) in pads.iter_mut().zip(&mut self.held) {
            *held &= *pad;
            *pad &= !*held;
        }
        self.play(pads)?;
        Ok(true)
    }
    /// Returns false when the player quits.
    fn use_menu(&mut self, keys: &[(KeyCode, bool)], buttons: &[(Device, Source)]) -> bool {
        if let Some((device, control, add)) = self.menu.waiting() {
            let mut keys = keys.iter().filter(|k| !k.1).map(|k| k.0);
            if keys.clone().any(|key| !bindings::bindable(key)) {
                self.menu.stop_waiting();
                return true;
            }
            let pressed = match device {
                Device::Keyboard => keys.next().map(|key| (device, Source::Key(key))),
                _ => buttons.first().copied(),
            };
            if let Some((device, source)) = pressed {
                self.bindings.bind(device, control, source, add);
                self.menu.stop_waiting();
            }
            self.menu.wait();
            return true;
        }
        let mut inputs = Vec::new();
        for &(key, repeat) in keys {
            let input = match key {
                KeyCode::ArrowUp => Input::Up,
                KeyCode::ArrowDown => Input::Down,
                KeyCode::ArrowLeft => Input::Left,
                KeyCode::ArrowRight => Input::Right,
                KeyCode::KeyX | KeyCode::Enter => Input::Select,
                KeyCode::KeyZ | KeyCode::Escape => Input::Back,
                KeyCode::F2 => Input::Close,
                _ => continue,
            };
            inputs.push((input, repeat));
        }
        for &(device, source) in buttons {
            let Some(input) = menu_input(&self.bindings, device, source) else {
                continue;
            };
            inputs.push((input, false));
            self.repeat = Some((device, source, 0));
        }
        inputs.extend(self.repeat_button());
        for (input, repeat) in inputs {
            let choosing =
                matches!(input, Input::Left | Input::Right) && self.menu.choosing_stage();
            if repeat && !choosing {
                continue;
            }
            match self.menu.press(input, &mut self.game.hw.cheats) {
                Some(Request::StartStage(stage)) => self.game.select_stage(stage),
                Some(Request::ToggleFullscreen) => self.toggle_fullscreen(),
                Some(Request::ToggleWidescreen) => {
                    self.widescreen ^= true;
                    self.reshape = true;
                }
                Some(Request::ToggleFullMusic) => self.full_music ^= true,
                Some(Request::Unbind(device, control)) => self.bindings.clear(device, control),
                Some(Request::ResetControls(device)) => self.bindings.reset(device),
                Some(Request::Quit) => return false,
                None => {}
            }
            if !self.menu.open || self.menu.waiting().is_some() {
                break;
            }
        }
        true
    }
    /// Keyboards repeat held keys by themselves. Controllers do not.
    fn repeat_button(&mut self) -> Option<(Input, bool)> {
        let (device, source, frames) = self.repeat.as_mut()?;
        let controllers = self.controllers.as_ref()?;
        if !self.focused || !controllers.is_down(*device, *source) {
            self.repeat = None;
            return None;
        }
        *frames += 1;
        if *frames < REPEAT[0] {
            return None;
        }
        *frames -= REPEAT[1];
        Some((menu_input(&self.bindings, *device, *source)?, true))
    }
    fn play(&mut self, pads: [u8; 2]) -> Result<(), String> {
        let game = &mut self.game;
        game.hw.wide = self.widescreen;
        game.hw.full_music = self.full_music;
        if let Some(t) = self.trace.as_mut() {
            t.input(pads, game).map_err(|e| e.to_string())?;
        }
        if let Err(e) = game.frame_two(pads) {
            // Dropping the recorder writes out the frame that failed.
            let saved = self.trace.take().map_or(String::new(), |t| {
                format!("\nTrace saved to {}", t.path.display())
            });
            return Err(e + &saved);
        }
        if let Some(t) = self.trace.as_mut() {
            t.result(game).map_err(|e| e.to_string())?;
        }
        if let Some(output) = self.sound.as_mut() {
            output.submit(&mut game.hw)
        }
        Ok(())
    }
    fn toggle_fullscreen(&mut self) {
        let fullscreen = self.fullscreen();
        if let Some((window, _)) = &self.screen {
            window.set_fullscreen((!fullscreen).then_some(Fullscreen::Borderless(None)));
        }
    }
    /// Give the window the shape of the picture, keeping its height.
    fn reshape(&mut self) {
        if !self.reshape || self.fullscreen() {
            return;
        }
        if let Some((window, screen)) = &mut self.screen {
            self.reshape = false;
            let height = if std::mem::take(&mut self.unsized_window) {
                (f64::from(2 * H as u32) * window.scale_factor()) as u32
            } else {
                window.inner_size().height
            };
            let width = if self.widescreen { MAX_WIDTH } else { W as u32 };
            let size = PhysicalSize::new(width * height / H as u32, height);
            if let Some(size) = window.request_inner_size(size) {
                screen.resize(size.width, size.height);
            }
        }
    }
    fn display(&self) -> Display {
        Display {
            fullscreen: self.fullscreen(),
            widescreen: self.widescreen,
            full_music: self.full_music,
        }
    }
    /// The system can also enter or leave fullscreen, or ignore a request during
    /// its animation, so look at the window itself.
    fn save_settings(&mut self) {
        let settings = Settings {
            display: self.display(),
            bindings: self.bindings.clone(),
        };
        if settings == self.saved {
            return;
        }
        if let Some((window, _)) = &self.screen {
            window.set_cursor_visible(!settings.display.fullscreen);
        }
        if let Err(e) = settings.save(&self.settings_file) {
            eprintln!("Cannot save {}: {e}", self.settings_file.display());
        }
        self.saved = settings;
    }
    fn draw(&mut self) -> Result<(), String> {
        let display = self.display();
        let Some((window, screen)) = &mut self.screen else {
            return Ok(());
        };
        let width = view_width(window.inner_size(), self.widescreen);
        self.game.hw.video.width = width;
        let scene = if self.menu.open {
            let controls = Controls {
                bindings: &self.bindings,
                pad: self.controllers.as_ref().and_then(|c| c.pad()),
                in_use: self.pad_in_use,
                available: self.controllers.is_some(),
            };
            self.menu.draw(&self.game.hw, display, &controls, width)
        } else {
            Scene::display(&self.game.hw, width)
        };
        screen.show(&scene)
    }
    /// Run the frames that are due, then show the latest. The display may be
    /// slower or faster than the game.
    fn advance(&mut self) -> Result<bool, String> {
        let now = Instant::now();
        if now < self.deadline {
            return Ok(true);
        }
        if now - self.deadline > PERIOD * MOST_LATE {
            // Do not fast-forward after a long stall, such as a window drag.
            self.deadline = now;
        }
        while self.deadline <= now {
            self.deadline += PERIOD;
            if !self.step()? {
                return Ok(false);
            }
        }
        self.reshape();
        self.save_settings();
        self.draw()?;
        Ok(true)
    }
    fn finish(&mut self, events: &ActiveEventLoop, result: Result<(), String>) {
        self.result = result;
        events.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_none()
            && let Err(e) = self.open(events)
        {
            self.finish(events, Err(e));
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                if let Some((_, screen)) = &mut self.screen {
                    screen.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.draw() {
                    self.finish(events, Err(e));
                }
            }
            // Releases go to other windows from now on.
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                self.down.clear();
            }
            WindowEvent::ModifiersChanged(keys) => self.alt = keys.state().alt_key(),
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return;
                };
                let pressed = event.state == ElementState::Pressed;
                if pressed && self.alt && key == KeyCode::Enter {
                    // Neither the game nor the menu should see this Enter.
                    if !event.repeat {
                        self.toggle_fullscreen();
                    }
                } else if pressed {
                    self.down.insert(key);
                    self.pressed.push((key, event.repeat));
                } else {
                    self.down.remove(&key);
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_none() || events.exiting() {
            return;
        }
        match self.advance() {
            Ok(true) => events.set_control_flow(ControlFlow::WaitUntil(self.deadline)),
            Ok(false) => events.exit(),
            Err(e) => self.finish(events, Err(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gamepads_always_reach_the_menu() {
        let mut bindings = bindings::Bindings::default();
        let pad = Device::Gamepad;
        bindings.bind(pad, Control::Menu, Source::Button(0), false);
        bindings.bind(pad, Control::A, Source::Button(11), false);
        let input = |source| menu_input(&bindings, pad, source);
        assert!(input(Source::Button(0)) == Some(Input::Select));
        assert!(input(Source::Button(11)) == Some(Input::Up));
        assert!(input(Source::Button(6)).is_none());
        let input = |source| menu_input(&bindings, Device::Joystick, source);
        assert!(input(Source::Button(0)) == Some(Input::Select));
        assert!(input(Source::Button(4)) == Some(Input::Close));
        assert!(input(Source::Hat(0, Way::Left)) == Some(Input::Left));
    }
    #[test]
    fn views_fit_the_window() {
        let width = |w, h, wide| view_width(PhysicalSize::new(w, h), wide);
        assert_eq!(width(2880, 1800, false), 256);
        assert_eq!(width(2880, 1800, true), 384);
        assert_eq!(width(1920, 1080, true), 428);
        assert_eq!(width(512, 480, true), 384);
        assert_eq!(width(3440, 1440, true), 428);
        assert_eq!(width(0, 0, true), 384);
    }
}
