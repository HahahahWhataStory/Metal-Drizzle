//! Immutable hashes from the previous 40,000-instruction runtime.
//! Each record contains a SHA-256 of the entire picture and mono audio,
//! then the first 16 bytes of a separate SHA-256 of stable game state.
//! The state skips references, which differ between builds.
use crate::ram::*;
use crate::{
    machine::Machine,
    reference::add_state,
    video::{H, W},
};
use sha2::{Digest, Sha256};

const FRAMES: usize = 6000;
const SCENARIOS: [&str; 5] = [
    "play-and-pause",
    "attract",
    "menu",
    "jump-and-fire",
    "camera",
];
const REFERENCE: &[u8; FRAMES * SCENARIOS.len() * 48] = include_bytes!("../tests/frames.sha256");

fn input(case: usize, f: usize) -> u8 {
    const START: u8 = 8;
    match case {
        0 => match f {
            30 | 250 | 560 | 590 => START,
            501..=540 => 128,
            620.. => 128 | ((f / 6 % 2) * 2) as u8 | u8::from(f % 80 < 25),
            _ => 0,
        },
        1 => 0,
        2 => {
            if f % 113 == 30 {
                START
            } else if f % 77 == 25 {
                32
            } else {
                0
            }
        }
        3 => {
            if f == 30 || f == 250 || f.is_multiple_of(700) {
                START
            } else if f > 500 {
                128 | 2 | if f % 64 < 12 { 17 } else { 0 }
            } else {
                0
            }
        }
        4 => {
            if f == 30 || f == 250 || f.is_multiple_of(1003) {
                START
            } else if f > 500 {
                let b = ((f as u32 / 9).wrapping_mul(2345999) >> 8) as u8;
                (b & 51) | if b & 4 == 0 { 64 } else { 128 }
            } else {
                0
            }
        }
        _ => unreachable!(),
    }
}
fn replay(case: usize) {
    let name = SCENARIOS[case];
    let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
    let mut pixels = vec![0u32; W * H];
    let mut bytes = vec![[0u8; 4]; W * H];
    let mut samples = [0f32; 800];
    let mut game = Machine::load(&rom).unwrap();
    let record = std::env::var_os("RECORD").is_some();
    let mut recorded = Vec::new();
    for f in 1..=FRAMES {
        let offset = (case * FRAMES + f - 1) * 48;
        let expected = &REFERENCE[offset..offset + 48];
        game.frame(input(case, f))
            .unwrap_or_else(|e| panic!("{name} frame {f}: {e}"));
        game.hw.mix(48000, &mut samples);
        game.hw.video.render(&mut pixels);
        for (dest, px) in bytes.iter_mut().zip(&pixels) {
            *dest = px.to_le_bytes()
        }
        let mut av = Sha256::new();
        av.update(bytes.as_flattened());
        av.update(samples.map(f32::to_le_bytes).as_flattened());
        let av = av.finalize();
        assert_eq!(&av[..], &expected[..32], "{name} frame {f} picture/audio");

        let ram = &game.hw.ram;
        let mut state = Sha256::new();
        if ram[FRAME_BUSY] & 128 == 0 {
            add_state(&mut state, ram);
        } else {
            // Interrupted draws can stop at different points inside a column.
            // Compare input, counters, modes, sprite list and random seed.
            state.update(&ram[FRAME_BUSY..=SUBMODE]);
            state.update(&ram[OAM_Y..COLLISION_GRID]);
            state.update(&ram[RANDOM_SEED..CAMERA_END]);
        }
        let state = state.finalize();
        if record {
            recorded.extend_from_slice(&av);
            recorded.extend_from_slice(&state[..16]);
            continue;
        }
        assert_eq!(&state[..16], &expected[32..], "{name} frame {f} state");
    }
    if record {
        std::fs::write(format!("target/{case}.part"), recorded).unwrap();
    }
}

// The replays are independent, so each is a test and they run in parallel.
macro_rules! replays {
    ($($name:ident: $case:expr,)*) => {
        $(
            #[test]
            #[ignore = "requires local US cartridge and release build for speed"]
            fn $name() {
                replay($case);
            }
        )*
        #[test]
        fn every_replay_has_a_test() {
            assert_eq!([$($case),*], std::array::from_fn::<usize, { SCENARIOS.len() }, _>(|i| i));
        }
    };
}
replays! {
    every_frame_play_and_pause: 0,
    every_frame_attract: 1,
    every_frame_menu: 2,
    every_frame_jump_and_fire: 3,
    every_frame_camera: 4,
}
