//! What the GPU draws: a background made of tiles, and quads on top of it.
//! Nothing here holds pixels. The game and the port menu both end up as a scene.
use crate::ram::*;
use crate::{
    machine::Hardware,
    play::widescreen::view_left,
    video::{H, LETTERS, RGB, W, glyph},
};
use bytemuck::{Pod, Zeroable};

/// Background tiles in a scene, including those partly out of view.
pub const COLUMNS: usize = 64;
pub const ROWS: usize = 31;
/// A tile that shows only the backdrop, or a cell that shows nothing.
const BLANK: u32 = 1 << 31;

// Parts of a cell, above the number of its tile.
const FLIP_X: u32 = 1 << 28;
const FLIP_Y: u32 = 1 << 29;
/// Hidden by the background.
const BEHIND: u32 = 1 << 30;

// Kinds of quads.
const SOLID: u32 = 1;
/// Limited to the area that the game uses for sprites.
const SPRITE: u32 = 2;

/// Matches `View` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct View {
    pub size: [u32; 2],
    /// How far the first tile starts outside the picture.
    fine: [u32; 2],
    /// First and last column, exclusive, of the background and of sprites.
    background: [i32; 2],
    sprites: [i32; 2],
    palette: [u32; 16],
}
/// A rectangle with a grid of cells: a whole metasprite, or a line of text.
/// Matches the instance attributes in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Quad {
    at: [i32; 2],
    size: [u32; 2],
    /// Width and height in cells.
    grid: [u32; 2],
    /// The first cell, or the color of a solid quad.
    first: u32,
    flags: u32,
}
/// An 8 by 8 pixel part of a quad.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Cell {
    tile: u32,
    colors: [u32; 3],
}
impl Cell {
    const EMPTY: Self = Self {
        tile: BLANK,
        colors: [0; 3],
    };
    fn new(tile: u32, attr: u8, colors: [u32; 3]) -> Self {
        let mut tile = tile;
        for (bit, flag) in [(64, FLIP_X), (128, FLIP_Y), (32, BEHIND)] {
            if attr & bit != 0 {
                tile |= flag;
            }
        }
        Self { tile, colors }
    }
}

pub struct Scene {
    pub view: View,
    pub tiles: Vec<u32>,
    /// From front to back. The first visible pixel wins.
    pub quads: Vec<Quad>,
    /// What the quads show.
    pub cells: Vec<Cell>,
}

