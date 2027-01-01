//! The widescreen view. Enemies load, wake up and disappear at the edges of the
//! wide picture instead of the original one. Boss rooms, recorded demos and the
//! original view keep the original rules.
//!
//! The cartridge keeps tiles and collision only for the area around its own
//! screen, and its sprite list holds one screen. Objects farther away get the
//! terrain around them for as long as their own code runs.
//!
//! The picture shows each object as one metasprite, at any width. It is always
//! complete, and only the edge of the view cuts it. The game keeps its own list
//! of sprites, because its rules depend on it.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    tables,
    video::{Cell, Metasprite, Video, W},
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

struct DrawnObject {
    /// The cells still lack their tiles, because these depend on the banks.
    picture: Metasprite,
    tiles: Vec<u8>,
    /// The tile bank that its object asks for.
    own: Option<Bank>,
}
/// What the objects put on the screen and beside it.
#[derive(Default)]
struct Drawn {
    objects: Vec<DrawnObject>,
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

    /// Whether the player is on the way to the next part of a stage. Only the
    /// player is visible until that part is loaded.
    pub(super) fn between_stages(&self) -> bool {
        self.ram[STAGE_CONTINUES] >= 128
            && matches!(
                (self.ram[MODE], self.ram[SUBMODE]),
                (mode::PLAY, 2) | (mode::INTRO, _)
            )
    }
    /// The place of the original picture in a wide one between two stages. It
    /// moves from the end of the last stage to the start of the next, along with
    /// the player, who walks from the right to the left.
    pub fn passage(&self, width: u32) -> Option<i32> {
        /// Where the player starts to walk, and how far.
        const START: i32 = 0xe4;
        const WAY: i32 = START - 4;
        let spare = width as i32 - SCREEN;
        if !self.wide || spare <= 0 || !self.between_stages() {
            return None;
        }
        let level = self.ram[LEVEL];
        let origin = |level: u8, at_end: bool| {
            let stage = self.data.stage(level);
            if !stage.scrolls() {
                return spare / 2;
            }
            let camera = if at_end {
                stage.width as i32 * 32 - SCREEN
            } else {
                0
            };
            camera - view_left(camera, stage.width, width)
        };
        let next = origin(level, false);
        if self.ram[MODE] != mode::PLAY {
            return Some(next);
        }
        let last = origin(level.checked_sub(1)?, true);
        let left = (self.video.sprites.player - (START - WAY)).clamp(0, WAY);
        Some(next + (last - next) * left / WAY)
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
    pub(super) fn load_enemies(&mut self) {
        let hw = &mut self.hw;
        if !hw.wide_stage() {
            let last = (hw.ptr(CAMERA_XLO).wrapping_add(8) >> 4) + AHEAD;
            hw.enemies_to = hw.enemies_to.min(last.min(255) as u8);
            return;
        }
        let columns = hw.data.stage(hw.ram[LEVEL]).width * 2;
        let last = usize::from(hw.view_edges().1) / 16 + 1;
        let last = last.min(columns - 1).min(127) as u8;
        // As in the original, going back and returning loads a column again.
        hw.enemies_to = hw.enemies_to.min(last);
        while self.hw.enemies_to < last {
            self.hw.enemies_to += 1;
            self.load_column_enemies(self.hw.enemies_to);
        }
    }
    fn load_column_enemies(&mut self, column: u8) {
        let work: [u8; OBJECT_SLOT] = self.hw.ram[PPU_CTRL_SHADOW..VRAM_QUEUE].try_into().unwrap();
        let (number, flag) = (self.hw.ram[STREAM_COLUMN], self.hw.ram[SKIP_ENEMIES]);
        let terrain = self.hw.load_terrain(u16::from(column) * 16);
        self.hw.ram[STREAM_COLUMN] = column;
        self.hw.ram[SKIP_ENEMIES] = 0;
        let colors: [u8; 16] = self.hw.ram[..16].try_into().unwrap();
        self.load_column_objects();
        if self.hw.ram[..16] != colors {
            // Send the new palettes as soon as the upload queue is free.
            self.hw.ram[PALETTE_UPLOAD] = 128;
        }
        self.hw.restore_terrain(terrain);
        (self.hw.ram[STREAM_COLUMN], self.hw.ram[SKIP_ENEMIES]) = (number, flag);
        self.hw.ram[PPU_CTRL_SHADOW..VRAM_QUEUE].copy_from_slice(&work);
    }
    /// Some events send enemies in from the right edge of the screen.
    pub(super) fn stage_event(&mut self, event: u8) {
        let from_edge = matches!(event, 0x0a..=0x0d | 0x22);
        if !from_edge || !self.hw.wide_stage() {
            return self.run_stage_event(event);
        }
        let camera = self.hw.ptr(CAMERA_XLO);
        let edge = self.hw.view_edges().1;
        self.hw.put_ptr(CAMERA_XLO, edge - W as u16);
        let terrain = self.hw.load_terrain(edge);
        self.run_stage_event(event);
        self.hw.restore_terrain(terrain);
        self.hw.put_ptr(CAMERA_XLO, camera);
    }

    /// Build the original sprite list, and the complete one that is shown.
    pub(super) fn build_sprite_lists(&mut self) -> Result<(), String> {
        let wide = self.hw.wide_stage();
        if wide && self.hw.enemies_to == AHEAD as u8 && self.hw.stage_fades_in() {
            // The first enemies fade in together with the stage.
            let shown: [u8; 16] = self.hw.ram[..16].try_into().unwrap();
            self.load_enemies();
            // The fade brings their colors in by itself.
            self.hw.ram[..16].copy_from_slice(&shown);
        }
        let mut before = self.hw.ram;
        self.build_sprites()?;
        let mut after = self.hw.ram;
        before[SPRITE_PASS] = after[SPRITE_PASS];

        let mut view = Drawn::default();
        self.hw.ram = before;
        self.draw_objects(&mut view);
        let ram = &mut after;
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
                if after[VISIBLE + slot] < 128 {
                    after[VISIBLE + slot] = 128;
                    for speed in [VELOCITY_X, VELOCITY_Y] {
                        after[speed + slot] = before[speed + slot];
                    }
                }
            }
        }
        let sprites = view.objects.into_iter().map(|object| {
            let mut banks = banks;
            if let Some((window, bank)) = object.own {
                banks[2 + window] = bank;
            }
            let mut picture = object.picture;
            for (cell, tile) in picture.cells.iter_mut().zip(object.tiles) {
                if let Some(cell) = cell {
                    cell.tiles = Video::tall_sprite(&banks, invert, tile);
                }
            }
            picture
        });
        let list = &mut self.hw.video.next_sprites;
        list.sprites = sprites.collect();
        list.list.copy_from_slice(&after[OAM_Y..COLLISION_GRID]);
        let camera = u16::from_le_bytes([after[CAMERA_XLO], after[CAMERA_XLO + 1]]);
        let player = u16::from_le_bytes([after[OBJ_XLO], after[OBJ_XHI]]);
        list.player = i32::from(player) - i32::from(camera);

