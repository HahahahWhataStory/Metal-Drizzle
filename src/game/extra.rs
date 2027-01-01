//! Title-screen extras. The original Start and Password paths still use the
//! cartridge's cursor and fade. A rush follows the boss entries in map order.
use super::{
    STAGES,
    battle::{Battle, Outcome},
    robot::Robot,
    rush::Run,
    screens::RED_ALERT,
};
use crate::{
    machine::Hardware,
    ram::{button::*, *},
    scene::Scene,
    video::Video,
};

#[derive(Default)]
pub(crate) struct Extra {
    menu: Option<usize>,
    on_extra: bool,
    held: u8,
    pub(super) rush: bool,
    pub(super) run: Run,
    pub(super) mirror: bool,
    supply: Option<Supply>,
    battle: Option<Battle>,
    /// The title, while the alert before a battle uses its memory.
    title: Option<Box<Title>>,
}

struct Title {
    ram: [u8; RAM_SIZE],
    video: Video,
}

struct Supply {
    next: u8,
    choices: [u8; 2],
    pos: [i32; 2],
    robot: Robot,
    tick: u32,
    ready: bool,
    collected: u8,
}

impl Extra {
    /// Another stage of the same game. It stays mirrored.
    pub(super) fn reset_run(&mut self) {
        *self = Self {
            mirror: self.mirror,
            ..Default::default()
        };
    }
    pub fn battling(&self) -> bool {
        self.battle.is_some()
    }
    /// Whether the players of a battle still have to press any button.
    pub fn getting_ready(&self) -> bool {
        self.battle.as_ref().is_some_and(Battle::waiting)
    }
}

const EQUIPMENT: [(usize, u8, &str); 4] = [
    (WEAPON, 0, "POWER BEAM"),
    (SHIELD, 1, "SHIELD"),
    (GRAVITY_ATTACK, 2, "GRAVITY"),
    (HEALTH, 9, "ARMOR"),
];

const EXTRA_LIFE: u8 = 5;
const POINTS: u8 = 4;

fn item_name(item: u8) -> &'static str {
    match item {
        EXTRA_LIFE => "EXTRA LIFE",
        POINTS => "4000 PTS",
        _ => EQUIPMENT.iter().find(|e| e.1 == item).unwrap().2,
    }
}

fn choices(r: &[u8]) -> [u8; 2] {
    let mut pool = Vec::new();
    for (field, item, _) in EQUIPMENT {
        if r[field] < 128 {
            pool.push(item);
        }
    }
    // Equipment adds up, so later rooms can run out of it.
    for item in [EXTRA_LIFE, POINTS] {
        if pool.len() < 2 {
            pool.push(item);
        }
    }
    let seed = usize::from(r[RANDOM_SEED]);
    let first = pool.swap_remove(seed % pool.len());
    [first, pool[(seed / (pool.len() + 1)) % pool.len()]]
}

impl Hardware {
    fn title_ready(&self) -> bool {
        let r = &self.ram;
        r[MODE_GROUP] == 0
            && r[MODE] == mode::TITLE
            && r[SUBMODE] == 0
            && r[TITLE_PALETTE_DELAY] == 0
    }

    pub(super) fn extra_input(&mut self) -> bool {
        if !self.title_ready() {
            return false;
        }
        let pad = self.ram[PAD1];
        let pressed = pad & !std::mem::replace(&mut self.extra.held, pad);

        let submenu = self.extra.menu.is_some();
        let mut row = self.title_row();
        let count = if submenu { 4 } else { 3 };
        if submenu || pressed & (UP | DOWN | SELECT) != 0 {
            self.ram[TITLE_IDLE..=TITLE_IDLE + 1].fill(0);
        }
        if pressed & UP != 0 {
            row = (row + count - 1) % count;
        }
        if pressed & (DOWN | SELECT) != 0 {
            row = (row + 1) % count;
        }
        if submenu {
            self.extra.menu = Some(row);
            let confirm = pressed & (START | A) != 0;
            if pressed & B != 0 || (confirm && row == 3) {
                self.extra.menu = None;
            } else if confirm && row == 1 {
                // The title starts the game as if Start was chosen there.
                self.extra = Extra {
                    mirror: true,
                    ..Default::default()
                };
                self.ram[TITLE_CURSOR] = 0;
                self.ram[PAD1] = START;
                return false;
            } else if confirm && row == 0 {
                self.extra.reset_run();
                self.extra.rush = true;
                self.begin_stage(self.next_boss(0).expect("first boss"));
            } else if confirm && row == 2 {
                self.sound_alert();
            }
            return true;
        }
        self.extra.on_extra = row == 2;
        self.ram[TITLE_CURSOR] = if row == 1 { 128 } else { 0 };
        if row == 2 && pressed & (START | A) != 0 {
            self.extra.menu = Some(0);
            return true;
        }
        // Consume navigation here so a held direction cannot skip a row.
        if pad & (UP | DOWN | SELECT) != 0 || row == 2 && pad & START != 0 {
            return true;
        }
        if pressed & A != 0 && pad & B == 0 && row != 2 {
            self.ram[PAD1] |= START;
        }
        false
    }

