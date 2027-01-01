//! The game's data. `Content` is what the asset files hold. `Data` is the form
//! the game reads while it runs.
//!
//! Much of the game logic walks sprites, scripts and paths through
//! pointers in RAM. `Data` therefore places those structures in an arena of
//! its own and fills in every reference once it knows where things landed.
use crate::tables::{self, Table};

pub const STAGES: usize = 33;
pub const OBJECTS: usize = 113;
pub const SONGS: usize = 62;
pub const MOVEMENTS: usize = 25;
pub const EFFECTS: usize = 5;
/// Rows of 32-pixel blocks in every stage.
pub const ROWS: usize = 8;
/// First arena address. RAM and the drawing commands use the ones below.
pub const ARENA: u16 = 0x4100;
/// The game counts 16-pixel columns in one byte.
pub const COLUMNS: usize = 256;
pub const POSES: usize = 8;
pub const FRAMES: usize = 8;
/// Ends a list of movement steps.
pub const END: u8 = 0x80;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Content {
    /// Plain lookup tables, in the order of `tables::NAMES`.
    pub tables: Vec<Vec<u8>>,
    pub stages: Vec<Stage>,
    pub block_sets: Vec<Vec<Block>>,
    /// Event number for each of the `COLUMNS`.
    pub events: Vec<Vec<u8>>,
    pub paths: Vec<Vec<[u8; 2]>>,
    pub sprites: Vec<Sprite>,
    pub objects: Vec<Object>,
    pub effects: Vec<Vec<u8>>,
    pub effect_frames: Vec<EffectFrame>,
    pub movements: Vec<Vec<[i8; 2]>>,
    /// The movement that each scripted object follows.
    pub movement_list: Vec<usize>,
    /// Direction toward a target, in four quadrants of 16 by 16 distances.
    pub aim: Vec<u8>,
    pub music: Music,
    /// The ending and the title, in the order of `SCENES`. Each part runs on
    /// into the next one.
    pub scenes: Vec<Script>,
    pub screens: Vec<Script>,
    /// One byte of buttons for every eight frames.
    pub demos: [Vec<u8>; 8],
    /// Tile pictures and screen layouts, in 1 KB banks.
    pub chr: Vec<u8>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Stage {
    /// Stage and part. Boss entries have a boss number and part 0.
    pub number: [u8; 2],
    /// Width in blocks.
    pub width: usize,
    /// Block numbers, row by row.
    pub blocks: Vec<u8>,
    /// Blocks that continue the bottom row past the right edge. The camera
    /// loads them just out of view.
    pub past_edge: Vec<u8>,
    pub block_set: usize,
    /// How the stage joins its top and bottom edges.
    pub wrap: u8,
    pub palettes: [[u8; 4]; 4],
    /// What fills the stage, in the first and the second quest.
    pub enemies: [Vec<Spawn>; 2],
    pub items: [Vec<Spawn>; 2],
    pub events: [usize; 2],
    pub paths: [usize; 2],
}
impl Stage {
    /// Whether the camera explores a map wider than the original screen. Not so
    /// in boss rooms, and in two stages where enemies enter from the edges.
    pub fn scrolls(&self) -> bool {
        self.width > ROWS && self.number[1] != 0
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Spawn {
    /// Distance into the stage in 16-pixel columns.
    pub column: usize,
    pub kind: u8,
    pub y: u8,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Block {
    /// Four rows of four tiles.
    pub tiles: [u8; 16],
    /// Two rows of two cells.
    pub collision: [u8; 4],
    /// One palette for each quarter, two bits each.
    pub palettes: u8,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Sprite {
    pub palette: u8,
    pub attributes: u8,
    pub health: u8,
    pub collision: u8,
    pub group: u8,
    pub poses: [Pose; POSES],
    /// Tile numbers, row by row.
    pub grids: Vec<Vec<u8>>,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Pose {
    /// The animation advances when the clock has none of these bits set.
    pub rate: u8,
    /// Columns and rows of 8 by 16 tiles.
    pub size: [u8; 2],
    pub offset: [u8; 2],
    /// Left, top, width and height.
    pub hitbox: [u8; 4],
    pub frames: [Frame; FRAMES],
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Frame {
    /// Some unused frames have no picture.
    pub grid: Option<usize>,
    pub bank: u8,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Object {
    pub sprite: usize,
    /// Sprite attributes while it flashes from a hit.
    pub flash: u8,
    pub palettes: [[u8; 4]; 2],
}
#[derive(Clone, PartialEq, Debug)]
pub struct EffectFrame {
    pub size: [u8; 2],
    pub tiles: Vec<u8>,
    pub attributes: Vec<u8>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Music {
    /// The first event of each channel.
    pub songs: Vec<[usize; 4]>,
    pub events: Vec<Event>,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    /// Note in the low four bits, octave in the next three.
    Note(u8),
    /// Frames until the next note.
    Length(u8),
    Command(u8, Vec<u8>),
    /// Play a phrase, then return here.
    Call(usize),
    Jump(usize),
}
pub const CALL: u8 = 5;
pub const JUMP: u8 = 11;

pub const SCENES: [&str; 6] = [
    "ending-story",
    "ending-password",
    "ending-pause",
    "ending-staff",
    "ending-cast",
    "title",
];
/// The staff credits start here.
const STAFF: usize = 3;
/// What the screen scripts show, in the order of the game's list.
pub const SCREENS: [&str; 6] = [
    "stage-intro",
    "game-over",
    "red-alert",
    "stage-clear",
    "enter-password",
    "password",
];
pub type Script = Vec<Command>;
#[derive(Clone, PartialEq, Debug)]
pub struct Command {
    pub code: u8,
    pub args: Vec<u8>,
    /// Some commands take any number of tiles after their arguments.
    pub text: Option<Vec<u8>>,
}

/// Names the structures that reference tables point to.
#[derive(Default)]
struct Arena {
    bytes: Vec<u8>,
    placed: std::collections::HashMap<Vec<u8>, u16>,
}
impl Arena {
    fn place(&mut self, data: Vec<u8>) -> u16 {
        *self.placed.entry(data).or_insert_with_key(|data| {
            let at = ARENA + self.bytes.len() as u16;
            self.bytes.extend_from_slice(data);
            at
        })
    }
    fn place_words(&mut self, words: &[u16]) -> u16 {
        self.place(words.iter().flat_map(|w| w.to_le_bytes()).collect())
    }
}

pub struct Data {
    pub gunner: Sprite,
    pub pickup: Sprite,
    pub explosion: Sprite,
    tables: Vec<Box<[u8]>>,
    arena: Box<[u8]>,
    pub stages: Vec<Stage>,
    pub block_sets: Vec<Vec<Block>>,
    pub effect_frames: Vec<EffectFrame>,
    /// Attributes of a flashing object, by kind.
    pub flash: Vec<u8>,
    /// Which shared palettes each kind loads, and its colors for them.
    own_palettes: Vec<[(u8, [u8; 4]); 2]>,
    pub demos: [Vec<u8>; 8],
    pub songs: Vec<[u16; 4]>,
    pub music: Vec<u8>,
}

impl Sprite {
    /// Lay out a definition the way the object code indexes it.
    fn place(&self, arena: &mut Arena) -> u16 {
        // A frame without a picture shows a blank one.
        let most = self.poses.iter().map(|p| p.cells()).max().unwrap_or(0);
        let grids: Vec<u16> = self
            .grids
            .iter()
            .cloned()
            .chain([vec![0; most]])
            .map(|g| arena.place(g))
            .collect();
        let poses = &self.poses;
        let frames = || poses.iter().flat_map(|p| p.frames);
        let mut def = vec![
            self.palette,
            self.attributes,
            self.health,
            self.collision,
            self.group,
        ];
        def.extend(poses.iter().map(|p| p.rate));
        def.extend(frames().map(|f| f.grid.unwrap_or(self.grids.len()) as u8));
        def.extend(poses.iter().flat_map(|p| p.size));
        def.extend(poses.iter().flat_map(|p| p.hitbox));
        def.extend(poses.iter().flat_map(|p| p.offset));
        def.extend(frames().map(|f| f.bank));
        def.extend(grids.iter().flat_map(|g| g.to_le_bytes()));
        arena.place(def)
    }
}
impl Pose {
    pub fn cells(&self) -> usize {
        usize::from(self.size[0]) * usize::from(self.size[1])
    }
}

impl Music {
    fn compile(&self) -> (Vec<[u16; 4]>, Vec<u8>) {
        let size = |e: &Event| match e {
            Event::Note(_) | Event::Length(_) => 1,
            Event::Command(_, args) => 1 + args.len() as u16,
            Event::Call(_) | Event::Jump(_) => 3,
        };
        let mut next = 0;
        let mut starts = Vec::new();
        for event in &self.events {
            starts.push(next);
            next += size(event);
        }
        let mut code = Vec::new();
        for event in &self.events {
            match event {
                Event::Note(note) => code.push(*note),
                Event::Length(frames) => code.push(0x90 + frames),
                Event::Command(command, args) => {
                    code.push(0x80 | command);
                    code.extend(args);
                }
                Event::Call(to) | Event::Jump(to) => {
                    let call = matches!(event, Event::Call(_));
                    code.push(0x80 | if call { CALL } else { JUMP });
                    code.extend(starts[*to].to_le_bytes());
                }
            }
        }
        let songs = self.songs.iter().map(|s| s.map(|e| starts[e])).collect();
        (songs, code)
    }
}

fn script_bytes(script: &Script) -> Vec<u8> {
    let mut bytes = Vec::new();
    for command in script {
        bytes.push(0xf0 | command.code);
        bytes.extend(&command.args);
        if let Some(text) = &command.text {
            bytes.extend(text);
            bytes.push(0xff);
        }
    }
    bytes
}

/// Tables that the stage files hold in a friendlier form.
pub fn from_stages(table: Table) -> bool {
    matches!(
        table,
        tables::STAGE_PALETTE_1
            | tables::STAGE_PALETTE_2
            | tables::STAGE_PALETTE_3
            | tables::STAGE_PALETTE_4
            | tables::STAGE_WIDTHS
            | tables::STAGE_WRAP
            | tables::STAGE_NUMBERS
    )
}

impl Data {
    pub fn new(content: &Content) -> Result<Self, String> {
        let mut all = content.tables.clone();
        all.resize(tables::COUNT, Vec::new());
        let stages = &content.stages;
        for (i, table) in [
            tables::STAGE_PALETTE_1,
            tables::STAGE_PALETTE_2,
            tables::STAGE_PALETTE_3,
            tables::STAGE_PALETTE_4,
        ]
        .into_iter()
        .enumerate()
        {
            all[table.0] = stages.iter().flat_map(|s| s.palettes[i]).collect();
        }
        all[tables::STAGE_WIDTHS.0] = stages.iter().map(|s| (s.width / ROWS) as u8).collect();
        all[tables::STAGE_WRAP.0] = stages.iter().map(|s| s.wrap).collect();
        all[tables::STAGE_NUMBERS.0] = stages.iter().flat_map(|s| s.number).collect();

        let mut arena = Arena::default();
        let mut set = |table: Table, words: Vec<u16>| {
            all[table.0] = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        };

        let sprites: Vec<u16> = content
            .sprites
            .iter()
            .map(|s| s.place(&mut arena))
            .collect();
        let kinds: Vec<u16> = content.objects.iter().map(|o| sprites[o.sprite]).collect();
        set(tables::SPRITES_ROOT, vec![arena.place_words(&kinds)]);
        let palettes = content
            .objects
            .iter()
            .flat_map(|o| o.palettes.as_flattened());
        set(
            tables::OBJECT_PALETTES_ROOT,
            vec![arena.place(palettes.copied().collect())],
        );

        let quests = || {
            [0, 1]
                .into_iter()
                .flat_map(|q| stages.iter().map(move |s| (q, s)))
        };
        // Each stage has four lists: kinds and heights of enemies and items.
        let mut lists = Vec::new();
        for (quest, stage) in quests() {
            for spawns in [&stage.enemies[quest], &stage.items[quest]] {
                let mut kinds = vec![0; COLUMNS];
                let mut heights = kinds.clone();
                for spawn in spawns {
                    kinds[spawn.column] = spawn.kind;
                    heights[spawn.column] = spawn.y;
                }
                lists.push(arena.place(kinds));
                lists.push(arena.place(heights));
            }
        }
        set(tables::STAGE_OBJECTS_ROOT, vec![arena.place_words(&lists)]);

        let paths: Vec<u16> = content
            .paths
            .iter()
            .map(|p| arena.place(p.as_flattened().to_vec()))
            .collect();
        let events: Vec<u16> = content
            .events
            .iter()
            .map(|e| arena.place(e.clone()))
            .collect();
        set(
            tables::STAGE_PATHS,
            quests().map(|(q, s)| paths[s.paths[q]]).collect(),
        );
        set(
            tables::EVENT_COLUMNS,
            quests().map(|(q, s)| events[s.events[q]]).collect(),
        );

        let movements: Vec<u16> = content
            .movements
            .iter()
            .map(|steps| {
                let steps = steps.as_flattened().iter().map(|&d| d as u8);
                arena.place(steps.chain([END, END]).collect())
            })
            .collect();
        set(
            tables::MOVEMENTS,
            content
                .movement_list
                .iter()
                .map(|&m| movements[m])
                .collect(),
        );
        set(
            tables::EFFECTS,
            content
                .effects
                .iter()
                .map(|e| arena.place(e.iter().copied().chain([END]).collect()))
                .collect(),
        );
        set(tables::AIM_ROOT, vec![arena.place(content.aim.clone())]);

        let parts: Vec<Vec<u8>> = content.scenes.iter().map(script_bytes).collect();
        let scenes = arena.place(parts.concat());
        let part = |n: usize| scenes + parts[..n].concat().len() as u16;
        let (ending, title) = (part(0), part(SCENES.len() - 1));
        set(tables::SCENE_SCRIPTS, vec![title, ending, title]);
        set(tables::SCENE_SKIP, vec![title]);
        // The game steps forward once before it reads on.
        set(tables::ENDING_SCRIPT, vec![part(STAFF) - 1]);
        set(
            tables::SCREEN_SCRIPTS,
            content
                .screens
                .iter()
                .map(|s| arena.place(script_bytes(s)))
                .collect(),
        );

        let size = arena.bytes.len();
        let most = usize::from(u16::MAX - ARENA);
        if size > most {
            return Err(format!(
                "The assets hold too much: sprites, scripts, lists and paths come to {size} bytes of at most {most}."
            ));
        }
        let (songs, music) = content.music.compile();
        Ok(Self {
            gunner: content.sprites[content.objects[0].sprite].clone(),
            pickup: content.sprites[content.objects[0x24].sprite].clone(),
            explosion: content.sprites[content.objects[2].sprite].clone(),
            tables: all.into_iter().map(Vec::into_boxed_slice).collect(),
            arena: arena.bytes.into(),
            stages: stages.clone(),
            block_sets: content.block_sets.clone(),
            effect_frames: content.effect_frames.clone(),
            flash: content.objects.iter().map(|o| o.flash).collect(),
            own_palettes: content
                .objects
                .iter()
                .map(|o| {
                    let sprite = &content.sprites[o.sprite];
                    let [a, b] = o.palettes;
                    [(sprite.palette & 3, a), (sprite.attributes & 3, b)]
                })
                .collect(),
            demos: content.demos.clone(),
            songs,
            music,
        })
    }

    /// The colors that an object loads for a palette. The first two palettes
    /// are the same for everyone.
    pub fn own_colors(&self, kind: u8, palette: u8) -> Option<[u8; 3]> {
        let own = self.own_palettes.get(usize::from(kind))?;
        let (_, colors) = own.iter().find(|p| p.0 == palette && palette >= 2)?;
        // The game keeps its palettes from last to first.
        Some([colors[2], colors[1], colors[0]])
    }
    pub fn table(&self, table: Table, index: u16) -> u8 {
        let value = self.tables[table.0].get(usize::from(index)).copied();
        if cfg!(debug_assertions) && value.is_none() {
            let name = tables::NAMES.get(table.0).map_or("lists", |n| n.1);
            eprintln!("No entry {index} in table {} ({name})", table.0);
        }
        value.unwrap_or(0)
    }
    /// The entry of a reference or routine table.
    pub fn entry(&self, table: Table, index: u16) -> u16 {
        u16::from_le_bytes([
            self.table(table, index * 2),
            self.table(table, index * 2 + 1),
        ])
    }
    /// A byte of the arena.
    pub fn byte(&self, address: u16) -> u8 {
        let value = self.arena.get(usize::from(address - ARENA)).copied();
        if cfg!(debug_assertions) && value.is_none() {
            eprintln!("No data at {address:04X}");
        }
        value.unwrap_or(0)
    }
    /// The block at a position counted row by row, and its contents.
    pub fn block(&self, level: u8, index: usize) -> (u8, Block) {
        let stage = self.stage(level);
        let id = stage.blocks.iter().chain(&stage.past_edge).nth(index);
        let block = id.and_then(|&id| self.block_sets[stage.block_set].get(usize::from(id)));
        if cfg!(debug_assertions) && block.is_none() {
            eprintln!("No block {id:?} at {index} in stage entry {level}");
        }
        (id.copied().unwrap_or(0), block.cloned().unwrap_or_default())
    }
    pub fn stage(&self, level: u8) -> &Stage {
        // The second quest repeats the stages.
        let level = usize::from(level);
        &self.stages[if level >= STAGES {
            level - STAGES
        } else {
            level
        } % STAGES]
    }
}
