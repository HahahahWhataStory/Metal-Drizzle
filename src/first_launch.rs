//! Asks for the cartridge image when the game starts for the first time.
use crate::assets;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::path::{Path, PathBuf};

const TITLE: &str = "Metal Drizzle";
const WELCOME: &str = "Metal Drizzle takes its graphics, maps and sound from your own copy of \
    Metal Storm.\n\nPlease choose your cartridge image of the USA release. Its name usually ends \
    in .nes. The game needs it only once.";
const AGAIN: &str = "Press OK to choose another file.";

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let named = |e: String| format!("{} cannot be used.\n\n{e}", path.display());
    let data = match std::fs::read(path) {
        _ if path.is_dir() => Err("This is a folder, not a file.".to_string()),
        Ok(data) => Ok(data),
        Err(e) => Err(format!("The file cannot be read: {e}.")),
    };
    let data = data.map_err(named)?;
    assets::check(&data).map_err(named)?;
    Ok(data)
}

/// Let the player choose until the file is right, or until they give up.
pub fn choose() -> Result<Vec<u8>, String> {
    let message = |level, text: &str| {
        let dialog = MessageDialog::new()
            .set_level(level)
            .set_title(TITLE)
            .set_description(text)
            .set_buttons(MessageButtons::OkCancel);
        dialog.show() == MessageDialogResult::Ok
    };
    ask(
        || message(MessageLevel::Info, WELCOME),
        || {
            let dialog =
                FileDialog::new().set_title("Choose your Metal Storm (USA) cartridge image");
            // macOS would gray out other files without saying why.
            let dialog = if cfg!(target_os = "macos") {
                dialog
            } else {
                let images = dialog.add_filter("NES cartridge images", &["nes", "NES"]);
                images.add_filter("All files", &["*"])
            };
            dialog.pick_file()
        },
        |why| message(MessageLevel::Error, &format!("{why}\n\n{AGAIN}")),
    )
}
fn ask(
    welcome: impl FnOnce() -> bool,
    mut pick: impl FnMut() -> Option<PathBuf>,
    mut explain: impl FnMut(&str) -> bool,
) -> Result<Vec<u8>, String> {
    let mut go_on = welcome();
    while go_on {
        let Some(path) = pick() else {
            break;
        };
        match read(&path) {
            Ok(data) => return Ok(data),
            Err(why) => go_on = explain(&why),
        }
    }
    Err(
        "The first launch needs your Metal Storm (USA) cartridge image, and none was chosen. \
        You can also give its path on the command line."
            .into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explains_until_the_player_gives_up() {
        let folder = std::env::temp_dir();
        let wrong = folder.join(format!("drizzle-{}.nes", std::process::id()));
        std::fs::write(&wrong, b"PK\x03\x04").unwrap();
        let missing = folder.join("drizzle-missing.nes");
        let mut files = vec![folder, missing, wrong.clone()];
        let mut said = Vec::new();
        let result = ask(
            || true,
            || files.pop(),
            |why| {
                said.push(why.to_string());
                true
            },
        );
        std::fs::remove_file(wrong).unwrap();
        assert!(result.unwrap_err().contains("none was chosen"));
        assert!(said[0].contains("ZIP"), "{said:?}");
        assert!(said[1].contains("cannot be read"));
        assert!(said[2].contains("folder"));
        assert!(ask(|| false, || panic!(), |_| panic!()).is_err());
        let gave_up = ask(|| true, || Some("missing".into()), |_| false);
        assert!(gave_up.is_err());
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn accepts_the_cartridge() {
        let rom = "../Metal Storm (USA).nes";
        assert!(ask(|| true, || Some(rom.into()), |why| panic!("{why}")).is_ok());
    }
}