    fn title_row(&self) -> usize {
        self.extra.menu.unwrap_or_else(|| {
            if self.extra.on_extra {
                2
            } else {
                usize::from(self.ram[TITLE_CURSOR] >= 128)
            }
        })
    }

    fn next_boss(&self, from: u8) -> Option<u8> {
        (from..STAGES).find(|&level| self.data.stage(level).number[1] == 0)
    }

    /// Which fight of the rush a boss stage is, from one.
    pub(super) fn fight(&self, level: u8) -> usize {
        (0..=level)
            .filter(|&i| self.data.stage(i).number[1] == 0)
            .count()
    }

    /// After a fight: a supply room after every second one, or the next boss.
    pub(super) fn enter_supply(&mut self) {
        let Some(next) = self.next_boss(self.ram[LEVEL] + 1) else {
            self.win_game();
            return;
        };
        if self.fight(self.ram[LEVEL]) % 2 == 1 {
            self.begin_stage(next);
            return;
        }
        self.extra.supply = Some(Supply {
            next,
            choices: choices(&self.ram),
            pos: [128, 160],
            robot: Robot::new(false),
            tick: 0,
            ready: false,
            collected: 0,
        });
        let r = &mut self.ram;
        r[MODE] = mode::SUPPLY;
        r[SUBMODE] = 0;
        r[SKIP_SPRITE_BUILD] = 128;
        r[MUSIC_REQUEST] = 1;
        r[PRIORITY_SOUND] = 1;
        r[OBJ_ACTIVE + 1..OBJ_ACTIVE + OBJECT_SLOTS].fill(0);
        self.hide_sprites();
        self.blacken_palettes();
    }

    pub(super) fn supply_frame(&mut self) {
        let room = self.extra.supply.as_mut().unwrap();
        room.tick += 1;
        if room.collected > 0 {
            room.collected -= 1;
            if room.collected == 0 {
                let next = room.next;
                self.extra.supply = None;
                self.begin_stage(next);
            }
            return;
        }
        let pad = self.ram[PAD1];
        room.ready |= pad & SIDEWAYS == 0;
        if !room.ready {
            return;
        }
        let mut room = self.extra.supply.take().unwrap();
        room.robot.step(self, &mut room.pos, pad & !B, |x, y| {
            !(0..256).contains(&x) || !(32..176).contains(&y)
        });
        if (room.pos[0] - 128).abs() >= 68 && room.pos[1] >= 128 {
            let item = room.choices[usize::from(room.pos[0] > 128)];
            room.collected = 36;
            self.use_pickup(item);
        }
        self.extra.supply = Some(room);
    }

    pub(super) fn battle_frame(&mut self, pads: [u8; 2]) -> bool {
        let Some(mut battle) = self.extra.battle.take() else {
            return false;
        };
        match battle.play(self, pads) {
            Outcome::Continue => self.extra.battle = Some(battle),
            Outcome::Rematch => self.sound_alert(),
            Outcome::Quit => {
                // Whoever chose this must release the button before the menu.
                let pad = pads[0] | pads[1];
                self.extra.held = pad;
                self.ram[PAD1] = pad;
                self.ram[MUSIC_REQUEST] = 1;
            }
        }
        true
    }
    /// Show the cartridge's warning before a boss, and then the arena.
    fn sound_alert(&mut self) {
        self.extra.title = Some(Box::new(Title {
            ram: self.ram,
            video: self.video.clone(),
        }));
        self.ram[MUSIC_REQUEST] = 1;
        self.ram[MODE] = mode::ARENA;
        self.ram[SUBMODE] = 0;
        self.hide_sprites();
        self.blacken_palettes();
        self.load_text_colors();
        self.ram[FADE_CHANGED] = 128;
        self.show_screen(RED_ALERT);
    }
    /// Put the title back for the end of the battle. The arena does not use it.
    pub(super) fn leave_arena(&mut self) {
        if let Some(title) = self.extra.title.take() {
            let seed = self.ram[RANDOM_SEED];
            let width = self.video.width;
            self.ram = title.ram;
            self.video = title.video;
            self.video.width = width;
            self.ram[RANDOM_SEED] = seed;
            self.ram[PRIORITY_SOUND] = 1;
            self.ram[MUSIC_REQUEST] = 1;
        }
    }
    pub(super) fn enter_arena(&mut self) {
        self.leave_arena();
        self.extra.battle = Some(Battle::new());
        self.ram[MUSIC_REQUEST] = self.lookup(crate::tables::STAGE_MUSIC, 0);
    }

