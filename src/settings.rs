//! The display and sound settings and the controls, kept in a small file between sessions.
use crate::bindings::Bindings;
use serde_json::{Value, json};
use std::path::Path;

pub const FILE: &str = "settings.json";

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Display {
    pub fullscreen: bool,
    pub widescreen: bool,
    /// Whether the music plays on during sound effects.
    pub full_music: bool,
}
impl Default for Display {
    fn default() -> Self {
        Self {
            fullscreen: false,
            widescreen: false,
            full_music: true,
        }
    }
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Settings {
    pub display: Display,
    pub bindings: Bindings,
}

impl Settings {
    /// Anything missing or unreadable keeps its default.
    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let file: Value = serde_json::from_str(&text).unwrap_or_default();
        let first = Display::default();
        let on = |name, first| file[name].as_bool().unwrap_or(first);
        Self {
            display: Display {
                fullscreen: on("fullscreen", first.fullscreen),
                widescreen: on("widescreen", first.widescreen),
                full_music: on("full_music", first.full_music),
            },
            bindings: Bindings::read(&file["controls"]),
        }
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let file = json!({
            "fullscreen": self.display.fullscreen,
            "widescreen": self.display.widescreen,
            "full_music": self.display.full_music,
            "controls": self.bindings.write(),
        });
        std::fs::write(path, format!("{file:#}\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::{Control, Device, Source};
    #[test]
    fn settings_survive_a_restart_and_damage() {
        let path = std::env::temp_dir().join(format!("drizzle-{}.json", std::process::id()));
        assert_eq!(Settings::load(&path), Settings::default());
        for (fullscreen, widescreen) in [(true, false), (false, true), (true, true)] {
            let mut settings = Settings {
                display: Display {
                    fullscreen,
                    widescreen,
                    full_music: !widescreen,
                },
                ..Default::default()
            };
            let (pad, button) = (Device::Gamepad, Source::Button(3));
            settings.bindings.bind(pad, Control::B, button, widescreen);
            settings.save(&path).unwrap();
            assert_eq!(Settings::load(&path), settings);
        }
        // Files from before the controls and the music setting.
        std::fs::write(&path, r#"{"fullscreen": true}"#).unwrap();
        let old = Settings::load(&path);
        assert!(old.display.fullscreen && old.display.full_music);
        assert!(old.bindings == Bindings::default());
        for damaged in ["", "{", "[]", "7", r#"{"fullscreen": 3, "controls": 4}"#] {
            std::fs::write(&path, damaged).unwrap();
            assert_eq!(Settings::load(&path), Settings::default());
        }
        std::fs::remove_file(path).unwrap();
    }
}
