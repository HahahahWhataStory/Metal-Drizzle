//! Music and sound effects as text. Each phrase is a list of words.
use crate::data::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const NOTES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// Octave of the lowest notes.
const OCTAVE: u8 = 2;
/// Marks the four notes that reach into the next octave.
const REACH: char = '+';
const CHANNELS: [&str; 4] = ["pulse1", "pulse2", "triangle", "noise"];
/// The phrase of every channel that a song leaves out.
const SILENCE: &str = "silence";
const COMMANDS: [(u8, &str); 11] = [
    (0, "volume"),
    (1, "sweep"),
    (2, "detune"),
    (3, "timer"),
    (4, "signal"),
    (6, "end"),
    (7, "hold"),
    (8, "level"),
    (9, "rest"),
    (10, "transpose"),
    (12, "vibrato"),
];
const DECAY: u8 = 13;

const HEADER: &str = "\
# Songs and sound effects.
#
# A song names the phrase that each channel starts with. Channels that it leaves
# out play the phrase \"silence\". A phrase runs on into the next one unless it ends with \"end\", \"hold\" or \"jump\". \"call\" plays
# another phrase as far as its \"end\" and then comes back.
#
# \"length 12\" makes each following note or rest last 12 frames. C4+ is the C
# above C4, written from the octave below. Noise has sounds from x0 to xF in
# place of notes. Values of the other commands are for the sound chip.
";

fn note_name(note: u8) -> String {
    let (step, octave) = (usize::from(note & 15), OCTAVE + (note >> 4));
    let reach = if step >= 12 { "+" } else { "" };
    format!("{}{octave}{reach}", NOTES[step % 12])
}
fn parse_note(word: &str) -> Option<u8> {
    if let Some(noise) = word.strip_prefix('x') {
        let (sound, high) = noise.split_once('/').unwrap_or((noise, "0"));
        let sound = u8::from_str_radix(sound, 16).ok().filter(|&s| s < 16)?;
        return Some(high.parse::<u8>().ok().filter(|&h| h < 8)? << 4 | sound);
    }
    let (word, reach) = match word.strip_suffix(REACH) {
        Some(word) => (word, 12),
        None => (word, 0),
    };
    let split = word.find(|c: char| c.is_ascii_digit())?;
    let step = NOTES.iter().position(|n| *n == &word[..split])? as u8 + reach;
    let octave = word[split..].parse::<u8>().ok()?.checked_sub(OCTAVE)?;
    (step < 16 && octave < 8).then_some(octave << 4 | step)
}

/// Events that only the noise channel plays.
fn noise(music: &Music) -> BTreeSet<usize> {
    let reach = |channels: std::ops::Range<usize>| {
        let mut seen = BTreeSet::new();
        let mut todo: Vec<usize> = music
            .songs
            .iter()
            .flat_map(|s| s[channels.clone()].to_vec())
            .collect();
        while let Some(mut at) = todo.pop() {
            while at < music.events.len() && seen.insert(at) {
                match music.events[at] {
                    Event::Jump(to) => at = to,
                    Event::Call(to) => {
                        todo.push(to);
                        at += 1;
                    }
                    Event::Command(6 | 7, _) => break,
                    _ => at += 1,
                }
            }
        }
        seen
    };
    &reach(3..4) - &reach(0..3)
}

pub fn write(music: &Music) -> String {
    let mut targets: BTreeSet<usize> = music.songs.iter().flatten().copied().collect();
    targets.extend(music.events.iter().filter_map(|e| match e {
        Event::Call(to) | Event::Jump(to) => Some(*to),
        _ => None,
    }));
    let mut names: BTreeMap<usize, String> = BTreeMap::new();
    for (n, song) in music.songs.iter().enumerate() {
        for (channel, start) in CHANNELS.iter().zip(song) {
            let silent = matches!(music.events[*start], Event::Command(6 | 7, _))
                && !names.values().any(|n| n == SILENCE);
            let name = if silent {
                SILENCE.into()
            } else {
                format!("song{n}-{channel}")
            };
            names.entry(*start).or_insert(name);
        }
    }
    for (n, &event) in targets.iter().enumerate() {
        names.entry(event).or_insert(format!("phrase{n}"));
    }
    let noise = noise(music);
    let mut out = HEADER.to_string();
    for (n, song) in music.songs.iter().enumerate() {
        let _ = write!(out, "\nsong {n}:");
        for (channel, start) in CHANNELS.iter().zip(song) {
            if names[start] != SILENCE {
                let _ = write!(out, " {channel}={}", names[start]);
            }
        }
    }
    out.push('\n');
    let mut column = 0;
    for (i, event) in music.events.iter().enumerate() {
        if let Some(name) = names.get(&i) {
            let _ = write!(out, "\n\n{name}:");
            column = 80;
        }
        let words = match event {
            Event::Note(n) if noise.contains(&i) && *n >= 16 => format!("x{:X}/{}", n & 15, n >> 4),
            Event::Note(n) if noise.contains(&i) => format!("x{n:X}"),
            Event::Note(n) => note_name(*n),
            Event::Length(frames) => format!("length {frames}"),
            Event::Call(to) => format!("call {}", names[to]),
            Event::Jump(to) => format!("jump {}", names[to]),
            Event::Command(DECAY, args) => match args[..] {
                [_, rate] => format!("decay {rate}"),
                _ => "decay off".into(),
            },
            Event::Command(code, args) => {
                let name = COMMANDS
                    .iter()
                    .find(|c| c.0 == *code)
                    .map_or("end", |c| c.1);
                args.iter()
                    .fold(name.to_string(), |s, a| format!("{s} {a}"))
            }
        };
        // Settings read best at the start of a line.
        let setting = !matches!(event, Event::Note(_) | Event::Command(9, _));
        let after = i.checked_sub(1).map(|p| &music.events[p]);
        let after_note = matches!(after, Some(Event::Note(_) | Event::Command(9, _)));
        if column + words.len() > 76 || setting && after_note {
            out.push_str("\n ");
            column = 1;
        }
        let _ = write!(out, " {words}");
        column += words.len() + 1;
    }
    out.push('\n');
    out
}

