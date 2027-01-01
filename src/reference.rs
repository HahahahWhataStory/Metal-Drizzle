//! Hashes recorded from the version that still used the cartridge's memory
//! layout. Each block covers 300 frames of picture, sound and game state.
use crate::ram::*;
use crate::{
    machine::Machine,
    play::cheats::Cheat,
    trace::is_state,
    video::{H, W},
};
use sha2::{Digest, Sha256};

const BLOCK: usize = 300;
const RUNS: usize = 8;

pub fn add_state(hash: &mut Sha256, ram: &[u8; RAM_SIZE]) {
    for (a, value) in ram.iter().enumerate() {
        if is_state(ram, a) {
            hash.update([*value]);
        }
    }
}
/// Mostly move right while firing, jumping and flipping gravity.
pub fn pad(f: usize, offset: usize, seed: u32) -> u8 {
    let roll = ((f / 12 + offset) as u32).wrapping_mul(seed) >> 9;
    (roll & 0x31) as u8 | if roll & 0x700 == 0 { 64 } else { 128 } | 2
}
/// One session, as (stage entry, powered up, seed), or idle when entry is 255.
fn session(game: &mut Machine, stage: u8, strong: bool, seed: u32, frames: usize) -> Vec<u8> {
    let mut pixels = vec![0u32; W * H];
    let mut samples = [0f32; 800];
    let mut out = Vec::new();
    let mut hash = Sha256::new();
    if strong {
        for cheat in [Cheat::Invincible, Cheat::FullPower, Cheat::StopTimer] {
            game.hw.cheats.toggle(cheat);
        }
    }
    for f in 0..frames {
        if f == 40 && stage != 255 {
            game.select_stage(stage);
        }
        // Scenes and menus want Start. Play wants everything else.
        let scene = game.hw.ram[MODE] == mode::TITLE || game.hw.ram[HUD_HIDDEN] == 128 && f > 900;
        let buttons = match stage {
            255 => 0,
            _ if scene => u8::from(f % 64 == 0) * 8,
            _ => pad(f, 977 * usize::from(stage), seed),
        };
        game.frame(buttons)
            .unwrap_or_else(|e| panic!("stage entry {stage} frame {f}: {e}"));
        game.hw.mix(48000, &mut samples);
        for s in samples {
            hash.update(s.to_le_bytes());
        }
        // The state is exact in every frame. Pictures are slower to hash.
        if f % 10 == 0 {
            game.hw.video.render(&mut pixels);
            for p in &pixels {
                hash.update(p.to_le_bytes());
            }
        }
        add_state(&mut hash, &game.hw.ram);
        if f % BLOCK == BLOCK - 1 {
            out.extend_from_slice(&std::mem::take(&mut hash).finalize()[..8]);
        }
    }
    out
}
fn sessions(part: usize) -> Vec<(u8, bool, u32, usize)> {
    let all = (0..66u8)
        .flat_map(|s| [(s, false, 2345999, 2400), (s, true, 7919, 4800)])
        .chain([
            (32, true, 104729, 9000),
            (65, true, 104729, 9000),
            (255, false, 0, 15000),
        ]);
    all.skip(part).step_by(RUNS).collect()
}
fn check(part: usize, game: impl Fn() -> Machine) {
    let path = format!("tests/stages-{part}.hash");
    let mut expected = if std::env::var_os("RECORD").is_some() {
        None
    } else {
        Some(std::fs::read(&path).unwrap())
    };
    let mut record = Vec::new();
    for (stage, strong, seed, frames) in sessions(part) {
        let found = session(&mut game(), stage, strong, seed, frames);
        if let Some(expected) = &mut expected {
            let rest = expected.split_off(found.len());
            let block = expected
                .chunks(8)
                .zip(found.chunks(8))
                .position(|(a, b)| a != b);
            if let Some(block) = block {
                let from = block * BLOCK;
                panic!(
                    "stage entry {stage}, powered up {strong}: differs within {BLOCK} frames of {from}"
                );
            }
            *expected = rest;
        }
        record.extend(found);
    }
    if expected.is_none() {
        std::fs::write(path, record).unwrap();
    }
}
macro_rules! parts {
    ($($name:ident: $part:expr,)*) => {$(
        #[test]
        #[ignore = "requires local US cartridge and release build for speed"]
        fn $name() {
            check($part, || {
                Machine::load(&std::fs::read("../Metal Storm (USA).nes").unwrap()).unwrap()
            });
        }
    )*};
}
parts! {
    stages_a: 0, stages_b: 1, stages_c: 2, stages_d: 3,
    stages_e: 4, stages_f: 5, stages_g: 6, stages_h: 7,
}