        self.hw.ram = before;
        self.hw.ram[OAM_Y..COLLISION_GRID].fill(HIDDEN);
        if self.hw.ram[HUD_HIDDEN] < 128 {
            self.hw.draw_hud(0, 0);
        }
        let digits = self.hw.ram[OAM_Y..COLLISION_GRID].as_chunks::<4>().0;
        let digits = digits.iter().filter(|digit| digit[0] < 239);
        let digits = digits.map(|&[y, tile, attr, x]| Metasprite {
            x: x.into(),
            y: y.into(),
            columns: 1,
            cells: vec![Some(Cell {
                tiles: Video::tall_sprite(&banks, invert, tile),
                attr,
                colors: None,
            })],
        });
        self.hw.video.next_sprites.hud = digits.collect();
        self.hw.ram = after;
        Ok(())
    }

    /// Draw every object completely, the player in front. Each one gets an empty
    /// sprite list and a place in the corner, where nothing cuts it.
    fn draw_objects(&mut self, view: &mut Drawn) {
        let hw = &mut self.hw;
        let (left, right) = hw.view_edges();
        let camera = i32::from(hw.ptr(CAMERA_XLO));
        let (left, right) = (i32::from(left) - camera, i32::from(right) - camera);
        let definitions = hw.data.entry(tables::SPRITES_ROOT, 0);
        hw.put_ptr(SPRITE_TABLE_PTR, definitions);
        let loops = hw.ram[VERTICAL_WRAP] != 0;
        // Loading an enemy replaces a shared palette. In a wide picture that
        // could recolor others, so each keeps its own except during a fade.
        let steady = hw.steady_colors();
        // Beside the original screen, or on it.
        let mut banks = [[None; 4]; 2];
        for slot in 0..OBJECT_SLOTS {
            let hw = &mut self.hw;
            let active = hw.ram[OBJ_ACTIVE + slot];
            if active == 0 || slot == 0 && active & hw.ram[SLOT_ZERO_MASK] & 128 == 0 {
                continue;
            }
            let kind = hw.ram[OBJ_TYPE + slot];
            let (x, y) = hw.screen_place(slot);
            let (x, y) = (i32::from(x as i16), i32::from(y as i16));
            hw.ram[OAM_Y..COLLISION_GRID].fill(HIDDEN);
            hw.ram[OAM_BOUNDARY] = 0;
            hw.ram[SPRITE_CURSOR] = 4;
            if hw.draw_slot_at(slot, (0, 0)).is_err() {
                continue;
            }
            let ram = &self.hw.ram;
            let parts = ram[OAM_Y..COLLISION_GRID].as_chunks::<4>().0;
            let parts = || parts.iter().filter(|part| part[0] < HIDDEN);
            let Some(columns) = parts().map(|part| usize::from(part[3]) / 8 + 1).max() else {
                continue;
            };
            let rows = parts().map(|part| usize::from(part[0]) / 16 + 1).max();
            let count = columns * rows.unwrap_or(0);
            let (mut cells, mut tiles) = (vec![None; count], vec![0; count]);
            for &[dy, tile, attr, dx] in parts() {
                let place = usize::from(dy) / 16 * columns + usize::from(dx) / 8;
                let colors = self.hw.data.own_colors(kind, attr & 3);
                tiles[place] = tile;
                cells[place] = Some(Cell {
                    tiles: [0; 2],
                    attr,
                    colors: colors.filter(|_| steady),
                });
            }
            let picture = Metasprite {
                x,
                y,
                columns,
                cells,
            };
            let window = usize::from(ram[SPRITE_TILE_BUFFER] >> 6);
            let own = (kind < 128 && ram[SPRITE_BANK] != 0).then_some((window, ram[SPRITE_BANK]));
            for (x, y, _) in picture.parts() {
                let y = if loops { y % 240 } else { y };
                if x + 8 > left && x < right && (0..239).contains(&y) {
                    view.seen[slot] = true;
                    if let Some((window, bank)) = own {
                        banks[usize::from((0..SCREEN).contains(&x))][window] = Some(bank);
                    }
                }
            }
            let below = y + 16 * picture.rows() as i32 - 240;
            if loops && below > 0 {
                // The other end of a looping stage shows the rest.
                view.objects.push(DrawnObject {
                    picture: Metasprite {
                        y: y - 240,
                        ..picture.clone()
                    },
                    tiles: tiles.clone(),
                    own,
                });
            }
            view.objects.push(DrawnObject {
                picture,
                tiles,
                own,
            });
        }
        // Where two objects want different tiles, the original screen wins.
        let [beside, on_screen] = banks;
        view.banks = std::array::from_fn(|window| on_screen[window].or(beside[window]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data::STAGES, game::Cheat, reference::pad};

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
                let original: Vec<_> = original
                    .map(|s| (i32::from(s[3]), i32::from(s[0]), s[2]))
                    .collect();
                if list.list != video.oam {
                    // The original list is shown, which may only happen while empty.
                    assert!(original.is_empty(), "stage {stage} frame {f}");
                    continue;
                }
                let shown: Vec<_> = list
                    .sprites
                    .iter()
                    .chain(&list.hud)
                    .flat_map(Metasprite::parts)
                    .map(|(x, y, cell)| (x, y, cell.attr))
                    .collect();

                // Parts outside the screen were never in the original list.
                let on_screen =
                    |s: &&(i32, i32, u8)| (0..SCREEN).contains(&s.0) && (0..239).contains(&s.1);
                let count = shown.iter().filter(on_screen).count();
                more += u32::from(count > original.len());
                for sprite in &original {
                    assert!(shown.contains(sprite), "stage {stage} frame {f} {sprite:?}");
                }
            }
        }
        println!("{more} of {frames} frames did not fit in the original list");
        assert!(more > 0);
    }
    /// The player walks from one part of a stage to the next without jumps, and
    /// stays on the same side in a mirrored game.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn player_walks_smoothly_between_stages() {
        let mut walks = 0;
        for stage in 0..STAGES as u8 - 1 {
            for mirror in [false, true] {
                let [mut game] = games();
                // On the way to a boss, the player is not visible.
                let data = &game.hw.data;
                if !data.stage(stage).scrolls() || data.stage(stage + 1).number[1] == 0 {
                    continue;
                }
                game.hw.wide = true;
                game.hw.video.width = MAX_WIDTH;
                game.hw.extra.mirror = mirror;
                game.hw.cheats.toggle(Cheat::Invincible);
                let (mut playing, mut left) = (0, false);
                let mut before: Option<f32> = None;
                let mut walked = false;
                for f in 0..1200 {
                    if f == 40 {
                        game.select_stage(stage);
                    }
                    let ram = &mut game.hw.ram;
                    let play = ram[MODE] == mode::PLAY && ram[SUBMODE] == 0;
                    playing += u32::from(f > 60 && play && game.pending.is_none());
                    if playing == 20 && !left {
                        // Leave right away, as if at the end of the stage.
                        left = true;
                        let end = game.hw.ptr(CAMERA_END);
                        let [lo, hi] = (end + 0xe4).to_le_bytes();
                        game.hw.put_ptr(CAMERA_XLO, end);
                        game.hw.ram[OBJ_XLO] = lo;
                        game.hw.ram[OBJ_XHI] = hi;
                        game.hw.ram[SUBMODE] = 1;
                    }
                    game.frame(0).unwrap();
                    let hw = &game.hw;
                    if !left || hw.ram[LEVEL] == stage {
                        continue;
                    }
                    if hw.ram[MODE] == mode::PLAY && hw.ram[SUBMODE] == 0 {
                        break;
                    }
                    // Buffers 8 to 15 hold the colors of the player.
                    let colors = &hw.video.palette[16..24];
                    let visible = (0..8).any(|i| i % 4 != 0 && colors[i] != 15);
                    if !visible || hw.video.sprites.sprites.is_empty() {
                        before = None;
                        continue;
                    }
                    let scene = crate::scene::Scene::display(hw, MAX_WIDTH);
                    let x = scene.quads[0].at[0];
                    if let Some(before) = before {
                        let step = if mirror { x - before } else { before - x };
                        assert!(
                            (-1. ..=24.).contains(&step),
                            "stage {stage} mirror {mirror} frame {f}: {before} to {x}"
                        );
                    } else {
                        let x = if mirror {
                            428. - x - scene.quads[0].size[0]
                        } else {
                            x
                        };
                        assert!(x > 380., "stage {stage} mirror {mirror} starts at {x}");
                    }
                    walked = true;
                    before = Some(x);
                }
                walks += u32::from(walked);
                println!("stage {stage} mirror {mirror}: walked {walked}, ends at {before:?}");
            }
        }
        assert!(walks >= 6, "{walks}");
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
