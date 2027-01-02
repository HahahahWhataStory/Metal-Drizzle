//! Asks for the cartridge image when the game starts for the first time.
use crate::assets;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

const TITLE: &str = "Metal Drizzle";
const WELCOME: &str = "Metal Drizzle takes its graphics, maps and sound from your own copy of \
    Metal Storm.\n\nPlease choose your cartridge image of the USA release. Its name usually ends \
    in .nes, or in .zip if it is compressed. The game needs it only once.";
const AGAIN: &str = "Press OK to choose another file.";

/// More than any cartridge image holds, so that a broken archive cannot fill the memory.
const LARGEST: u64 = 1 << 24;

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    read_image(path).map_err(|e| format!("{} cannot be used.\n\n{e}", path.display()))
}
fn read_image(path: &Path) -> Result<Vec<u8>, String> {
    let mut data = match std::fs::read(path) {
        _ if path.is_dir() => return Err("This is a folder, not a file.".into()),
        Ok(data) => data,
        Err(e) => return Err(format!("The file cannot be read: {e}.")),
    };
    if data.starts_with(b"PK\x03\x04") {
        data = unzip(&data).ok_or("This ZIP archive has no readable .nes file in it.")?;
    }
    assets::check(&data)?;
    Ok(data)
}
/// The right cartridge image in an archive, or else the first one.
fn unzip(archive: &[u8]) -> Option<Vec<u8>> {
    let mut archive = ZipArchive::new(Cursor::new(archive)).ok()?;
    let mut first = None;
    for i in 0..archive.len() {
        let Ok(file) = archive.by_index(i) else {
            continue;
        };
        if !file
            .name()
            .is_ok_and(|n| n.to_lowercase().ends_with(".nes"))
        {
            continue;
        }
        let mut image = Vec::new();
        if file.take(LARGEST).read_to_end(&mut image).is_err() {
            continue;
        }
        if assets::check(&image).is_ok() {
            return Some(image);
        }
        first.get_or_insert(image);
    }
    first
}

/// Extract the assets without a window, for a launcher. It reads these lines.
pub fn prepare(folder: &Path, rom: Option<&Path>) -> Result<(), String> {
    let progress = |done: f32, text: &str| println!("progress {done} {text}");
    progress(0.01, "Checking your copy");
    let rom = rom.map(read_image).transpose().inspect_err(|why| {
        let words: Vec<&str> = why.split_whitespace().collect();
        println!("wrong-input game {}", words.join(" "));
    })?;
    assets::prepare(folder, rom, progress)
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
                let images =
                    dialog.add_filter("NES cartridge images", &["nes", "NES", "zip", "ZIP"]);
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
    fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in files {
            let options = zip::write::SimpleFileOptions::default();
            archive.start_file(*name, options).unwrap();
            archive.write_all(data).unwrap();
        }
        archive.finish().unwrap().into_inner()
    }
    #[test]
    fn finds_images_in_archives() {
        let archive = zipped(&[
            ("read.txt", b"no"),
            ("a/Game.NES", b"one"),
            ("b.nes", b"two"),
        ]);
        assert_eq!(unzip(&archive).unwrap(), b"one");
        assert!(unzip(&zipped(&[("read.txt", b"no")])).is_none());
        assert!(unzip(&archive[..40]).is_none());
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn accepts_the_cartridge() {
        let rom = "../Metal Storm (USA).nes";
        assert!(ask(|| true, || Some(rom.into()), |why| panic!("{why}")).is_ok());
        let rom = std::fs::read(rom).unwrap();
        let archive = zipped(&[("other.nes", b"other"), ("storm.nes", &rom)]);
        assert!(unzip(&archive).unwrap() == rom);
    }
}
