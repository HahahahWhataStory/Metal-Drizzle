//! The widescreen view. Enemies load, wake up and disappear at the edges of the
//! wide picture instead of the original one. Boss rooms, recorded demos and the
//! original view keep the original rules.
//!
//! The cartridge keeps tiles and collision only for the area around its own
//! screen, and its sprite list holds one screen. Objects farther away get the
//! terrain around them for as long as their own code runs, and the sprites come
//! from the game's own routines with the camera moved one screen to each side.
//!
//! The same routines fill the complete sprite list, which is shown at any width.
//! The game keeps its own list, because its rules depend on it.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::{at, tables},
    video::{PlacedSprite, Video, W},
};

/// Widest view. Enemies act on its edges even if the window shows less, so the
/// shape of the window does not change the game.
pub const MAX_WIDTH: u32 = 428;
const SCREEN: i32 = W as i32;
/// Marks an unused entry of the sprite list.
const HIDDEN: u8 = 240;
/// The cartridge loads the column this far ahead of its camera.
pub(super) const AHEAD: u16 = 17;
/// The collision map: fifteen rows of cells, used in turn by all columns.
const GRID: std::ops::Range<usize> = COLLISION_GRID..COLLISION_GRID + GRID_COLUMNS * 15;
const GRID_COLUMNS: usize = 20;
/// The tile banks that the next picture will use.
type Grid = [u8; GRID_COLUMNS * 15];

/// A window for sprite tiles, and the tile bank in it.
type Bank = (usize, u8);

struct DrawnSprite {
    slot: usize,
    sprite: PlacedSprite,
    tile: u8,
    /// The tile bank that its object asks for.
    own: Option<Bank>,
}
/// What the objects put on the screen and beside it.
#[derive(Default)]
struct Drawn {
    sprites: Vec<DrawnSprite>,
    /// The bank wanted in each of the four windows for sprites.
    banks: [Option<u8>; 4],
    /// Which objects are in view.
    seen: [bool; OBJECT_SLOTS],
}

/// The left edge of a view that surrounds the original screen where it can, and
/// stops at the ends of the stage.
pub fn view_left(camera: i32, blocks: usize, width: u32) -> i32 {
    let spare = width as i32 - SCREEN;
    (camera - spare / 2).clamp(0, (blocks as i32 * 32 - width as i32).max(0))
}

impl Hardware {
    /// The mode of the game. A fade belongs to the mode that asked for it.
    fn mode(&self) -> u8 {
        match self.ram[MODE] {
            mode::FADE => self.ram[SAVED_MODE],
            mode => mode,
        }
    }
    /// Whether the widescreen rules apply at the moment.
    pub fn wide_stage(&self) -> bool {
        self.wide && self.mode() != mode::TITLE && self.data.stage(self.ram[LEVEL]).scrolls()
    }
    /// The area in which objects are in view.
    pub(super) fn view_edges(&self) -> (u16, u16) {
        if self.wide_stage() {
            let stage = self.data.stage(self.ram[LEVEL]);
            let camera = self.ptr(CAMERA_XLO).into();
            let left = view_left(camera, stage.width, MAX_WIDTH) as u16;
            (left, left + MAX_WIDTH as u16)
        } else {
            let camera = self.ptr(CAMERA_XLO);
            (camera, camera.wrapping_add(W as u16))
        }
    }
    /// The scroll position if the original screen always were in the middle.
    pub(super) fn wide_center(&self) -> Option<i32> {
        let spare = self.video.width as i32 - SCREEN;
        if spare <= 0 || !self.wide_stage() {
            return None;
        }
        // The scroll registers can be a frame behind the camera.
        let camera = self.ptr(CAMERA_XLO);
        let behind = self.ram[SCROLL_X].wrapping_sub(camera as u8) as i8;
        let scroll = i32::from(camera) + i32::from(behind);
        let stage = self.data.stage(self.ram[LEVEL]);
        Some(view_left(scroll, stage.width, self.video.width) + spare / 2)
    }