impl Scene {
    /// A single color.
    pub fn plain(width: u32, color: u8) -> Self {
        let mut palette = [0; 16];
        palette[0] = RGB[usize::from(color)];
        Self {
            view: View {
                size: [width, H as u32],
                fine: [0; 2],
                background: [0; 2],
                sprites: [0, width as i32],
                palette,
            },
            tiles: vec![BLANK; COLUMNS * ROWS],
            quads: Vec::new(),
            cells: Vec::new(),
        }
    }
    /// The game's picture. If the width allows, stages continue on both sides.
    /// Other screens stay in the middle.
    pub fn game(hw: &Hardware, width: u32) -> Self {
        let video = &hw.video;
        let mut scene = Self::plain(width, 0);
        scene.view.palette = std::array::from_fn(|i| video.color(video.palette[i]));
        let spare = width as i32 - W as i32;
        let stage = video
            .stage_view()
            .filter(|&(level, _)| spare > 0 && hw.wide_stage() && level == hw.ram[LEVEL]);
        // The tile column at the left edge, and the place of the original picture.
        let (left, origin);
        if let Some((level, at)) = stage {
            left = view_left(at, hw.data.stage(level).width, width);
            origin = at - left;
            scene.view.background = [0, width as i32];
        } else {
            origin = spare / 2;
            left = i32::from(video.scroll[0]) + 256 * i32::from(video.ctrl & 1) - origin;
            let clip = |shown: u8| [origin + if shown != 0 { 0 } else { 8 }, origin + W as i32];
            scene.view.background = clip(video.mask & 2);
            scene.view.sprites = clip(video.mask & 4);
        }
        let top = usize::from(video.scroll[1]) + 240 * usize::from(video.ctrl >> 1 & 1);
        scene.view.fine = [left.rem_euclid(8) as u32, top as u32 % 8];

        if video.mask & 8 != 0 {
            for row in 0..ROWS {
                for column in 0..=width as usize / 8 {
                    let x = left.div_euclid(8) + column as i32;
                    let y = top / 8 + row;
                    let tile = match stage {
                        Some((level, _)) => stage_tile(hw, level, x as usize, y),
                        None => Some(map_tile(hw, x.rem_euclid(64) as usize, y)),
                    };
                    if let Some((tile, palette)) = tile {
                        let base = usize::from(video.ctrl & 16 != 0) * 4096;
                        let at = base + usize::from(tile) * 16;
                        let tile = if stage.is_some() {
                            video.wide_tile(at)
                        } else {
                            video.tile(at)
                        };
                        scene.tiles[row * COLUMNS + column] = tile | u32::from(palette) << 16;
                    }
                }
            }
        }
        if video.mask & 16 != 0 {
            scene.add_sprites(hw, origin, stage.is_some());
        }
        scene
    }
    fn add_sprites(&mut self, hw: &Hardware, origin: i32, wide: bool) {
        let video = &hw.video;
        let colors = |attr: u8| {
            let palette = 16 + 4 * usize::from(attr & 3);
            [1, 2, 3].map(|i| video.palette[palette + i])
        };
        // Other routines can change the original list later. Then it counts.
        if video.sprites.list == video.oam && video.ctrl & 32 != 0 {
            // The score and the timer move to the edge of a wide picture.
            let edge = if wide { 0 } else { origin };
            let sprites = video.sprites.sprites.iter().map(|s| (s, origin));
            for (s, left) in sprites.chain(video.sprites.hud.iter().map(|s| (s, edge))) {
                // Each cell has an upper and a lower tile.
                for (i, row) in s.cells.chunks(s.columns).flat_map(|r| [(0, r), (1, r)]) {
                    self.cells.extend(row.iter().map(|cell| {
                        let Some(cell) = cell else {
                            return Cell::EMPTY;
                        };
                        let own = cell.colors.filter(|_| wide);
                        let colors = own.unwrap_or_else(|| colors(cell.attr));
                        let half = i ^ usize::from(cell.attr >> 7);
                        let colors = colors.map(|c| video.color(c));
                        Cell::new(cell.tiles[half], cell.attr, colors)
                    }));
                }
                // Sprites appear one line below their position.
                let at = [s.x + left, s.y + 1];
                self.quad(at, [s.columns, 2 * s.rows()], 1, SPRITE);
            }
            return;
        }
        for &[y, tile, attr, x] in video.oam.as_chunks::<4>().0 {
            if y >= 239 {
                continue;
            }
            let x = i32::from(x) + origin;
            if video.ctrl & 32 != 0 {
                let base = usize::from(tile & 1) * 4096 + usize::from(tile & 254) * 16;
                let tiles = [base, base + 16].map(|a| video.tile(a));
                self.sprite((x, y), &tiles, attr, colors(attr).map(|c| video.color(c)));
            } else {
                let base = usize::from(video.ctrl >> 3 & 1) * 4096 + usize::from(tile) * 16;
                let tiles = [video.tile(base)];
                self.sprite((x, y), &tiles, attr, colors(attr).map(|c| video.color(c)));
            }
        }
    }
    /// A single sprite of the original list.
    fn sprite(&mut self, (x, y): (i32, u8), tiles: &[u32], attr: u8, colors: [u32; 3]) {
        let mut cells: Vec<_> = tiles.iter().map(|&t| Cell::new(t, attr, colors)).collect();
        if attr & 128 != 0 {
            cells.reverse();
        }
        self.cells.extend(cells);
        self.quad([x, i32::from(y) + 1], [1, tiles.len()], 1, SPRITE);
    }
    /// The same picture with a quad for each cell.
    #[cfg(test)]
    pub fn split(&self) -> Self {
        let mut quads = Vec::new();
        for quad in &self.quads {
            for i in 0..quad.grid[0] * quad.grid[1] {
                let (x, y) = (i % quad.grid[0], i / quad.grid[0]);
                quads.push(Quad {
                    at: [quad.at[0] + 8 * x as i32, quad.at[1] + 8 * y as i32],
                    size: [8; 2],
                    grid: [1; 2],
                    first: quad.first + i,
                    ..*quad
                });
            }
        }
        Self {
            view: self.view,
            tiles: self.tiles.clone(),
            quads,
            cells: self.cells.clone(),
        }
    }
    /// Show the cells that were added last.
    fn quad(&mut self, at: [i32; 2], grid: [usize; 2], scale: u32, flags: u32) {
        let size = grid.map(|n| n as u32 * 8 * scale);
        self.quads.push(Quad {
            at,
            size,
            grid: grid.map(|n| n as u32),
            first: (self.cells.len() - grid[0] * grid[1]) as u32,
            flags,
        });
    }
    /// Text in the cartridge's lettering, independent of the game's banks.
    pub fn text(&mut self, (x, y): (i32, i32), text: &str, color: u8, scale: u32) {
        let colors = [RGB[usize::from(color)]; 3];
        self.cells.extend(text.bytes().map(|c| match glyph(c) {
            Some(glyph) => Cell::new((LETTERS * 64 + glyph) as u32, 0, colors),
            None => Cell::EMPTY,
        }));
        self.quad([x, y], [text.len(), 1], scale, 0);
    }
    pub fn centered(&mut self, y: i32, text: &str, color: u8, scale: u32) {
        let x = (self.view.size[0] as i32 - 8 * scale as i32 * text.len() as i32) / 2;
        self.text((x, y), text, color, scale);
    }
    pub fn fill(&mut self, at: [i32; 2], size: [u32; 2], color: u8) {
        self.quads.push(Quad {
            at,
            size,
            grid: [1; 2],
            first: RGB[usize::from(color)],
            flags: SOLID,
        });
    }
}

/// A tile and its palette from the game's tile map, which is two screens wide.
fn map_tile(hw: &Hardware, x: usize, y: usize) -> (u8, u8) {
    let video = &hw.video;
    let page = video.nt(x / 32 * 1024 + y / 30 % 2 * 2048);
    let (x, y) = (x % 32, y % 30);
    let attr = video.tiles[page + 960 + y / 4 * 8 + x / 4];
    (
        video.tiles[page + y * 32 + x],
        attr >> ((y & 2) * 2 + (x & 2)) & 3,
    )
}
/// A tile of a stage. The tile map has the latest state, but only near the camera.
fn stage_tile(hw: &Hardware, level: u8, x: usize, y: usize) -> Option<(u8, u8)> {
    let loaded = hw.video.columns[x / 2 % 32];
    if loaded.is_some_and(|c| c.level == level && usize::from(c.number) == x / 2) {
        return Some(map_tile(hw, x % 64, y));
    }
    let stage = hw.data.stage(level);
    if x / 4 >= stage.width {
        return None;
    }
    let y = y % 30;
    let id = *stage.blocks.get(y / 4 * stage.width + x / 4)?;
    let block = hw.data.block_sets[stage.block_set].get(usize::from(id))?;
    Some((
        block.tiles[y % 4 * 4 + x % 4],
        block.palettes >> ((y & 2) * 2 + (x & 2)) & 3,
    ))
}
