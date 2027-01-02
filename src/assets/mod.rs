//! The game's assets. The first launch converts the cartridge into a folder of
//! maps, pictures, text and JSON. Later launches read only that folder.
mod extract;
mod json;
mod music;
mod objects;
mod pictures;
mod source;
mod stages;
mod text;

use crate::ram::*;
use crate::{
    data::{Content, from_stages},
    machine::Machine,
    tables::{self, Table},
};
use json::Node;
use pictures::{CHR, Look};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const PRG: usize = 0x20000;
const ROM: &str = "0c38fe5bf1d049b868f4d746cf804b18852ad8b2724c58603bed85e22418c0d6";
/// The same without the sixteen bytes that emulators add in front.
const CARTRIDGE: &str = "2fbbc465fc239b483cb89582f75451b21276d97868d67f3d8d89c2269fec5e37";
const MUSIC: &str = "sound/music.txt";
/// Raise this when the extracted files change, so that launchers extract them again.
const VERSION: &str = "1";
/// What `prepare` adds to the folder: the version above and the cartridge image,
/// so that a later version can extract again without asking for it.
const VERSION_FILE: &str = "version.txt";
const KEPT_ROM: &str = "cartridge.nes";

/// Explain what is wrong with a file that is not the expected cartridge image.
pub fn check(rom: &[u8]) -> Result<(), String> {
    let hash = |data: &[u8]| format!("{:x}", Sha256::digest(data));
    let found = hash(rom);
    if found == ROM {
        return Ok(());
    }
    let size = 16 + PRG + CHR;
    Err(match rom {
        [] => "The file is empty.".into(),
        [b'P', b'K', ..] => {
            "This is a ZIP archive. Unpack it first, then choose the .nes file inside.".into()
        }
        [b'7', b'z', 0xbc, ..] | [b'R', b'a', b'r', b'!', ..] | [0x1f, 0x8b, ..] => {
            "This is a compressed archive. Unpack it first, then choose the .nes file inside."
                .into()
        }
        _ if hash(rom) == CARTRIDGE => "This is the right game, but the file lacks the 16-byte \
            header that .nes files start with. Choose a dump in the iNES format."
            .into(),
        [b'N', b'E', b'S', 0x1a, prg, chr, ..] if rom.len() >= 16 => {
            let (prg, chr) = (usize::from(*prg) * 16, usize::from(*chr) * 8);
            if (prg, chr) != (PRG / 1024, CHR / 1024) {
                format!(
                    "This is an NES game, but not Metal Storm (USA). It has {prg} KB of program \
                    and {chr} KB of graphics instead of {} and {}.",
                    PRG / 1024,
                    CHR / 1024
                )
            } else if rom.len() != size {
                let problem = if rom.len() < size {
                    "incomplete"
                } else {
                    "too long"
                };
                format!(
                    "The file is {problem}. It has {} bytes instead of {size}, so the dump is \
                    probably damaged.",
                    rom.len()
                )
            } else if hash(&rom[16..]) == CARTRIDGE {
                "This is the right game, but the header at the start of the file differs from \
                the known dump. Choose an unmodified dump."
                    .into()
            } else {
                format!(
                    "The file has the right size, but its content is not the original Metal Storm \
                    (USA). It may be another game, the Japanese release, a modified or translated \
                    version, or a damaged dump.\n\nExpected SHA-256:\n{ROM}\n\nThis file:\n{found}"
                )
            }
        }
        _ => "This is not an NES cartridge image in the iNES format.".into(),
    })
}

pub fn from_rom(rom: &[u8]) -> Result<Content, String> {
    check(rom)?;
    let (prg, chr) = rom[16..].split_at(PRG);
    Ok(extract::Cartridge(prg).content(chr))
}