    /// Whether the object colors are complete, and not in the middle of a fade.
    fn steady_colors(&self) -> bool {
        (0..16).all(|i| i % 4 == 3 || self.ram[i] == self.ram[PALETTE_BACKUP + i])
    }

    /// Whether a stage is on its way in, and no longer black.
    fn stage_fades_in(&self) -> bool {
        // Moving backgrounds come first. Their palette is the last one.
        let colors = self.ram[PALETTE_BACKUP + 16..PALETTE_BACKUP + 28]
            .iter()
            .any(|&color| color != 15);
        self.mode() == mode::INTRO && colors && self.video.stage_view().is_some()
    }

    /// The collision cells of one stage column, from top to bottom.
    fn column_terrain(&self, column: usize) -> [u8; 15] {
        let stage = self.data.stage(self.ram[LEVEL]);
        let set = &self.data.block_sets[stage.block_set];
        std::array::from_fn(|row| {
            let at = row / 2 * stage.width + column / 2;
            let id = stage.blocks.get(at).filter(|_| column / 2 < stage.width);
            let block = id.and_then(|&id| set.get(usize::from(id)));
            block.map_or(0, |b| b.collision[row % 2 * 2 + column % 2])
        })
    }
    /// Put the terrain around a position into the collision map, unless it is
    /// there already. Returns the previous map.
    fn load_terrain(&mut self, x: u16) -> Option<Grid> {
        if !self.wide_stage() || x >= 0x8000 {
            return None;
        }
        let middle = usize::from(x / 16);
        let level = self.ram[LEVEL];
        // Objects look at most a few cells to each side.
        let present = (middle.saturating_sub(2)..=middle + 4).all(|column| {
            self.terrain[column % GRID_COLUMNS]
                .is_some_and(|c| c.level == level && usize::from(c.number) == column)
        });
        if present {
            return None;
        }
        let saved = self.ram[GRID].try_into().unwrap();
        let first = middle.saturating_sub(8);
        for column in first..first + GRID_COLUMNS {
            for (row, cell) in self.column_terrain(column).into_iter().enumerate() {
                self.ram[GRID.start + row * GRID_COLUMNS + column % GRID_COLUMNS] = cell;
            }
        }
        Some(saved)
    }
    pub(super) fn terrain_around(&mut self, slot: usize) -> Option<Grid> {
        self.load_terrain(self.object_position(slot).0)
    }
    pub(super) fn restore_terrain(&mut self, saved: Option<Grid>) {
        if let Some(saved) = saved {
            self.ram[GRID].copy_from_slice(&saved);
        }
    }
}