pub fn read(text: &str) -> Result<Music, String> {
    let mut music = Music::default();
    let mut songs = Vec::new();
    let mut phrases = BTreeMap::new();
    // Names may appear before their phrase, so they are looked up at the end.
    let mut links: Vec<(usize, &str, usize)> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let number = number + 1;
        let bad = |what: String| format!("line {number}: {what}");
        // Sharps also use this sign, but never at the start of a word.
        let comment = line.find(" # ").map_or(line, |i| &line[..i]);
        let line = if line.starts_with('#') { "" } else { comment };
        if let Some(song) = line.strip_prefix("song ") {
            let (n, channels) = song
                .split_once(':')
                .ok_or_else(|| bad("expected \":\"".into()))?;
            if n.parse() != Ok(songs.len()) {
                return Err(bad(format!("expected song {}", songs.len())));
            }
            let mut starts = [SILENCE; 4];
            for word in channels.split_whitespace() {
                let (channel, name) = word.split_once('=').unwrap_or((word, ""));
                let channel = CHANNELS.iter().position(|c| *c == channel);
                starts[channel.ok_or_else(|| bad(format!("unknown channel in {word}")))?] = name;
            }
            songs.push((number, starts));
            continue;
        }
        let mut words = line.split_whitespace().peekable();
        while let Some(word) = words.next() {
            if let Some(name) = word.strip_suffix(':') {
                if phrases.insert(name, music.events.len()).is_some() {
                    return Err(bad(format!("{name} appears twice")));
                }
                continue;
            }
            if word == "decay" && words.next_if_eq(&"off").is_some() {
                music.events.push(Event::Command(DECAY, vec![0]));
                continue;
            }
            if let "call" | "jump" = word {
                links.push((music.events.len(), words.next().unwrap_or(""), number));
                let call = word == "call";
                music
                    .events
                    .push(if call { Event::Call(0) } else { Event::Jump(0) });
                continue;
            }
            let mut value = |most: u8| {
                let next = words.next().unwrap_or("nothing");
                let value = next.parse::<u8>().ok().filter(|&v| v <= most);
                value.ok_or_else(|| bad(format!("{word} needs a number up to {most}, got {next}")))
            };
            let event = match word {
                "length" => Event::Length(value(0xff - 0x90)?),
                "decay" => Event::Command(DECAY, vec![1, value(255)?]),
                _ => match COMMANDS.iter().find(|c| c.1 == word) {
                    Some(&(code @ (6 | 7 | 9), _)) => Event::Command(code, vec![]),
                    Some(&(code, _)) => Event::Command(code, vec![value(255)?]),
                    None => {
                        let note = parse_note(word);
                        Event::Note(note.ok_or_else(|| bad(format!("unknown word {word}")))?)
                    }
                },
            };
            music.events.push(event);
        }
    }
    let find = |name: &str, line: usize| {
        let start = phrases.get(name).filter(|&&p| p < music.events.len());
        start
            .copied()
            .ok_or_else(|| format!("line {line}: there is no phrase {name}"))
    };
    for (line, starts) in songs {
        let mut song = [0; 4];
        for (start, name) in song.iter_mut().zip(starts) {
            *start = find(name, line)?;
        }
        music.songs.push(song);
    }
    let mut targets = Vec::new();
    for (event, name, line) in links {
        targets.push((event, find(name, line)?));
    }
    for (event, target) in targets {
        match &mut music.events[event] {
            Event::Call(to) | Event::Jump(to) => *to = target,
            _ => {}
        }
    }
    if music.songs.len() != SONGS {
        return Err(format!("expected {SONGS} songs, got {}", music.songs.len()));
    }
    if !matches!(
        music.events.last(),
        Some(Event::Jump(_) | Event::Command(6 | 7, _))
    ) {
        return Err("the last phrase has to stop with end, hold or jump".into());
    }
    Ok(music)
}