/// The assets folder. Errors name the file they come from.
struct Files {
    root: PathBuf,
}
impl Files {
    fn error(&self, path: &str, what: impl std::fmt::Display) -> String {
        format!("{}: {what}", self.root.join(path).display())
    }
    fn write(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        let file = self.root.join(path);
        std::fs::create_dir_all(file.parent().unwrap_or(&self.root))
            .and_then(|()| std::fs::write(&file, data))
            .map_err(|e| self.error(path, e))
    }
    fn json(&mut self, path: &str, value: &Value) -> Result<(), String> {
        self.write(path, json::write(value).as_bytes())
    }
    fn read<T>(
        &self,
        path: &str,
        parse: impl FnOnce(&[u8]) -> Result<T, String>,
    ) -> Result<T, String> {
        let data = std::fs::read(self.root.join(path)).map_err(|e| self.error(path, e))?;
        parse(&data).map_err(|e| self.error(path, e))
    }
    fn read_text<T>(
        &self,
        path: &str,
        parse: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        self.read(path, |data| {
            parse(std::str::from_utf8(data).map_err(|e| e.to_string())?)
        })
    }
    fn read_json<T>(
        &self,
        path: &str,
        parse: impl FnOnce(&Node) -> Result<T, String>,
    ) -> Result<T, String> {
        self.read(path, |data| {
            let value = serde_json::from_slice(data).map_err(|e| e.to_string())?;
            parse(&Node::new(&value))
        })
    }
    /// The files with an extension, without hidden ones.
    fn list(&self, folder: &str, extension: &str) -> Result<Vec<String>, String> {
        let entries = std::fs::read_dir(self.root.join(folder));
        let entries = entries.map_err(|e| self.error(folder, e))?;
        let names = entries.filter_map(|e| e.ok()?.file_name().into_string().ok());
        let wanted = |name: &String| {
            !name.starts_with('.') && Path::new(name).extension().is_some_and(|e| e == extension)
        };
        let mut paths: Vec<String> = names
            .filter(wanted)
            .map(|name| format!("{folder}/{name}"))
            .collect();
        paths.sort();
        Ok(paths)
    }
}