impl Machine {
    /// Load the enemies and items of each column just before it comes into view.
    pub(super) fn load_enemies(&mut self) -> Result<(), String> {
        let hw = &mut self.hw;
        if !hw.wide_stage() {
            let last = (hw.ptr(CAMERA_XLO).wrapping_add(8) >> 4) + AHEAD;
            hw.enemies_to = hw.enemies_to.min(last.min(255) as u8);
            return Ok(());
        }
        let columns = hw.data.stage(hw.ram[LEVEL]).width * 2;
        let last = usize::from(hw.view_edges().1) / 16 + 1;
        let last = last.min(columns - 1).min(127) as u8;
        // As in the original, going back and returning loads a column again.
        hw.enemies_to = hw.enemies_to.min(last);
        while self.hw.enemies_to < last {
            self.hw.enemies_to += 1;
            self.load_column_enemies(self.hw.enemies_to)?;
        }
        Ok(())
    }
    fn load_column_enemies(&mut self, column: u8) -> Result<(), String> {
        let reg = self.reg;
        let work: [u8; OBJECT_SLOT] = self.hw.ram[PPU_CTRL_SHADOW..VRAM_QUEUE].try_into().unwrap();
        let (number, flag) = (self.hw.ram[STREAM_COLUMN], self.hw.ram[SKIP_ENEMIES]);
        let terrain = self.hw.load_terrain(u16::from(column) * 16);
        self.hw.ram[STREAM_COLUMN] = column;
        self.hw.ram[SKIP_ENEMIES] = 0;
        let colors: [u8; 16] = self.hw.ram[..16].try_into().unwrap();
        let result = self.call(at::COMMON_CE45, at::COMMON_CC57);
        if self.hw.ram[..16] != colors {
            // Send the new palettes as soon as the upload queue is free.
            self.hw.ram[PALETTE_UPLOAD] = 128;
        }
        self.hw.restore_terrain(terrain);
        (self.hw.ram[STREAM_COLUMN], self.hw.ram[SKIP_ENEMIES]) = (number, flag);
        self.hw.ram[PPU_CTRL_SHADOW..VRAM_QUEUE].copy_from_slice(&work);
        self.reg = reg;
        result
    }
    /// Some events send enemies in from the right edge of the screen.
    pub(super) fn stage_event(&mut self, event: u16) -> Result<(), String> {
        let from_edge = matches!(event, at::STAGE_EVENT_0A | at::STAGE_EVENT_22);
        if !from_edge || !self.hw.wide_stage() {
            return self.call(event, at::ACTORS_8266);
        }
        let camera = self.hw.ptr(CAMERA_XLO);
        let edge = self.hw.view_edges().1;
        self.hw.put_ptr(CAMERA_XLO, edge - W as u16);
        let terrain = self.hw.load_terrain(edge);
        let result = self.call(event, at::ACTORS_8266);
        self.hw.restore_terrain(terrain);
        self.hw.put_ptr(CAMERA_XLO, camera);
        result
    }

    /// Build the original sprite list, and the complete one that is shown.
    pub(super) fn build_sprite_lists(&mut self) -> Result<(), String> {
        let wide = self.hw.wide_stage();
        if wide && self.hw.enemies_to == AHEAD as u8 && self.hw.stage_fades_in() {
            // The first enemies fade in together with the stage.
            let shown: [u8; 16] = self.hw.ram[..16].try_into().unwrap();
            self.load_enemies()?;
            // The fade brings their colors in by itself.
            self.hw.ram[..16].copy_from_slice(&shown);
        }
        let mut before = (self.hw.ram, self.reg);
        self.build_sprites()?;
        let mut after = (self.hw.ram, self.reg);
        before.0[SPRITE_PASS] = after.0[SPRITE_PASS];

        let mut view = Drawn::default();
        // The original screen comes last, so its tile banks win.
        let sides: &[i32] = if wide { &[-SCREEN, SCREEN, 0] } else { &[0] };
        for &side in sides {
            (self.hw.ram, self.reg) = before;
            self.draw_side(side, &mut view);
        }
        let ram = &mut after.0;
        if wide {
            // Objects load their tile banks when they are seen, here also beside
            // the original screen. Others, such as shots, rely on those banks.
            for (window, bank) in view.banks.iter().enumerate() {
                if let Some(bank) = bank.filter(|&bank| bank != ram[CHR_BANKS + 2 + window]) {
                    ram[CHR_BANKS + 2 + window] = bank;
                    ram[CHR_DIRTY] = 128;
                }
            }
        }
        let mut banks = self.hw.video.banks;
        let mut invert = self.hw.video.invert;
        if ram[CHR_DIRTY] != 0 {
            banks.copy_from_slice(&ram[CHR_BANKS..CHR_BANKS + 6]);
            invert = false;
        }
        if wide {
            for slot in (0..OBJECT_SLOTS).filter(|&slot| view.seen[slot]) {
                // Off the original screen, enemies would wait and hold their fire.
                if after.0[VISIBLE + slot] < 128 {
                    after.0[VISIBLE + slot] = 128;
                    for speed in [VELOCITY_X, VELOCITY_Y] {
                        after.0[speed + slot] = before.0[speed + slot];
                    }
                }
            }
        }
        // The same objects are always in front, starting with the player.
        view.sprites.sort_by_key(|sprite| sprite.slot);
        let sprites = view.sprites.into_iter().map(|drawn| {
            let mut banks = banks;
            if let Some((window, bank)) = drawn.own {
                banks[2 + window] = bank;
            }
            PlacedSprite {
                tiles: Video::tall_sprite(&banks, invert, drawn.tile),
                ..drawn.sprite
            }
        });
        let list = &mut self.hw.video.next_sprites;
        list.sprites = sprites.collect();
        list.list.copy_from_slice(&after.0[OAM_Y..COLLISION_GRID]);

        (self.hw.ram, self.reg) = before;
        self.hw.ram[OAM_Y..COLLISION_GRID].fill(HIDDEN);
        if self.hw.ram[HUD_HIDDEN] < 128 {
            self.draw_hud(0, 0);
        }
        let digits = self.hw.ram[OAM_Y..COLLISION_GRID].as_chunks::<4>().0;
        let digits = digits.iter().filter(|digit| digit[0] < 239);
        let digits = digits.map(|&[y, tile, attr, x]| PlacedSprite {
            x: x.into(),
            y,
            attr,
            tiles: Video::tall_sprite(&banks, invert, tile),
            colors: None,
        });
        self.hw.video.next_sprites.hud = digits.collect();
        (self.hw.ram, self.reg) = after;
        Ok(())
    }

