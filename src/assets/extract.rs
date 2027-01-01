//! Reads the cartridge. This is the only code that knows its layout, and it
//! only runs on the first launch.
use super::source;
use crate::{
    data::*,
    routines::tables::{self, Table},
};
use std::collections::{BTreeMap, BTreeSet};

const PAIR: usize = 0x4000;
/// Address of each recording, with its bank pair and length in bytes.
const DEMOS: [(u8, u16, u16); 6] = [
    (0, 0xbe4e, 256),
    (1, 0x9b31, 256),
    (2, 0xbcd3, 256),
    (3, 0xbf04, 252),
    (4, 0xbef7, 256),
    (5, 0xbd88, 256),
];

pub struct Cartridge<'a>(pub &'a [u8]);

impl Cartridge<'_> {
    fn byte(&self, pair: u8, address: u16) -> u8 {
        // The last pair always occupies the upper half.
        let pair = if address >= 0xc000 { 7 } else { pair };
        self.0[usize::from(pair) * PAIR + usize::from(address) % PAIR]
    }
    fn word(&self, pair: u8, address: u16) -> u16 {
        u16::from_le_bytes([self.byte(pair, address), self.byte(pair, address + 1)])
    }
    fn words(&self, pair: u8, address: u16, count: u16) -> Vec<u16> {
        (0..count)
            .map(|i| self.word(pair, address + 2 * i))
            .collect()
    }
    fn bytes(&self, pair: u8, address: u16, count: u16) -> Vec<u8> {
        (0..count).map(|i| self.byte(pair, address + i)).collect()
    }
    fn array<const N: usize>(&self, pair: u8, address: u16) -> [u8; N] {
        std::array::from_fn(|i| self.byte(pair, address + i as u16))
    }

    pub fn content(&self, chr: &[u8]) -> Content {
        let (stages, block_sets, events, paths) = self.stages();
        let (sprites, objects) = self.sprites();
        let (movements, movement_list) = self.movements();
        Content {
            tables: source::TABLES
                .iter()
                .zip(tables::NAMES)
                .enumerate()
                .map(|(i, (&start, (.., len)))| match from_stages(Table(i)) {
                    true => Vec::new(),
                    false => self.0[start..start + len].to_vec(),
                })
                .collect(),
            stages,
            block_sets,
            events,
            paths,
            sprites,
            objects,
            effects: self
                .words(7, 0xefba, EFFECTS as u16)
                .iter()
                .map(|&a| self.until(7, a, END))
                .collect(),
            effect_frames: (0..9).map(|f| self.effect_frame(f)).collect(),
            movements,
            movement_list,
            aim: self.bytes(2, 0x8ff5, 1024),
            music: self.music(),
            scenes: [0x8740, 0x8d04, 0x8e1a, 0x8e22, 0x91fd, 0x961b, 0x9682]
                .windows(2)
                .map(|part| self.script(1, part[0], part[1], scene_args))
                .collect(),
            screens: self
                .words(4, 0xa99a, SCREENS.len() as u16)
                .iter()
                .map(|&a| self.script(4, a, 0xb290, screen_args))
                .collect(),
            demos: [0, 1, 2, 3, 4, 5, 1, 2].map(|i: usize| {
                let (pair, address, len) = DEMOS[i];
                self.bytes(pair, address, len)
            }),
            chr: chr.into(),
        }
    }

    fn until(&self, pair: u8, address: u16, end: u8) -> Vec<u8> {
        (address..)
            .map(|a| self.byte(pair, a))
            .take_while(|&b| b != end)
            .collect()
    }

    #[allow(clippy::type_complexity)]
    fn stages(&self) -> (Vec<Stage>, Vec<Vec<Block>>, Vec<Vec<u8>>, Vec<Vec<[u8; 2]>>) {
        let count = STAGES as u16;
        let sets: Vec<[u16; 3]> = (0..count)
            .map(|i| {
                [(5, 0x8020), (4, 0x97bc), (4, 0x9aed)]
                    .map(|(pair, table)| self.word(pair, table + 2 * i))
            })
            .collect();
        // A set ends where the next one starts.
        let unique: BTreeSet<[u16; 3]> = sets.iter().copied().collect();
        let unique: Vec<[u16; 3]> = unique.into_iter().collect();
        let block_sets = unique
            .iter()
            .enumerate()
            .map(|(i, &[tiles, palettes, collision])| {
                let end = unique.get(i + 1).map_or(0xb252, |next| next[0]);
                (0..(end - tiles) / 16)
                    .map(|n| Block {
                        tiles: self.array(5, tiles + 16 * n),
                        collision: self.array(4, collision + 4 * n),
                        palettes: self.byte(4, palettes + n),
                    })
                    .collect()
            })
            .collect();

        let event_table = self.words(2, 0xb235, 2 * count);
        let path_table = self.words(0, 0x9e53, 2 * count);
        let (event_starts, event_list) = index(&event_table);
        let (path_starts, path_list) = index(&path_table);
        let events = lengths(&event_starts, 0xbb39)
            .map(|(a, len)| {
                let mut columns = self.bytes(2, a, len);
                columns.resize(COLUMNS, 0);
                columns
            })
            .collect();
        // Stages that follow the player have a dummy path, kept after the rest.
        let paths = lengths(&path_starts, 0x9fb9)
            .map(|(a, len)| {
                let len = if a == 0x9ddb { 0x9e11 - a } else { len };
                let bytes = self.bytes(0, a, len);
                bytes.as_chunks::<2>().0.to_vec()
            })
            .collect();

        let stages = (0..count)
            .map(|i| {
                let width = ROWS * usize::from(self.byte(0, 0x8b2a + i));
                let map = self.word(4, 0x803a + 2 * i);
                // Object columns end where the next list starts.
                let lists = self.words(3, 0x8038, 8 * count);
                let spawns = |which: u16, quest: u16| {
                    let entry = 0x8038 + 8 * (i + count * quest) + 4 * which;
                    let kinds = self.word(3, entry);
                    let heights = self.word(3, entry + 2);
                    let end = lists.iter().copied().filter(|&a| a > kinds).min();
                    let len = end.map_or(128, |end| end - kinds);
                    (0..len)
                        .map(|c| Spawn {
                            column: c.into(),
                            kind: self.byte(3, kinds + c),
                            y: self.byte(3, heights + c),
                        })
                        .filter(|s| s.kind != 0)
                        .collect()
                };
                let level = usize::from(i);
                let quests = [level, level + STAGES];
                Stage {
                    number: self.array(0, 0x8b8d + 2 * i),
                    width,
                    blocks: self.bytes(4, map, (width * ROWS) as u16),
                    past_edge: self.bytes(4, map + (width * ROWS) as u16, 8),
                    block_set: unique.iter().position(|s| *s == sets[level]).unwrap(),
                    wrap: self.byte(0, 0x8b09 + i),
                    palettes: [0x80c8, 0x814c, 0x81d0, 0x8254].map(|t| self.array(0, t + 4 * i)),
                    enemies: [0, 1].map(|q| spawns(0, q)),
                    items: [0, 1].map(|q| spawns(1, q)),
                    events: quests.map(|q| event_list[q]),
                    paths: quests.map(|q| path_list[q]),
                }
            })
            .collect();
        (stages, block_sets, events, paths)
    }

    fn sprites(&self) -> (Vec<Sprite>, Vec<Object>) {
        let table = self.words(6, 0x8010, OBJECTS as u16);
        let (starts, list) = index(&table);
        let sprites = starts
            .iter()
            .enumerate()
            .map(|(i, &def)| self.sprite(def, starts.get(i + 1).copied().unwrap_or(0xc87d)))
            .collect();
        // The cartridge has no palettes for the last kinds, which never load any.
        let objects = (0..OBJECTS as u16)
            .zip(list)
            .map(|(kind, sprite)| Object {
                sprite,
                // Read past the two attributes that a definition has.
                flash: self.byte(6, starts[sprite] + (2 * kind + 2) % 256),
                palettes: [0, 4].map(|n| {
                    let at = 0xcf33 + 8 * kind + n;
                    if at + 4 > 0xd2af {
                        [0; 4]
                    } else {
                        self.array(7, at)
                    }
                }),
            })
            .collect();
        (sprites, objects)
    }
    fn sprite(&self, def: u16, next: u16) -> Sprite {
        let at = |offset: u16| self.byte(6, def + offset);
        let table = def + 0xcd;
        // The grid list ends at the next definition or at its first picture.
        let mut end = next.max(table);
        let mut count = 0;
        while table + 2 * count + 1 < end {
            let grid = self.word(6, table + 2 * count);
            if grid > table {
                end = end.min(grid);
            }
            count += 1;
        }
        let poses: [Pose; POSES] = std::array::from_fn(|pose| {
            let p = pose as u16;
            Pose {
                rate: at(5 + p),
                size: self.array(6, def + 0x4d + 2 * p),
                hitbox: self.array(6, def + 0x5d + 4 * p),
                offset: self.array(6, def + 0x7d + 2 * p),
                frames: std::array::from_fn(|frame| {
                    let f = 8 * p + frame as u16;
                    // Grid numbers double in eight bits.
                    let grid = at(0x0d + f) & 127;
                    Frame {
                        grid: (u16::from(grid) < count).then_some(grid.into()),
                        bank: at(0x8d + f),
                    }
                }),
            }
        });
        let grids = (0..usize::from(count))
            .map(|n| {
                let users = poses
                    .iter()
                    .filter(|p| p.frames.iter().any(|f| f.grid == Some(n)));
                let cells = users.map(|p| p.cells()).max().unwrap_or(0) as u16;
                self.bytes(6, self.word(6, table + 2 * n as u16), cells)
            })
            .collect();
        Sprite {
            palette: at(0),
            attributes: at(1),
            health: at(2),
            collision: at(3),
            group: at(4),
            poses,
            grids,
        }
    }

    fn effect_frame(&self, frame: u16) -> EffectFrame {
        let size = [0xefc4, 0xefcd].map(|t| self.byte(7, t + frame));
        let cells = u16::from(size[0]) * u16::from(size[1]);
        let offset = self.word(7, 0xf054 + 2 * frame);
        EffectFrame {
            size,
            tiles: self.bytes(7, 0xf024 + offset, cells),
            attributes: self.bytes(7, 0xeff2 + offset, cells),
        }
    }

    fn movements(&self) -> (Vec<Vec<[i8; 2]>>, Vec<usize>) {
        let (starts, list) = index(&self.words(3, 0xac9f, MOVEMENTS as u16));
        let steps = |start: u16| {
            (0..)
                .map(|i| self.array::<2>(3, start + 2 * i).map(|d| d as i8))
                .take_while(|d| *d != [END as i8; 2])
                .collect()
        };
        (starts.into_iter().map(steps).collect(), list)
    }

    fn music(&self) -> Music {
        let tables = [0xa3c2, 0xa43e, 0xa4ba, 0xa536];
        let songs: Vec<[u16; 4]> = (0..SONGS as u16)
            .map(|i| tables.map(|t| self.word(1, t + 2 * i)))
            .collect();
        // Follow every phrase from its start. Calls and jumps lead to more.
        let mut todo: Vec<u16> = songs.iter().flatten().copied().collect();
        let mut found = BTreeMap::new();
        while let Some(mut at) = todo.pop() {
            while !found.contains_key(&at) {
                let byte = self.byte(1, at);
                let command = byte & 15;
                let (event, size) = match byte {
                    0..0x80 => (Event::Note(byte), 1),
                    0x90.. => (Event::Length(byte - 0x90), 1),
                    _ if matches!(command, CALL | JUMP) => {
                        let to = self.word(1, at + 1);
                        todo.push(to);
                        // Numbered once every event is known.
                        let event = if command == CALL {
                            Event::Call
                        } else {
                            Event::Jump
                        };
                        (event(to.into()), 3)
                    }
                    _ => {
                        let args = match command {
                            6 | 7 | 9 => 0,
                            13 if self.byte(1, at + 1) != 0 => 2,
                            _ => 1,
                        };
                        let mut args = self.bytes(1, at + 1, args);
                        let size = 1 + args.len() as u16;
                        // Any value but zero turns the decay on.
                        if let [on, _] = &mut args[..] {
                            *on = 1;
                        }
                        (Event::Command(command, args), size)
                    }
                };
                // Nothing plays on past these.
                let stop = matches!(event, Event::Jump(_) | Event::Command(6 | 7, _));
                found.insert(at, event);
                if stop {
                    break;
                }
                at += size;
            }
        }
        let number: BTreeMap<u16, usize> = found.keys().copied().zip(0..).collect();
        let number = |at: u16| number[&at];
        let events = found.values().map(|event| match event {
            Event::Call(to) => Event::Call(number(*to as u16)),
            Event::Jump(to) => Event::Jump(number(*to as u16)),
            event => event.clone(),
        });
        Music {
            events: events.collect(),
            songs: songs.iter().map(|s| s.map(number)).collect(),
        }
    }

    fn script(&self, pair: u8, mut at: u16, end: u16, args: fn(u8, u8) -> (u16, bool)) -> Script {
        let mut script = Vec::new();
        while at < end {
            let code = self.byte(pair, at) & 15;
            let (count, text) = args(code, self.byte(pair, at + 1));
            at += 1;
            let args = self.bytes(pair, at, count);
            at += count;
            let text = text.then(|| self.until(pair, at, 0xff));
            at += text.as_ref().map_or(0, |t| t.len() as u16 + 1);
            script.push(Command { code, args, text });
            // Only the scenes are divided into parts by address.
            if code == 15 && pair == 4 {
                break;
            }
        }
        script
    }
}

