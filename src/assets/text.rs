//! Screens, scenes and demo recordings as text, with one command on each line.
use super::{
    Files,
    extract::{scene_args, screen_args},
    json::parse_hex,
    stages::colors,
};
use crate::{
    data::*,
    video::{GLYPHS, glyph},
};
use std::fmt::Write;

#[derive(Clone, Copy)]
enum Field {
    /// A fixed value that the command's name stands for.
    Is(u8),
    Byte,
    /// Two bytes, low byte first.
    Word,
    /// A place on one of the four screen pages.
    Place,
    /// Four colors, starting with the background.
    Colors,
    /// The number of a palette, which has its high bit set for fades.
    Palette(u8),
    Text,
}
use Field::*;
type Form = (u8, &'static str, &'static [Field]);

/// How one of the two script languages is written down.
struct Language {
    forms: &'static [Form],
    /// The tile that shows a 0. The other characters follow it.
    zero: u8,
    space: u8,
    /// Number of argument bytes, and whether text follows.
    args: fn(u8, u8) -> (u16, bool),
    help: &'static str,
}
const SCENE: Language = Language {
    forms: &[
        (0, "music", &[Is(16), Byte]),
        (0, "sound", &[Is(4), Byte]),
        (0, "show", &[Byte]),
        (0, "send", &[Byte, Byte]),
        (1, "wait", &[Word]),
        (2, "tiles", &[Byte, Byte]),
        (3, "fade", &[Byte, Byte]),
        (4, "box", &[Byte]),
        (5, "sprites", &[Byte]),
        (6, "palette", &[Palette(0), Colors]),
        (6, "fade-palette", &[Palette(128), Colors]),
        (7, "camera", &[Word, Word]),
        (8, "scroll", &[Byte, Byte, Byte, Byte, Byte, Byte]),
        (9, "text", &[Place, Text]),
        (10, "run", &[Byte]),
        (11, "run-wait", &[Byte, Byte]),
        (12, "picture-off", &[]),
        (13, "layout", &[Byte]),
        (14, "clear", &[Byte, Byte]),
        (15, "end", &[]),
    ],
    zero: 192,
    space: 0x7f,
    args: scene_args,
    help: "\
# wait FRAMES            hold the picture
# show N                 put the changes so far on the screen
# tiles SLOT BANK        choose a 1 KB tile bank, 64 to a picture in tiles/
# palette N COLORS       0-3 background, 4-7 sprites; fade-palette sets the
#                        colors that the next fade leads to
# text COLUMN,ROW \"...\"  write on the screen; a third number is the page
# sprites N, layout N    use a page from screens/
# clear PAGE TILE        fill a page with one tile
# run N                  start one of the program's own animations
",
};
const SCREEN: Language = Language {
    forms: &[
        (0, "music", &[Is(16), Byte]),
        (0, "sound", &[Is(4), Byte]),
        (0, "show", &[Byte]),
        (0, "send", &[Byte, Byte]),
        (1, "wait", &[Byte]),
        (2, "tiles", &[Byte, Byte]),
        (3, "fade", &[Byte, Byte]),
        (4, "scroll", &[Byte, Byte, Byte]),
        (5, "text", &[Place, Text]),
        (6, "add-variable", &[Word]),
        (7, "add", &[Text]),
        (8, "show-palette", &[Is(255)]),
        (8, "palette", &[Palette(0), Colors]),
        (8, "fade-palette", &[Palette(128), Colors]),
        (9, "add-character", &[Word]),
        (10, "picture-off", &[]),
        (11, "draw", &[Text]),
        (12, "draw-variable", &[Word]),
        (13, "draw-at", &[Place, Text]),
        (14, "clear", &[Byte, Byte]),
        (15, "end", &[]),
    ],
    zero: 224,
    space: 0x72,
    args: screen_args,
    help: "\
# wait FRAMES            hold the picture
# show N                 put the changes so far on the screen
# tiles SLOT BANK        choose a 1 KB tile bank, 64 to a picture in tiles/
# palette N COLORS       0-3 background, 4-7 sprites; fade-palette sets the
#                        colors that the next fade leads to
# text COLUMN,ROW \"...\"  write on the screen; a third number is the page
# add \"...\"              continue where the last text ended
# add-variable N         continue with a number from the game's memory
# draw, draw-at          the same, straight to the screen while it is off
# clear PAGE TILE        fill a page with one tile
",
};
const HEADER: &str = "\
# Text uses 0-9, A-Z and - ! . , ? ; : and spaces. Other tiles stand in braces
# as hexadecimal numbers: {27*22} is tile 27, 22 times.
#
";

