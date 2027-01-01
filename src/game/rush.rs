//! The record of a boss rush, and the screen that shows it after the last fight.
use crate::{
    machine::{Hardware, Machine},
    ram::{button::*, *},
    scene::Scene,
};

const FIGHTS: usize = 14;
const ITEMS: usize = 10;
/// The music of the cartridge's own screen after a stage.
const RESULT_MUSIC: u8 = 60;
/// A button that was still pressed in the fight must not skip the screen.
const SHOWN_FRAMES: u32 = 60;

#[derive(Default)]
pub(super) struct Run {
    /// Frames of play in each fight, with the lost attempts.
    frames: [u32; FIGHTS],
    deaths: [u32; FIGHTS],
    items: [u32; ITEMS],
    /// What the score lost whenever the player continued.
    pub(super) lost_points: u32,
    results: Option<Results>,
}

struct Results {
    points: u32,
    tick: u32,
    released: bool,
    leaving: bool,
}

fn score(r: &[u8]) -> u32 {
    let digits = r[SCORE_DIGITS..SCORE_DIGITS + 7].iter().rev();
    // Zeros at the start can be blank.
    digits.fold(0, |sum, &d| sum * 10 + if d < 10 { d.into() } else { 0 })
}
fn clock(frames: u32) -> String {
    let seconds = frames / 60;
    let hundredths = frames % 60 * 100 / 60;
    format!("{}:{:02}.{hundredths:02}", seconds / 60, seconds % 60)
}

impl Run {
    pub(super) fn add_item(&mut self, item: u8) {
        if let Some(count) = self.items.get_mut(usize::from(item)) {
            *count += 1;
        }
    }
}

impl Hardware {
    fn rush_fight(&self) -> Option<usize> {
        let fight = self.fight(self.ram[LEVEL]).checked_sub(1)?;
        (self.extra.rush && fight < FIGHTS).then_some(fight)
    }
    /// Count this frame, unless the game is paused or between two attempts.
    pub(super) fn time_fight(&mut self) {
        if self.extra.rush
            && self.ram[MODE] == mode::PLAY
            && let Some(fight) = self.rush_fight()
        {
            self.extra.run.frames[fight] += 1;
        }
    }
    pub(super) fn count_death(&mut self) {
        if let Some(fight) = self.rush_fight() {
            self.extra.run.deaths[fight] += 1;
        }
    }
    /// Continuing takes most of the score away. The result still has it.
    pub(super) fn keep_points(&mut self, reset: impl FnOnce(&mut [u8])) {
        let before = score(&self.ram);
        reset(&mut self.ram);
        self.extra.run.lost_points += before.saturating_sub(score(&self.ram));
    }

    pub(super) fn show_results(&mut self) {
        self.extra.run.results = Some(Results {
            points: self.extra.run.lost_points + score(&self.ram),
            tick: 0,
            released: false,
            leaving: false,
        });
        let r = &mut self.ram;
        r[MODE] = mode::RESULTS;
        r[SUBMODE] = 0;
        r[SKIP_SPRITE_BUILD] = 128;
        r[MUSIC_REQUEST] = RESULT_MUSIC;
        r[OBJ_ACTIVE + 1..OBJ_ACTIVE + OBJECT_SLOTS].fill(0);
        self.hide_sprites();
        self.blacken_palettes();
    }

    pub(super) fn results_scene(&self, width: u32) -> Option<Scene> {
        let run = &self.extra.run;
        let results = run.results.as_ref()?;
        let mut s = Scene::plain(width, 0x0f);
        let left = (width as i32 - 256) / 2 + 24;
        let right = left + 208;
        let write = |s: &mut Scene, end: i32, y: i32, text: &str, color: u8| {
            s.text((end - 8 * text.len() as i32, y), text, color, 1);
        };
        s.centered(8, "RUSH COMPLETE", 0x25, 2);
        s.text((left, 32), "POINTS", 0x21, 1);
        write(&mut s, right, 32, &results.points.to_string(), 0x30);

        s.text((left, 50), "POWER-UPS", 0x21, 1);
        let mut x = right;
        for (item, &count) in run.items.iter().enumerate().rev() {
            if count == 0 {
                continue;
            }
            if count > 1 {
                let count = count.to_string();
                write(&mut s, x, 50, &count, 0x30);
                x -= 8 * count.len() as i32 + 1;
            }
            s.pickup(self, [x - 8, 54], item as u8);
            x -= 20;
        }
        if x == right {
            write(&mut s, right, 50, "NONE", 0x30);
        }

        let time = left + 136;
        write(&mut s, time, 68, "TIME", 0x21);
        write(&mut s, right, 68, "DEATHS", 0x21);
        let row = |s: &mut Scene, y: i32, name: &str, frames: u32, deaths: u32, color: u8| {
            s.text((left, y), name, color, 1);
            write(s, time, y, &clock(frames), color);
            write(s, right, y, &deaths.to_string(), color);
        };
        for (i, (&frames, &deaths)) in run.frames.iter().zip(&run.deaths).enumerate() {
            let name = format!("BOSS {:02}", i + 1);
            row(&mut s, 80 + 9 * i as i32, &name, frames, deaths, 0x30);
        }
        let (frames, deaths) = (run.frames.iter().sum(), run.deaths.iter().sum());
        s.fill([left, 207], [208, 1], 0x21);
        row(&mut s, 211, "TOTAL", frames, deaths, 0x2a);
        if results.tick >= SHOWN_FRAMES && results.tick / 32 % 2 == 1 {
            s.centered(226, "PRESS START", 0x25, 1);
        }
        Some(s)
    }
}