    pub fn mirrored(&self) -> bool {
        let r = &self.ram;
        if !self.extra.mirror || r[MODE_GROUP] != 0 {
            return false;
        }
        let mode = if r[MODE] == mode::FADE {
            r[SAVED_MODE]
        } else {
            r[MODE]
        };
        match mode {
            mode::PLAY | mode::PAUSE | mode::BOSS_DEFEAT => true,
            mode::LOST_LIFE => r[SUBMODE] < 4,
            mode::INTRO => self.between_stages() || self.video.stage_view().is_some(),
            mode::STAGE_CLEAR => matches!(r[SUBMODE],0..=5|14..=16|18..=19),
            _ => false,
        }
    }
    pub(super) fn screen_input(&self, pad: u8) -> u8 {
        if self.mirrored() {
            (pad & !SIDEWAYS) | ((pad & LEFT) << 1) | ((pad & RIGHT) >> 1)
        } else {
            pad
        }
    }
    pub fn extra_scene(&self, width: u32) -> Option<Scene> {
        if let Some(b) = &self.extra.battle {
            return Some(b.draw(self, width));
        }
        if let Some(room) = &self.extra.supply {
            let mut s = Scene::plain(width, 0x0f);
            let offset = (width as i32 - 256) / 2;
            let number = self.fight(room.next);
            s.centered(28, "BOSS RUSH", 0x25, 2);
            s.centered(55, &format!("NEXT - BOSS {number:02}"), 0x30, 1);
            s.centered(
                204,
                if room.collected == 0 {
                    "WALK TO ONE POWER-UP"
                } else {
                    "EQUIPPED!"
                },
                0x30,
                1,
            );
            room.robot.draw(
                &mut s,
                self,
                [offset + room.pos[0], room.pos[1] - 8],
                0,
                false,
            );
            for (i, item) in room.choices.iter().enumerate() {
                let x = offset + if i == 0 { 48 } else { 208 };
                let name = item_name(*item);
                let selected = (room.pos[0] - 128).signum() == if i == 0 { -1 } else { 1 };
                let color = if selected { 0x2a } else { 0x21 };
                s.text((x - 4 * name.len() as i32, 92), name, color, 1);
                if room.collected == 0 {
                    let y = 135 + (room.tick / 12 % 2) as i32 * 3;
                    s.pickup(self, [x, y + 6], *item);
                }
                s.fill([x - 22, 164], [44, 4], color);
            }
            s.fill([offset + 28, 22], [200, 48], 0x0f);
            s.fill([offset + 28, 198], [200, 20], 0x0f);
            for x in [offset + 48, offset + 208] {
                s.fill([x - 44, 86], [88, 20], 0x0f);
            }
            s.stage_one(self, [width as usize, 256], -8, 0, |_, y| {
                if !(32..192).contains(&y) {
                    1
                } else if y == 176 {
                    11
                } else {
                    9
                }
            });
            return Some(s);
        }
        self.results_scene(width)
    }