/// Number of arguments, and whether text follows. Both depend on the command
/// and sometimes on its first argument.
pub fn scene_args(code: u8, first: u8) -> (u16, bool) {
    match code {
        0 if first >= 128 => (1, false),
        0 | 1 | 2 | 3 | 11 | 14 => (2, false),
        4 | 5 | 10 | 13 => (1, false),
        6 => (5, false),
        7 => (4, false),
        8 => (6, false),
        9 => (2, true),
        _ => (0, false),
    }
}
pub fn screen_args(code: u8, first: u8) -> (u16, bool) {
    match code {
        0 if first >= 128 => (1, false),
        8 if first == 255 => (1, false),
        0 | 2 | 3 | 6 | 9 | 12 | 14 => (2, false),
        1 => (1, false),
        4 => (3, false),
        8 => (5, false),
        5 | 13 => (2, true),
        7 | 11 => (0, true),
        _ => (0, false),
    }
}

/// The distinct pointers in order, and the place of each entry among them.
fn index(table: &[u16]) -> (Vec<u16>, Vec<usize>) {
    let starts: BTreeSet<u16> = table.iter().copied().collect();
    let starts: Vec<u16> = starts.into_iter().collect();
    let list = table.iter().map(|a| starts.partition_point(|s| s < a));
    let list = list.collect();
    (starts, list)
}
fn lengths(starts: &[u16], end: u16) -> impl Iterator<Item = (u16, u16)> {
    starts
        .iter()
        .enumerate()
        .map(move |(i, &a)| (a, starts.get(i + 1).copied().unwrap_or(end) - a))
}