    /// Draw every object on a copy of the screen that lies to one side. Notes
    /// which objects are inside the view.
    fn draw_side(&mut self, side: i32, view: &mut Drawn) {
        let hw = &mut self.hw;
        let (left, right) = hw.view_edges();
        let definitions = hw.data.entry(tables::SPRITES_ROOT, 0);
        hw.put_ptr(SPRITE_TABLE_PTR, definitions);
        let original = i32::from(hw.ptr(CAMERA_XLO));
        let camera = (original + side) as u16;
        hw.put_ptr(CAMERA_XLO, camera);
        // Loading an enemy replaces a shared palette. In a wide picture that
        // could recolor others, so each keeps its own except during a fade.
        let steady = hw.steady_colors();
        for slot in 0..OBJECT_SLOTS {
            let active = self.hw.ram[OBJ_ACTIVE + slot];
            if active == 0 || slot == 0 && active & self.hw.ram[SLOT_ZERO_MASK] & 128 == 0 {
                continue;
            }
            // Some effects never check whether they are on the screen.
            let kind = self.hw.ram[OBJ_TYPE + slot];
            let unclipped = kind >= 128 && {
                let entry = u16::from(kind & 127);
                matches!(
                    self.hw.data.entry(tables::SPECIAL_DRAWS, entry),
                    at::SPECIAL_DRAW_HANDLERS_05
                        | at::SPECIAL_DRAW_HANDLERS_06
                        | at::SPECIAL_DRAW_HANDLERS_07
                        | at::SPECIAL_DRAW_HANDLERS_08
                )
            };
            let x = self.hw.object_position(slot).0.wrapping_sub(camera);
            if unclipped && x >= 256 {
                continue;
            }
            self.hw.ram[OAM_Y..COLLISION_GRID].fill(HIDDEN);
            self.hw.ram[OAM_BOUNDARY] = 0;
            self.reg.x = slot as u8;
            self.reg.y = 4;
            if self.draw_slot(slot, at::COMMON_EBEA).is_err() {
                continue;
            }
            let ram = &self.hw.ram;
            let window = usize::from(ram[SPRITE_TILE_BUFFER] >> 6);
            let own = (kind < 128 && ram[SPRITE_BANK] != 0).then_some((window, ram[SPRITE_BANK]));
            for s in ram[OAM_Y..COLLISION_GRID].as_chunks::<4>().0 {
                let &[y, tile, attr, at] = s;
                if y >= 239 || unclipped && u16::from(at) < x {
                    continue;
                }
                let at = i32::from(at) + side;
                let world = original + at;
                if world + 8 > left.into() && world < right.into() {
                    view.seen[slot] = true;
                    if let Some((window, bank)) = own {
                        view.banks[window] = Some(bank);
                    }
                }
                let colors = self.hw.data.own_colors(kind, attr & 3);
                let sprite = PlacedSprite {
                    x: at,
                    y,
                    attr,
                    tiles: [0; 2],
                    colors: colors.filter(|_| steady),
                };
                view.sprites.push(DrawnSprite {
                    slot,
                    sprite,
                    tile,
                    own,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data::STAGES, play::cheats::Cheat, reference::pad};

    fn games<const N: usize>() -> [Machine; N] {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        std::array::from_fn(|_| Machine::load(&rom).unwrap())
    }
    /// Everything in the original list is in the complete one, which also has
    /// what did not fit.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn no_sprite_is_dropped() {
        let (mut frames, mut more) = (0, 0);
        for (stage, mut game) in (0..STAGES).zip(games::<STAGES>()) {
            for cheat in [Cheat::Invincible, Cheat::FullPower] {
                game.hw.cheats.toggle(cheat);
            }
            for f in 0..3000 {
                if f == 400 {
                    game.select_stage(stage as u8);
                }
                let buttons = if f < 400 { 0 } else { pad(f, 977, 7919) };
                game.frame(buttons).unwrap();
                let video = &game.hw.video;
                let ram = &game.hw.ram;
                // The scenes of the ending place their few sprites themselves.
                if f < 400 || ram[MODE] != mode::PLAY || ram[MODE_GROUP] != 0 {
                    continue;
                }
                frames += 1;
                let list = &video.sprites;
                let original = video.oam.as_chunks::<4>().0.iter().filter(|s| s[0] < 239);
                let original: Vec<_> = original.map(|s| (i32::from(s[3]), s[0], s[2])).collect();
                if list.list != video.oam {
                    // The original list is shown, which may only happen while empty.
                    assert!(original.is_empty(), "stage {stage} frame {f}");
                    continue;
                }
                let shown: Vec<_> = list
                    .sprites
                    .iter()
                    .chain(&list.hud)
                    .map(|s| (s.x, s.y, s.attr))
                    .collect();

                more += u32::from(shown.len() > original.len());
                for sprite in &original {
                    assert!(shown.contains(sprite), "stage {stage} frame {f} {sprite:?}");
                }
            }
        }
        println!("{more} of {frames} frames did not fit in the original list");
        assert!(more > 0);
    }
    #[test]
    fn view_stops_at_the_ends_of_a_stage() {
        assert_eq!(view_left(0, 64, 428), 0);
        assert_eq!(view_left(86, 64, 428), 0);
        assert_eq!(view_left(500, 64, 428), 414);
        assert_eq!(view_left(1792, 64, 428), 2048 - 428);
        assert_eq!(view_left(0, 8, 428), 0);
    }
    /// Demos need the original rules, and boss rooms have nothing more to show.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn demos_and_boss_rooms_keep_the_original_rules() {
        let rooms = (0..STAGES as u8).filter(|&s| !games::<1>()[0].hw.data.stage(s).scrolls());
        for stage in rooms.map(Some).chain([None]) {
            let [mut plain, mut wide] = games();
            wide.hw.wide = true;
            wide.hw.video.width = MAX_WIDTH;
            for f in 0..if stage.is_some() { 900 } else { 12000 } {
                for game in [&mut plain, &mut wide] {
                    if let Some(stage) = stage.filter(|_| f == 40) {
                        game.hw.cheats.toggle(Cheat::Invincible);
                        game.select_stage(stage);
                    }
                    let playing = game.hw.ram[MODE] != mode::TITLE;
                    game.frame(if playing { pad(f, 977, 7919) } else { 0 })
                        .unwrap();
                }
                // A boss can lead straight to the next stage.
                if stage.is_some_and(|s| f > 100 && plain.hw.ram[LEVEL] != s) {
                    break;
                }
                // The screen after a demo no longer uses the objects.
                if stage.is_some() || plain.hw.ram[MODE] == mode::TITLE {
                    assert!(plain.hw.ram == wide.hw.ram, "stage {stage:?} frame {f}");
                }
            }
        }
    }
    /// Walk through the stages and watch every enemy of the map arrive.
    fn arrivals(stages: std::ops::Range<u8>) {
        let (mut seen, mut active, mut full, mut most) = (0, 0, 0, 0);
        for stage in stages {
            let [mut game] = games();
            if !game.hw.data.stage(stage).scrolls() {
                continue;
            }
            game.hw.wide = true;
            game.hw.video.width = MAX_WIDTH;
            for cheat in [
                Cheat::Invincible,
                Cheat::StopTimer,
                Cheat::Lives,
                Cheat::FullPower,
            ] {
                game.hw.cheats.toggle(cheat);
            }
            let mut before = None;
            for f in 0..5000 {
                if f == 40 {
                    game.select_stage(stage);
                }
                let playing = game.hw.ram[MODE] == 0;
                game.frame(if playing { pad(f, 977, 2345999) } else { 0 })
                    .unwrap_or_else(|e| panic!("stage {stage} frame {f}: {e}"));
                let hw = &game.hw;
                if f < 60
                    || hw.ram[MODE] != 0
                    || hw.ram[LEVEL] != stage
                    || !hw.wide_stage()
                    || game.pending.is_some()
                {
                    before = None;
                    continue;
                }
                let (left, right) = hw.view_edges();
                assert!(hw.enemies_to > AHEAD as u8, "stage {stage} starts empty");
                let slots: [(u8, u8); OBJECT_SLOTS] =
                    std::array::from_fn(|slot| (hw.ram[OBJ_ACTIVE + slot], hw.ram[CONTACT + slot]));
                let used = slots[4..].iter().filter(|s| s.0 != 0).count();
                most = most.max(used);
                full += usize::from(used == 20);
                // Everything in view must be awake.
                for (slot, s) in slots.iter().enumerate().skip(4) {
                    let x = hw.object_position(slot).0;
                    if s.0 >= 128 && (left + 40..right - 40).contains(&x) {
                        active += usize::from(hw.ram[VISIBLE + slot] >= 128);
                        seen += 1;
                    }
                }
                if let Some((old, edge)) = before {
                    let old: [(u8, u8); OBJECT_SLOTS] = old;
                    for (slot, s) in slots.iter().enumerate().skip(4) {
                        // The map's own objects remember their column.
                        let column = u16::from(s.1 & 127);
                        let fresh = old[slot].0 == 0 && s.0 >= 128 && s.1 != 128;
                        let x = hw.object_position(slot).0;
                        if fresh && x / 16 == column && !old.iter().any(|o| o.1 == s.1) {
                            assert!(
                                x + 8 >= edge,
                                "stage {stage} frame {f}: slot {slot} at {x} under {edge}, kind {}",
                                hw.ram[OBJ_TYPE + slot]
                            );
                        }
                    }
                }
                before = Some((slots, right));
                // Every loaded column must match the map.
                for c in hw.terrain.iter().flatten().filter(|c| c.level == stage) {
                    let c = usize::from(c.number);
                    let cells = hw.column_terrain(c);
                    let same = (0..15).all(|row| {
                        hw.ram[GRID.start + row * GRID_COLUMNS + c % GRID_COLUMNS] == cells[row]
                    });
                    assert!(same || c >= hw.data.stage(stage).width * 2, "column {c}");
                }
            }
        }
        // Nearly all. Some hide on purpose, or jump above the screen.
        println!("{active} of {seen} awake, at most {most} objects, {full} frames full");
        assert!(active * 100 >= seen * 97);
    }
    macro_rules! parts {
        ($($name:ident: $stages:expr,)*) => {$(
            #[test]
            #[ignore = "requires local US cartridge"]
            fn $name() {
                arrivals($stages);
            }
        )*};
    }
    parts! {
        enemies_arrive_a: 0..5, enemies_arrive_b: 5..15, enemies_arrive_c: 15..18,
        enemies_arrive_d: 18..26, enemies_arrive_e: 26..33,
    }
}