    pub fn title_options(&self, s: &mut Scene, width: u32) {
        if !self.title_ready() {
            return;
        }
        let center = width as i32 / 2;
        let options: &[&str] = if self.extra.menu.is_some() {
            &["BOSS RUSH", "MIRROR MODE", "2P BATTLE", "BACK"]
        } else {
            &["START", "PASSWORD", "EXTRA"]
        };
        let start = if options.len() == 4 { 121 } else { 130 };
        for (i, label) in options.iter().enumerate() {
            let y = start + i as i32 * 16;
            let selected = i == self.title_row();
            s.centered(y, label, if selected { 0x30 } else { 0x17 }, 1);
            if selected {
                let w = if options.len() == 4 { 136 } else { 80 };
                s.fill([center - w / 2, y - 2], [w as u32, 12], 0x11);
            }
        }
        s.fill([center - 80, 118], [160, 64], 0x0f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Machine;

    #[test]
    fn rewards_are_distinct_and_exclude_equipped_items() {
        let mut r = [0; RAM_SIZE];
        r[SHIELD] = 128;
        r[HEALTH] = 128;
        for seed in 0..=255 {
            r[RANDOM_SEED] = seed;
            let [a, b] = choices(&r);
            assert!(matches!((a, b), (0, 2) | (2, 0)));
        }
        // With one or nothing left to equip, other rewards fill the room.
        for (missing, expected) in [(Some(GRAVITY_ATTACK), [2, 5]), (None, [4, 5])] {
            for (field, ..) in EQUIPMENT {
                r[field] = if missing == Some(field) { 0 } else { 128 };
            }
            for seed in 0..=255 {
                r[RANDOM_SEED] = seed;
                let mut found = choices(&r);
                found.sort();
                assert_eq!(found, expected);
            }
        }
    }

    fn tap(g: &mut Machine, pad: u8) {
        g.frame_two([pad, 0]).unwrap();
        g.frame_two([0, 0]).unwrap();
    }
    fn title() -> Machine {
        let mut g = Machine::load(&std::fs::read(crate::ROM).unwrap()).unwrap();
        for _ in 0..400 {
            g.frame_two([0, 0]).unwrap();
        }
        assert!(g.hw.title_ready());
        tap(&mut g, DOWN);
        tap(&mut g, DOWN);
        tap(&mut g, START);
        assert_eq!(g.hw.extra.menu, Some(0));
        g
    }

    #[test]
    #[ignore = "requires local US cartridge"]
    fn rush_visits_all_fights() {
        let mut g = title();
        tap(&mut g, START);
        let mut owned = Vec::new();
        let levels = [2, 5, 8, 10, 12, 15, 18, 20, 22, 24, 26, 28, 30, 32];
        for (i, level) in levels.into_iter().enumerate() {
            for _ in 0..900 {
                g.frame_two([0, 0]).unwrap();
                if g.hw.ram[MODE] == mode::PLAY && g.pending.is_none() {
                    break;
                }
            }
            assert_eq!(g.hw.ram[MODE], mode::PLAY, "boss entry {level}");
            assert_eq!(g.hw.ram[LEVEL], level);
            // Skip the combat, exercise the actual defeat sequence.
            g.hw.defeat_boss();
            if level == 32 {
                g.frame_two([0, 0]).unwrap();
                assert_eq!(
                    g.hw.ram[SUBMODE],
                    super::super::stage_clear::step::START_ENDING
                );
                for _ in 0..200 {
                    g.frame_two([0, 0]).unwrap();
                }
                assert_eq!(g.hw.ram[MODE], mode::RESULTS);
                break;
            }
            for _ in 0..800 {
                g.frame_two([0, 0]).unwrap();
                if g.hw.extra.supply.is_some() || g.hw.ram[LEVEL] != level {
                    break;
                }
            }
            if i % 2 == 0 {
                assert!(g.hw.extra.supply.is_none());
                assert_eq!(g.hw.ram[LEVEL], levels[i + 1]);
                continue;
            }
            let room = g.hw.extra.supply.as_ref().expect("supply room");
            // Take equipment from either side while there is any.
            let equips = |side: usize| EQUIPMENT.iter().any(|e| e.1 == room.choices[side]);
            let side = if equips(i / 2 % 2) {
                i / 2 % 2
            } else {
                1 - i / 2 % 2
            };
            let item = room.choices[side];
            if let Some(e) = EQUIPMENT.iter().find(|e| e.1 == item) {
                owned.push(e.0);
            }
            let lives = g.hw.ram[LIVES];
            g.frame_two([0, 0]).unwrap();
            for _ in 0..50 {
                g.frame_two([[LEFT, RIGHT][side], 0]).unwrap();
            }
            for &field in &owned {
                assert_eq!(g.hw.ram[field], 128, "pickup {item} after {level}");
            }
            assert_eq!(g.hw.ram[LIVES], lives + u8::from(item == EXTRA_LIFE));
            for _ in 0..36 {
                g.frame_two([0, 0]).unwrap();
            }
            assert!(g.hw.extra.supply.is_none());
        }
        assert_eq!(owned.len(), EQUIPMENT.len());
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn rush_continues_at_the_lost_fight() {
        let mut g = title();
        tap(&mut g, START);
        for (i, level) in [2, 5].into_iter().enumerate() {
            g.hw.begin_stage(level);
            for _ in 0..900 {
                g.frame_two([0, 0]).unwrap();
                if g.hw.ram[MODE] == mode::PLAY && g.pending.is_none() {
                    break;
                }
            }
            assert_eq!(g.hw.ram[LEVEL], level);
            let digits = SCORE_DIGITS..SCORE_DIGITS + 7;
            g.hw.ram[digits].copy_from_slice(&[0, 0, 5, 2, 0, 0, 0]);
            g.hw.ram[MODE] = mode::LOST_LIFE;
            g.hw.ram[SUBMODE] = 4;
            for _ in 0..3000 {
                // The score waits for Start before the menu appears.
                let score = g.hw.ram[MODE] == mode::LOST_LIFE && g.hw.ram[SUBMODE] == 5;
                g.frame_two([if score { START } else { 0 }, 0]).unwrap();
                if g.hw.ram[MODE] == mode::LOST_LIFE && g.hw.ram[SUBMODE] == 8 {
                    break;
                }
            }
            assert_eq!([g.hw.ram[MODE], g.hw.ram[SUBMODE]], [mode::LOST_LIFE, 8]);
            for _ in 0..10 {
                g.frame_two([0, 0]).unwrap();
            }
            tap(&mut g, START);
            for _ in 0..900 {
                g.frame_two([0, 0]).unwrap();
                if g.hw.ram[MODE] == mode::PLAY && g.pending.is_none() {
                    break;
                }
            }
            assert_eq!(g.hw.ram[MODE], mode::PLAY);
            assert_eq!(g.hw.ram[LEVEL], level);
            assert!(g.hw.extra.rush);
            assert_eq!(g.hw.extra.run.lost_points, 2500 * (i as u32 + 1));
        }
    }

    #[test]
    #[ignore = "requires local US cartridge"]
    fn title_extras_and_battle_return() {
        let mut g = title();
        tap(&mut g, DOWN);
        tap(&mut g, DOWN);
        tap(&mut g, START);
        assert!(!g.hw.extra.battling());
        let mut alert = 0;
        while !g.hw.extra.battling() {
            g.frame_two([0, 0]).unwrap();
            alert += 1;
            assert!(alert < 600);
        }
        println!("The alert takes {alert} frames");
        assert!(alert > 60);
        assert!(g.hw.extra.getting_ready());
        g.frame_two([0, 0]).unwrap();
        g.frame_two([A, A]).unwrap();
        for _ in 0..215 {
            g.frame_two([RIGHT, LEFT]).unwrap();
        }
        assert!(!g.hw.extra.getting_ready());
        assert!(g.hw.extra_scene(256).is_some());
        tap(&mut g, START);
        tap(&mut g, B);
        assert!(!g.hw.extra.battling());
        assert!(!g.hw.extra.mirror);
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn mirror_mode_starts_a_game_and_ends_at_the_title() {
        for button in [START, A] {
            let mut g = title();
            tap(&mut g, DOWN);
            assert!(!g.hw.extra.mirror);
            tap(&mut g, button);
            let play = |g: &mut Machine| {
                for _ in 0..900 {
                    g.frame_two([0, 0]).unwrap();
                    if g.hw.ram[MODE] == mode::PLAY && g.pending.is_none() {
                        return;
                    }
                }
                panic!("no game");
            };
            play(&mut g);
            assert_eq!(g.hw.ram[LEVEL], 0);
            assert!(g.hw.mirrored());
            assert_eq!(g.hw.screen_input(LEFT | A), RIGHT | A);
            // The stage menu stays in this game.
            g.select_stage(3);
            g.frame_two([0, 0]).unwrap();
            play(&mut g);
            assert_eq!(g.hw.ram[LEVEL], 3);
            assert!(g.hw.mirrored());
            g.hw.restart_title();
            assert!(!g.hw.extra.mirror);
        }
    }
}