impl Machine {
    pub(super) fn results_frame(&mut self) {
        let h = &mut self.hw;
        let Some(results) = &mut h.extra.run.results else {
            return;
        };
        if results.leaving {
            // The music had a frame to stop.
            self.failure = self.start().err();
            self.hw.skip_title();
            return;
        }
        results.tick += 1;
        let pressed = h.ram[PAD1] & (START | A) != 0;
        results.released |= !pressed;
        if pressed && results.released && results.tick >= SHOWN_FRAMES {
            results.leaving = true;
            h.ram[MUSIC_REQUEST] = 1;
            h.ram[PRIORITY_SOUND] = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::lost_life::BLANK;

    #[test]
    fn times_and_scores_are_readable() {
        assert_eq!(clock(0), "0:00.00");
        assert_eq!(clock(59), "0:00.98");
        assert_eq!(clock(60 * 754 + 30), "12:34.50");
        let mut r = [0; RAM_SIZE];
        r[SCORE_DIGITS..SCORE_DIGITS + 7].copy_from_slice(&[0, 5, 4, 3, BLANK, BLANK, BLANK]);
        assert_eq!(score(&r), 3450);
    }

    #[test]
    #[ignore = "requires local US cartridge"]
    fn a_rush_ends_with_its_record() {
        let mut g = Machine::load(&std::fs::read(crate::ROM).unwrap()).unwrap();
        for _ in 0..400 {
            g.frame_two([0, 0]).unwrap();
        }
        let play = |g: &mut Machine| {
            for _ in 0..900 {
                g.frame_two([0, 0]).unwrap();
                if g.hw.ram[MODE] == mode::PLAY && g.pending.is_none() {
                    return;
                }
            }
            panic!("no fight");
        };
        g.hw.extra.rush = true;
        g.hw.begin_stage(32);
        play(&mut g);
        assert_eq!(g.hw.extra.run.frames[..13], [0; 13]);
        let before = g.hw.extra.run.frames[13];
        for _ in 0..10 {
            g.frame_two([0, 0]).unwrap();
        }
        assert_eq!(g.hw.extra.run.frames[13], before + 10);

        // Armor takes the first hit, which is no death.
        for health in [128, 0] {
            g.hw.ram[HEALTH] = health;
            for (place, value) in [(SAVED_MODE, 0), (SAVED_SUBMODE, 0), (NMI_COUNT, 0)] {
                g.hw.ram[place] = value;
            }
            g.hw.ram[MODE] = mode::LOST_LIFE;
            g.hw.ram[SUBMODE] = 0;
            play(&mut g);
            assert_eq!(g.hw.extra.run.deaths[13], u32::from(health == 0));
        }
        g.hw.ram[SCORE_DIGITS..SCORE_DIGITS + 7].copy_from_slice(&[0, 0, 5, 2, 0, 0, 0]);
        g.hw.extra.run.lost_points = 1000;
        g.hw.defeat_boss();
        // Start is held from the fight on. It must not skip the results.
        for _ in 0..400 {
            g.frame_two([START, 0]).unwrap();
            assert_eq!(g.hw.ram[MODE_GROUP], 0, "ending scene");
        }
        assert_eq!(g.hw.ram[MODE], mode::RESULTS);
        assert_eq!(g.hw.extra.run.results.as_ref().unwrap().points, 3500);
        assert!(g.hw.extra_scene(256).is_some());
        g.frame_two([0, 0]).unwrap();
        g.frame_two([0, 0]).unwrap();
        for _ in 0..8 {
            g.frame_two([START, 0]).unwrap();
        }
        assert!(g.hw.extra_scene(256).is_none());
        assert!(!g.hw.extra.rush);
        // The menu follows without the scenes before it, and stays.
        let menu =
            |h: &Hardware| [h.ram[MODE_GROUP], h.ram[MODE], h.ram[SUBMODE]] == [0, mode::TITLE, 0];
        let mut frames = 0;
        while !menu(&g.hw) {
            g.frame_two([0, 0]).unwrap();
            frames += 1;
            assert!(frames < 120, "no menu");
        }
        println!("The menu appears after {frames} frames");
        for _ in 0..300 {
            g.frame_two([0, 0]).unwrap();
            assert!(menu(&g.hw), "the menu did not stay");
        }
        g.frame_two([START, 0]).unwrap();
        play(&mut g);
        assert_eq!(g.hw.ram[LEVEL], 0);
    }
}