/// The plain tables by file. The stage files cover some of them.
fn table_files() -> Vec<(&'static str, Vec<usize>)> {
    let mut files: Vec<(&str, Vec<usize>)> = Vec::new();
    for (i, (file, ..)) in tables::NAMES.iter().enumerate() {
        if from_stages(Table(i)) {
            continue;
        }
        match files.iter_mut().find(|f| f.0 == *file) {
            Some((_, list)) => list.push(i),
            None => files.push((file, vec![i])),
        }
    }
    files
}
fn save_tables(content: &Content, files: &mut Files) -> Result<(), String> {
    for (file, list) in table_files() {
        let tables = list.iter().map(|&i| {
            let values = content.tables[i].as_slice();
            (tables::NAMES[i].1.to_string(), values.into())
        });
        let tables: Map<String, Value> = tables.collect();
        files.json(&format!("tables/{file}.json"), &tables.into())?;
    }
    Ok(())
}
fn load_tables(content: &mut Content, files: &Files) -> Result<(), String> {
    content.tables = vec![Vec::new(); tables::NAMES.len()];
    for (file, list) in table_files() {
        files.read_json(&format!("tables/{file}.json"), |node| {
            for i in list {
                let (_, name, size) = tables::NAMES[i];
                let table = node.get(name)?;
                let values: Vec<u8> = table.numbers()?;
                if values.len() != size {
                    let count = values.len();
                    return Err(table.error(format!("expected {size} values, got {count}")));
                }
                content.tables[i] = values;
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Tile banks and palettes of the first stage that uses each block set. The
/// program picks the banks, so this asks a running game.
fn looks(content: &Content) -> Result<Vec<Look>, String> {
    let find = |set| {
        let entry = content.stages.iter().position(|s| s.block_set == set);
        let entry = entry.ok_or_else(|| format!("no stage uses block set {set}"))?;
        let mut game = Machine::new(content)?;
        game.select_stage(entry as u8);
        for _ in 0..240 {
            game.frame(0)?;
        }
        Ok(Look {
            banks: [game.hw.ram[CHR_BANKS], game.hw.ram[CHR_BANKS + 1]],
            palettes: content.stages[entry].palettes,
        })
    };
    (0..content.block_sets.len()).map(find).collect()
}

fn save(content: &Content, folder: &Path) -> Result<(), String> {
    let root = folder.into();
    let files = &mut Files { root };
    stages::save(content, &looks(content)?, files)?;
    objects::save(content, files)?;
    files.write(MUSIC, music::write(&content.music).as_bytes())?;
    text::save(content, files)?;
    pictures::save(content, files)?;
    save_tables(content, files)
}
fn load(folder: &Path) -> Result<Content, String> {
    let root = folder.into();
    let files = &Files { root };
    let mut content = Content::default();
    stages::load(&mut content, files)?;
    objects::load(&mut content, files)?;
    content.music = files.read_text(MUSIC, music::read)?;
    text::load(&mut content, files)?;
    pictures::load(&mut content, files)?;
    load_tables(&mut content, files)?;
    Ok(content)
}

fn beside(folder: &Path, name: &str) -> PathBuf {
    PathBuf::from(format!("{}.{name}", folder.display()))
}

/// Extract the folder ahead of the first launch, unless it is up to date. Without
/// a cartridge image, this uses the one kept last time.
pub fn prepare(
    folder: &Path,
    rom: Option<Vec<u8>>,
    progress: impl Fn(f32, &str),
) -> Result<(), String> {
    let version = std::fs::read_to_string(folder.join(VERSION_FILE));
    if version.is_ok_and(|v| v.trim() == VERSION) && load(folder).is_ok() {
        progress(1.0, "Already built");
        return Ok(());
    }
    let rom = rom.or_else(|| std::fs::read(folder.join(KEPT_ROM)).ok());
    let rom = rom.ok_or("Setting up the game needs your Metal Storm (USA) cartridge image.")?;
    let content = from_rom(&rom)?;
    progress(0.1, "Extracting graphics, maps and sound");
    let (partial, old) = (beside(folder, "partial"), beside(folder, "old"));
    // An earlier run may have been stopped halfway.
    let _ = std::fs::remove_dir_all(&partial);
    save(&content, &partial)?;
    let root = partial.clone();
    let files = &mut Files { root };
    files.write(KEPT_ROM, &rom)?;
    files.write(VERSION_FILE, VERSION.as_bytes())?;
    progress(0.8, "Checking the extracted files");
    load(&partial)?;
    // The player may have edited the previous files, so set them aside.
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    if folder.exists() {
        let _ = std::fs::remove_dir_all(&old);
        std::fs::rename(folder, &old).map_err(failed)?;
    }
    std::fs::rename(&partial, folder).map_err(failed)?;
    progress(1.0, "Ready to play");
    Ok(())
}

/// Load the folder. If it does not exist, create it from the cartridge.
pub fn open(
    folder: &Path,
    rom: impl FnOnce() -> Result<Vec<u8>, String>,
) -> Result<Content, String> {
    let empty = std::fs::read_dir(folder).map_or(true, |mut files| files.next().is_none());
    if empty {
        let data = rom()?;
        // Move the folder into place once complete, so that an interrupted
        // launch starts over.
        let partial = beside(folder, "partial");
        save(&from_rom(&data)?, &partial)?;
        let _ = std::fs::remove_dir(folder);
        std::fs::rename(&partial, folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        println!("Extracted the game's assets to {}", folder.display());
    }
    load(folder).map_err(|e| {
        let old = folder.join("stages/maps.bin").exists();
        let why = if old { "This folder comes from an earlier version. " } else { "" };
        format!("{e}\n{why}To extract the originals again, move the assets folder away and start with the cartridge image.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cartridge() -> Result<Vec<u8>, String> {
        std::fs::read("../Metal Storm (USA).nes").map_err(|e| e.to_string())
    }

    fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("drizzle-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn rejects_wrong_cartridge() {
        let mut image = vec![0; 393232];
        let why = |image: &[u8]| check(image).unwrap_err();
        assert!(from_rom(&image).is_err());
        assert!(why(&image).contains("not an NES"));
        image[..6].copy_from_slice(b"NES\x1a\x08\x20");
        assert!(why(&image).contains("SHA-256"));
        assert!(why(&image[1..]).contains("not an NES"));
        assert!(why(&image[..3000]).contains("incomplete"));
        image.push(0);
        assert!(why(&image).contains("too long"));
        image[4] = 2;
        assert!(why(&image).contains("has 32 KB of program and 256 KB"));
        assert!(why(b"PK\x03\x04").contains("ZIP"));
        assert!(why(b"7z\xbc\xaf").contains("archive"));
        assert!(why(b"NES\x1a").contains("not an NES"));
        assert!(why(b"").contains("empty"));
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn recognizes_the_cartridge_with_another_header() {
        let mut rom = cartridge().unwrap();
        check(&rom).unwrap();
        assert!(check(&rom[16..]).unwrap_err().contains("lacks the 16-byte"));
        rom[9] ^= 1;
        assert!(check(&rom).unwrap_err().contains("header"));
        rom[1000] ^= 1;
        assert!(check(&rom).unwrap_err().contains("SHA-256"));
    }
    #[test]
    fn needs_the_cartridge_only_at_first() {
        let e = open(&folder("first"), || Err("first launch".into()));
        assert!(e.err().unwrap().contains("first launch"));
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn first_launch_converts_everything() {
        let path = folder("convert");
        let original = from_rom(&cartridge().unwrap()).unwrap();
        let first = open(&path, cartridge).unwrap();
        // Later launches never touch the cartridge.
        let later = open(&path, || panic!()).unwrap();
        for content in [first, later] {
            macro_rules! same {
                ($($field:ident)*) => {$(
                    assert!(content.$field == original.$field, stringify!($field));
                )*};
            }
            same!(tables stages block_sets events paths sprites objects effects effect_frames);
            same!(movements movement_list aim music scenes screens demos chr);
            assert!(content == original);
        }
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn prepares_only_when_needed() {
        let path = folder("prepare");
        let run = |rom| {
            let last = std::cell::RefCell::new(String::new());
            prepare(&path, rom, |_, text| *last.borrow_mut() = text.into())?;
            Ok::<_, String>(last.into_inner())
        };
        assert!(run(None).unwrap_err().contains("cartridge image"));
        // Left behind by a run that was stopped.
        std::fs::create_dir_all(beside(&path, "partial").join("stages/99.tmj")).unwrap();
        assert_eq!(run(Some(cartridge().unwrap())).unwrap(), "Ready to play");
        assert!(!path.join("stages/99.tmj").exists());
        assert_eq!(run(None).unwrap(), "Already built");
        // Another version, and then a damaged file.
        for file in [VERSION_FILE, MUSIC] {
            std::fs::write(path.join(file), "0").unwrap();
            assert_eq!(run(None).unwrap(), "Ready to play");
            let old = std::fs::read(beside(&path, "old").join(file)).unwrap();
            assert_eq!(old, b"0");
        }
        assert!(open(&path, || panic!()).is_ok());
        std::fs::remove_dir_all(beside(&path, "old")).unwrap();
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn damaged_files_are_named() {
        let path = folder("damaged");
        open(&path, cartridge).unwrap();
        let damage = |name: &str, from: &str, to: &str| {
            let file = path.join(name);
            let good = std::fs::read_to_string(&file).unwrap();
            assert!(good.contains(from), "{name} has no {from}");
            std::fs::write(&file, good.replacen(from, to, 1)).unwrap();
            let e = load(&path).err().unwrap_or_default();
            std::fs::write(&file, good).unwrap();
            assert!(e.contains(name), "{name}: {e:?}");
            e
        };
        let map = "stages/01-stage-1-1.tmj";
        assert!(damage(map, "object ", "objekt ").contains("object 9"));
        damage(map, "\"source\": \"blocks/", "\"source\": \"blocks/9");
        damage(map, "\"palette_2\"", "\"palette_9\"");
        damage("stages/blocks/00.tsj", "\"id\": 0,", "\"id\": 1,");
        damage("stages/events.json", "\"from\": ", "\"from\": 9");
        damage(
            "sprites/03.json",
            "\"tile_banks\": [",
            "\"tile_banks\": [999, ",
        );
        damage("objects/objects.json", "\"sprite\": ", "\"sprite\": 9");
        assert!(damage("sound/music.txt", "\nsilence:", "\nsilent:").contains("silence"));
        assert!(damage("sound/music.txt", "\n  end", "\n  edn").contains("line"));
        assert!(damage("scenes/4-ending-staff.txt", "\ntext ", "\ntxet ").contains("line"));
        damage("screens/1-stage-intro.txt", "\nend", "");
        damage("screens/title-layout.json", "\"tiles\"", "\"tile\"");
        damage("demos/1.txt", "Right", "East");
        assert!(damage("tables/common.json", ": [", ": [1, ").contains("values"));
        std::fs::write(path.join("tiles/05.png"), b"not a picture").unwrap();
        assert!(load(&path).err().unwrap().contains("05.png"));
        std::fs::remove_dir_all(path).unwrap();
    }
    /// Any edit either loads or leads to a message.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn random_edits_never_crash() {
        let path = folder("edits");
        open(&path, cartridge).unwrap();
        let files = &Files { root: path.clone() };
        let mut names = Vec::new();
        for (folder, extension) in [
            ("stages", "tmj"),
            ("stages", "json"),
            ("stages/blocks", "tsj"),
            ("sprites", "json"),
            ("objects", "json"),
            ("sound", "txt"),
            ("scenes", "txt"),
            ("screens", "txt"),
            ("screens", "json"),
            ("demos", "txt"),
            ("tables", "json"),
        ] {
            names.extend(files.list(folder, extension).unwrap());
        }
        let mut seed = 1u32;
        let mut roll = |below: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize % below
        };
        let (mut loaded, mut refused) = (0, 0);
        for _ in 0..250 {
            let name = &names[roll(names.len())];
            let good = std::fs::read(path.join(name)).unwrap();
            let mut bad = good.clone();
            let digits: Vec<usize> = (0..bad.len())
                .filter(|&i| bad[i].is_ascii_digit())
                .collect();
            match roll(8) {
                0 => bad.truncate(roll(good.len())),
                1 => drop(bad.remove(roll(good.len()))),
                2 => bad[roll(good.len())] = b' ' + roll(95) as u8,
                3 => bad.insert(digits[roll(digits.len())], b'9'),
                _ => bad[digits[roll(digits.len())]] = b'0' + roll(10) as u8,
            }
            std::fs::write(path.join(name), bad).unwrap();
            match load(&path) {
                Ok(content) => {
                    let _ = Machine::new(&content);
                    loaded += 1;
                }
                Err(_) => refused += 1,
            }
            std::fs::write(path.join(name), good).unwrap();
        }
        assert!(
            loaded > 25 && refused > 25,
            "{loaded} loaded, {refused} refused"
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
