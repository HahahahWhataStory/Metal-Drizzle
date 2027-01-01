//! Controllers on macOS, through Apple's Game Controller framework.
use super::{LABELS, Pad, Reading, State};

const SLOTS: u32 = 4;

unsafe extern "C" {
    fn md_find();
    fn md_read(slot: u32, state: *mut State) -> bool;
}

pub struct Backend;
impl Backend {
    pub fn start(_: &winit::window::Window) -> Result<Self, String> {
        Ok(Self)
    }
    pub fn read(&mut self, _: bool) -> Vec<Reading> {
        // SAFETY: only the main thread, which runs the window, comes here.
        unsafe { md_find() };
        let read = |slot| {
            let mut state = State::default();
            // SAFETY: State is repr(C) and matches PadState in mac.m.
            unsafe { md_read(slot, &mut state) }.then(|| Reading {
                id: slot,
                pad: Pad::new("Controller", LABELS),
                state,
            })
        };
        (0..SLOTS).filter_map(read).collect()
    }
}