fn write_text(text: &[u8], language: &Language) -> String {
    let mut out = String::new();
    let mut braces = false;
    for run in text.chunk_by(|a, b| a == b) {
        let glyph = run[0].checked_sub(language.zero);
        let letter = glyph.and_then(|g| GLYPHS.get(usize::from(g)));
        let letter = letter.or((run[0] == language.space).then_some(&b' '));
        if braces && letter.is_some() {
            out.push('}');
        }
        match letter {
            Some(&letter) => out.extend(run.iter().map(|_| char::from(letter))),
            None => {
                out.push(if braces { ' ' } else { '{' });
                let _ = write!(out, "{:02X}", run[0]);
                if run.len() > 1 {
                    let _ = write!(out, "*{}", run.len());
                }
            }
        }
        braces = letter.is_none();
    }
    if braces {
        out.push('}');
    }
    format!("\"{out}\"")
}
fn read_text(text: &str, language: &Language) -> Result<Vec<u8>, String> {
    let text = text.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
    let mut rest = text.ok_or("expected text in quotes")?;
    let mut tiles = Vec::new();
    while let Some(c) = rest.chars().next() {
        if c == '{' {
            let (inside, after) = rest[1..].split_once('}').ok_or("expected }")?;
            for word in inside.split_whitespace() {
                let (tile, count) = word.split_once('*').unwrap_or((word, "1"));
                let tile = u8::from_str_radix(tile, 16).ok().filter(|&t| t < 255);
                let count = count.parse().ok().filter(|c| (1..=64).contains(c));
                let (Some(tile), Some(count)) = (tile, count) else {
                    return Err(format!("{{{word}}} is not a tile"));
                };
                tiles.extend(std::iter::repeat_n(tile, count));
            }
            rest = after;
            continue;
        }
        let tile = match c {
            ' ' => Some(language.space),
            _ => u8::try_from(c).ok().and_then(glyph).and_then(|g| {
                let tile = usize::from(language.zero) + g;
                u8::try_from(tile).ok().filter(|&t| t < 255)
            }),
        };
        tiles.push(tile.ok_or_else(|| format!("there is no tile for {c}"))?);
        rest = &rest[c.len_utf8()..];
    }
    Ok(tiles)
}

fn write_command(command: &Command, language: &Language) -> Option<String> {
    let forms = language.forms.iter().filter(|f| f.0 == command.code);
    forms.into_iter().find_map(|(_, name, fields)| {
        let mut args = command.args.iter().copied();
        let mut line = name.to_string();
        for field in *fields {
            let word = match field {
                Is(value) => {
                    if args.next()? != *value {
                        return None;
                    }
                    continue;
                }
                Byte => args.next()?.to_string(),
                Word => u16::from_le_bytes([args.next()?, args.next()?]).to_string(),
                Place => {
                    let at = u16::from_be_bytes([args.next()?, args.next()?]);
                    let at = at.checked_sub(0x2000).filter(|a| *a < 0x1000)?;
                    let (column, row, page) = (at % 32, at / 32 % 32, at / 1024);
                    match page {
                        0 => format!("{column},{row}"),
                        _ => format!("{column},{row},{page}"),
                    }
                }
                Colors => colors([args.next()?, args.next()?, args.next()?, args.next()?]),
                Palette(high) => {
                    let n = args.next()?;
                    if n & 128 != *high {
                        return None;
                    }
                    (n & 127).to_string()
                }
                Text => write_text(command.text.as_ref()?, language),
            };
            let _ = write!(line, " {word}");
        }
        args.next().is_none().then_some(line)
    })
}
fn read_command(line: &str, language: &Language) -> Result<Command, String> {
    let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
    let form = language.forms.iter().find(|f| f.1 == name);
    let (code, _, fields) = form.ok_or_else(|| format!("unknown command {name}"))?;
    let mut rest = rest.trim();
    let mut args = Vec::new();
    let mut text = None;
    for field in *fields {
        let mut word = || {
            let (word, after) = rest.split_once(' ').unwrap_or((rest, ""));
            rest = after.trim_start();
            if word.is_empty() {
                Err(format!("{name} needs more values"))
            } else {
                Ok(word)
            }
        };
        match field {
            Is(value) => args.push(*value),
            Byte => args.push(number(word()?, 255)? as u8),
            Word => args.extend((number(word()?, 65535)? as u16).to_le_bytes()),
            Place => {
                let word = word()?;
                let parts: Vec<&str> = word.split(',').collect();
                let (column, row, page) = match parts[..] {
                    [column, row] => (column, row, "0"),
                    [column, row, page] => (column, row, page),
                    _ => return Err(format!("expected COLUMN,ROW, got {word}")),
                };
                let at = number(column, 31)? + 32 * number(row, 31)? + 1024 * number(page, 3)?;
                args.extend((0x2000 + at as u16).to_be_bytes());
            }
            Colors => {
                for color in [word()?, word()?, word()?, word()?].into_iter().rev() {
                    match parse_hex(color)?[..] {
                        [color] => args.push(color),
                        _ => return Err(format!("{color} is not a color")),
                    }
                }
            }
            Palette(high) => args.push(number(word()?, 7)? as u8 | high),
            Text => text = Some(read_text(std::mem::take(&mut rest), language)?),
        }
    }
    if !rest.is_empty() {
        return Err(format!("{name} does not take \"{rest}\""));
    }
    let first = args.first().copied().unwrap_or(0);
    if (language.args)(*code, first) != (args.len() as u16, text.is_some()) {
        return Err(format!("{name} does not take {first} as its first value"));
    }
    Ok(Command {
        code: *code,
        args,
        text,
    })
}
fn number(word: &str, most: usize) -> Result<usize, String> {
    let number = word.parse().ok().filter(|&n| n <= most);
    number.ok_or_else(|| format!("expected a number up to {most}, got {word}"))
}

