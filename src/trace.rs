//! Input traces. The game is deterministic, so the buttons, cheats, stage
//! choices and widescreen setting of every frame are enough to repeat a session exactly. Debug builds
//! record each session, with a digest per frame to show where two builds part.
use crate::machine::Machine;
use crate::ram::*;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// Older traces have digests that only their own builds can match.
const OLD_MAGIC: &[u8; 4] = b"MDT1";
const MAGIC: &[u8; 4] = b"MDT4";
const NO_STAGE: u8 = 255;
const RECORD: usize = 8;
/// The part of the stack that is in use.
const STACK_TOP: usize = STACK + 0xc0;
/// Marks the widescreen rules, next to the bits of the cheats.
const WIDE: u8 = 128;

/// Whether a byte of RAM means the same in every build. Skips references to
/// data, the state of the original program, three values the original derives from them, and working
/// values that end with the calculation.
pub fn is_state(ram: &[u8; RAM_SIZE], a: usize) -> bool {
    let pointers = [
        SPRITE_TABLE_PTR,
        SPRITE_DEF_PTR,
        SEQUENCE_PTR,
        TILE_LIST_PTR,
        ATTRIBUTE_PTR,
        BACKDROP,
        MODE_GROUP,
        SCRIPT_PTR,
        PLAYER_DRIFT,
        STAGE_PATH_PTR,
        SOUND_PTR,
        SOUND_CURSOR,
    ];
    let reference = pointers.iter().chain(&ORIGINAL_ONLY).any(|&p| a == p || a == p + 1)
        || (STACK_TOP..OAM_Y).contains(&a)
        // Two bytes in the record of each sound channel.
        || (PHRASE_RETURN_PTR..NOTE_LENGTH).contains(&a) && a & 3 < 2
        || (TRANSPOSE..RAM_SIZE).contains(&a) && matches!(a & 3, 1 | 2);
    // The camera takes its first speed from an old reference. The screen is
    // dark until the stage's intro resets it.
    let camera = matches!(ram[MODE], mode::SCREEN | mode::INTRO)
        && matches!(a, SCROLL_Y | DIGIT_SCRATCH | CAMERA_YLO);
    // Objects made beyond the end of a stage take their height from old return
    // addresses. They are removed at once and never drawn.
    let height = (OBJ_YLO..OBJ_YHI).contains(&a) && ram[a - OBJ_YLO + OBJ_ACTIVE] == 0;
    !(reference || camera || height || SCRATCH.iter().any(|part| part.contains(&a)))
}
fn digest(ram: &[u8; RAM_SIZE]) -> [u8; 4] {
    let state = (0..ram.len()).filter(|&a| is_state(ram, a));
    state
        .fold(0x811c9dc5u32, |h, a| {
            (h ^ u32::from(ram[a])).wrapping_mul(0x01000193)
        })
        .to_le_bytes()
}

pub struct Recorder {
    file: BufWriter<std::fs::File>,
    pub path: PathBuf,
    frames: u32,
}

impl Recorder {
    pub fn create() -> std::io::Result<Self> {
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |t| t.as_secs());
        std::fs::create_dir_all("target/traces")?;
        let path = PathBuf::from(format!("target/traces/{time}.trace"));
        let mut file = BufWriter::new(std::fs::File::create(&path)?);
        file.write_all(MAGIC)?;
        Ok(Self {
            file,
            path,
            frames: 0,
        })
    }
    /// Save the input before the frame runs, so a crash keeps its last frame.
    pub fn input(&mut self, pads: [u8; 2], game: &Machine) -> std::io::Result<()> {
        let stage = game.next_stage.unwrap_or(NO_STAGE);
        let wide = if game.hw.wide { WIDE } else { 0 };
        self.file
            .write_all(&[pads[0], pads[1], game.hw.cheats.bits() | wide, stage])
    }
    pub fn result(&mut self, game: &Machine) -> std::io::Result<()> {
        self.file.write_all(&digest(&game.hw.ram))?;
        self.frames += 1;
        if self.frames.is_multiple_of(60) {
            self.file.flush()?;
        }
        Ok(())
    }
}

/// Repeat a recorded session and report the first frame that differs.
pub fn replay(game: &mut Machine, trace: &[u8]) -> Result<String, String> {
    let old = trace.strip_prefix(OLD_MAGIC);
    let two = trace.strip_prefix(MAGIC);
    let records = old
        .or(trace.strip_prefix(b"MDT3"))
        .or(two)
        .ok_or("Not a trace file")?;
    let mut parted = None;
    let mut frames = 0;
    for record in records.chunks(if two.is_some() { RECORD } else { RECORD - 1 }) {
        let pad = record[0];
        let (second, rest) = if two.is_some() {
            let Some((&p, rest)) = record[1..].split_first() else {
                break;
            };
            (p, rest)
        } else {
            (0, &record[1..])
        };
        let &[cheats, stage, ref expected @ ..] = rest else {
            break;
        };
        frames += 1;
        game.hw.cheats.set_bits(cheats);
        game.hw.wide = cheats & WIDE != 0;
        if stage != NO_STAGE {
            game.select_stage(stage);
        }
        let place = |game: &Machine| {
            let r = &game.hw.ram;
            format!(
                "frame {frames}, stage entry {}, mode {}:{}",
                r[LEVEL], r[MODE], r[SUBMODE]
            )
        };
        (if two.is_some() {
            game.frame_two([pad, second])
        } else {
            game.frame(pad)
        })
        .map_err(|e| format!("{e} ({})", place(game)))?;
        // A session that ended in a crash has no digest for its last frame.
        if old.is_none()
            && parted.is_none()
            && expected.len() == 4
            && expected != digest(&game.hw.ram)
        {
            parted = Some(place(game));
        }
    }
    Ok(match parted {
        Some(place) => format!("Replayed {frames} frames. First difference at {place}"),
        None if old.is_some() => {
            format!("Replayed the input of {frames} frames. This older trace cannot be compared")
        }
        None => format!("Replayed {frames} frames without differences"),
    })
}