fn write_script(script: &Script, language: &Language) -> Result<String, String> {
    let mut out = format!("{}{HEADER}\n", language.help);
    for command in script {
        let line = write_command(command, language);
        out.push_str(&line.ok_or_else(|| format!("cannot write {command:?}"))?);
        out.push('\n');
    }
    Ok(out)
}
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let lines = text.lines().zip(1..).map(|(line, n)| (n, line.trim()));
    lines.filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
}
fn read_script(text: &str, language: &Language) -> Result<Script, String> {
    lines(text)
        .map(|(n, line)| read_command(line, language).map_err(|e| format!("line {n}: {e}")))
        .collect()
}

/// Buttons in the order of their bits.
const BUTTONS: [&str; 8] = ["A", "B", "Select", "Start", "Up", "Down", "Left", "Right"];
fn write_demo(demo: &[u8]) -> String {
    let mut out =
        "# Buttons, and for how many steps of eight frames they are held.\n\n".to_string();
    for run in demo.chunk_by(|a, b| a == b) {
        let held = (0..8).filter(|b| run[0] >> b & 1 != 0).map(|b| BUTTONS[b]);
        let held: Vec<_> = held.collect();
        let held = if held.is_empty() {
            "-".into()
        } else {
            held.join("+")
        };
        let _ = writeln!(out, "{held} {}", run.len());
    }
    out
}
fn read_demo(text: &str) -> Result<Vec<u8>, String> {
    let mut demo = Vec::new();
    for (n, line) in lines(text) {
        let bad = |e: String| format!("line {n}: {e}");
        let (held, steps) = line
            .split_once(' ')
            .ok_or_else(|| bad("expected a length".into()))?;
        let mut buttons = 0;
        for name in held.split('+').filter(|&name| name != "-") {
            let bit = BUTTONS.iter().position(|b| *b == name);
            buttons |= 1 << bit.ok_or_else(|| bad(format!("unknown button {name}")))?;
        }
        demo.extend(std::iter::repeat_n(
            buttons,
            number(steps.trim(), 256).map_err(bad)?,
        ));
    }
    if demo.len() > 256 {
        return Err(format!("a demo has at most 256 steps, got {}", demo.len()));
    }
    Ok(demo)
}

fn scripts() -> impl Iterator<Item = (bool, String, &'static Language)> {
    let scenes = SCENES.iter().enumerate();
    let scenes = scenes.map(|(n, name)| (true, format!("scenes/{}-{name}.txt", n + 1), &SCENE));
    let screens = SCREENS.iter().enumerate();
    scenes.chain(screens.map(|(n, name)| (false, format!("screens/{}-{name}.txt", n + 1), &SCREEN)))
}
fn demo_path(n: usize) -> String {
    format!("demos/{}.txt", n + 1)
}

pub fn save(content: &Content, files: &mut Files) -> Result<(), String> {
    let all = content.scenes.iter().chain(&content.screens);
    for (script, (_, path, language)) in all.zip(scripts()) {
        let text = write_script(script, language).map_err(|e| format!("{path}: {e}"))?;
        files.write(&path, text.as_bytes())?;
    }
    for (n, demo) in content.demos.iter().enumerate() {
        files.write(&demo_path(n), write_demo(demo).as_bytes())?;
    }
    Ok(())
}
pub fn load(content: &mut Content, files: &Files) -> Result<(), String> {
    for (scene, path, language) in scripts() {
        let script = files.read_text(&path, |text| read_script(text, language))?;
        // The scenes run on into the next file, except for the last one.
        let last = content.scenes.len() + 1 == SCENES.len();
        if (!scene || last) && script.last().is_none_or(|c| c.code != 15) {
            return Err(files.error(&path, "the last command has to be \"end\""));
        }
        if scene {
            &mut content.scenes
        } else {
            &mut content.screens
        }
        .push(script);
    }
    for (n, demo) in content.demos.iter_mut().enumerate() {
        *demo = files.read_text(&demo_path(n), read_demo)?;
    }
    Ok(())
}
