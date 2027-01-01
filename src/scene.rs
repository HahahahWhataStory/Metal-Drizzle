//! What the GPU draws: a background made of tiles, and quads on top of it.
//! Nothing here holds pixels. The game and the port menu both end up as a scene.
use crate::ram::*;
use crate::{
    game::view_left,
    machine::Hardware,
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
/// See-through, with the opacity in the next byte.
const FADED: u32 = 4;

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
    /// Pixels of the picture for each pixel of the game, and padding.
    pub detail: [f32; 4],
}
/// A rectangle with a grid of cells: a whole metasprite, or a line of text.
/// Matches the instance attributes in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Quad {
    pub(crate) at: [f32; 2],
    pub(crate) size: [f32; 2],
    /// Width and height in cells.
    grid: [u32; 2],
    /// The first cell, or the color of a solid quad.
    first: u32,
    flags: u32,
}
impl Quad {
    pub fn faded(&self) -> bool {
        self.flags & FADED != 0
    }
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
    /// A zoomed picture needs more pixels than the console had.
    pub zoomed: bool,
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
                detail: [1.; 4],
            },
            tiles: vec![BLANK; COLUMNS * ROWS],
            quads: Vec::new(),
            cells: Vec::new(),
            zoomed: false,
        }
    }
    /// The window can overlay the extra title choices and run standalone rooms.
    pub fn display(hw: &Hardware, width: u32) -> Self {
        if let Some(s) = hw.extra_scene(width) {
            return s;
        }
        let mut scene = Self::game(hw, width);
        if hw.mirrored() {
            scene.reflect(hw);
        }
        let original = scene.quads.len();
        hw.title_options(&mut scene, width);
        scene.quads.rotate_left(original);
        scene
    }

    /// Reflect tile columns, including the partly visible outer ones. HUD
    /// digits are separate trailing quads and stay in their normal positions.
    fn reflect(&mut self, hw: &Hardware) {
        let width = self.view.size[0];
        let span = width + self.view.fine[0];
        let columns = span.div_ceil(8) as usize;
        self.view.fine[0] = (8 - span % 8) % 8;
        for row in self.tiles.chunks_mut(COLUMNS) {
            row[..columns].reverse();
            for tile in &mut row[..columns] {
                *tile ^= FLIP_X;
            }
        }
        let flip = |[a, b]: [i32; 2]| [width as i32 - b, width as i32 - a];
        self.view.background = flip(self.view.background);
        self.view.sprites = flip(self.view.sprites);
        let video = &hw.video;
        let hud = if video.sprites.list == video.oam && video.ctrl & 32 != 0 {
            video.sprites.hud.len()
        } else {
            0
        };
        let count = self.quads.len().saturating_sub(hud);
        for q in &mut self.quads[..count] {
            q.at[0] = width as f32 - q.at[0] - q.size[0];
            let first = q.first as usize;
            let cells = &mut self.cells[first..first + (q.grid[0] * q.grid[1]) as usize];
            for row in cells.chunks_mut(q.grid[0] as usize) {
                row.reverse();
                for cell in row {
                    cell.tile ^= FLIP_X;
                }
            }
        }
    }

    /// Draw a full pose in a single quad so camera zoom never separates its cells.
    pub(crate) fn explosion(&mut self, hw: &Hardware, at: [i32; 2], mut picture: u8) {
        use crate::tables::{EXPLOSION_PARTS, EXPLOSION_TILES, PLAYER_COLORS};
        let sprite = &hw.data.explosion;
        for part in 0..5 {
            let count = hw.table(EXPLOSION_PARTS, part);
            if picture >= count {
                picture -= count;
                continue;
            }
            let pose = &sprite.poses[part as usize];
            let Some(grid) = pose
                .frames
                .get(picture as usize)
                .and_then(|f| f.grid)
                .and_then(|i| sprite.grids.get(i))
            else {
                return;
            };
            let banks = [
                0,
                0xa3,
                hw.table(EXPLOSION_PARTS, part + 5),
                hw.table(EXPLOSION_TILES, part),
            ];
            let colors = [10, 9, 8].map(|i| RGB[usize::from(hw.table(PLAYER_COLORS, i) & 63)]);
            let [w, h] = pose.size.map(usize::from);
            if w == 0 || h == 0 {
                return;
            }
            for y in 0..2 * h {
                for x in 0..w {
                    let id = grid.get(y / 2 * w + x).copied().unwrap_or(0);
                    let bank = banks[usize::from(id >> 6)];
                    let tile = u32::from(bank) * 64 + u32::from(id & 62) + (y % 2) as u32;
                    self.cells.push(if id == 0 {
                        Cell::EMPTY
                    } else {
                        Cell::new(tile, 0, colors)
                    });
                }
            }
            self.quad(
                [at[0] - 4 * w as i32, at[1] - 8 * h as i32],
                [w, h * 2],
                1,
                0,
            );
            return;
        }
    }

    fn player_colors(hw: &Hardware, player: usize, palette: u8) -> [u32; 3] {
        let start = if palette == 1 { 0 } else { 4 };
        [2, 1, 0].map(|i| {
            let color = hw.table(crate::tables::PLAYER_COLORS, start + i) & 63;
            let color = match (player, palette, color) {
                (1, 0, 0x26) => 0x21,
                (1, 0, 0x15) => 0x11,
                _ => color,
            };
            RGB[usize::from(color)]
        })
    }

    pub(crate) fn pickup(&mut self, hw: &Hardware, at: [i32; 2], item: u8) {
        let sprite = &hw.data.pickup;
        let pose = sprite.poses[usize::from(item >> 3)];
        let frame = pose.frames[usize::from(item & 7)];
        let Some(grid) = frame.grid.and_then(|id| sprite.grids.get(id)) else {
            return;
        };
        let [w, h] = pose.size.map(usize::from);
        if w == 0 || h == 0 {
            return;
        }
        for y in 0..2 * h {
            for x in 0..w {
                let id = grid.get(y / 2 * w + x).copied().unwrap_or(0);
                let palette = if id & 1 == 0 {
                    sprite.attributes & 3
                } else {
                    sprite.palette & 3
                };
                let colors = hw.data.own_colors(0x24, palette).map_or_else(
                    || Self::player_colors(hw, 0, palette),
                    |colors| colors.map(|c| RGB[usize::from(c & 63)]),
                );
                let tile = u32::from(frame.bank) * 64 + u32::from(id & 62) + (y % 2) as u32;
                self.cells.push(if id == 0 {
                    Cell::EMPTY
                } else {
                    Cell::new(tile, 0, colors)
                });
            }
        }
        self.quad(
            [at[0] - 4 * w as i32, at[1] - 8 * h as i32],
            [w, h * 2],
            1,
            0,
        );
    }

    pub(crate) fn gunner(
        &mut self,
        hw: &Hardware,
        at: [i32; 2],
        r: &[u8; RAM_SIZE],
        player: usize,
        lit: bool,
    ) {
        let flags = r[OBJ_RENDER_FLAGS];
        let left = flags & 64 != 0;
        let inverted = flags & 128 != 0;
        let sprite = &hw.data.gunner;
        let pose = sprite.poses[usize::from(r[OBJ_POSE])];
        let frame = pose.frames[usize::from(r[OBJ_FRAME])];
        let Some(grid) = frame.grid.and_then(|id| sprite.grids.get(id)) else {
            return;
        };
        let [w, h] = pose.size.map(usize::from);
        if w == 0 || h == 0 {
            return;
        }
        for row in 0..h * 2 {
            let y = if inverted { 2 * h - 1 - row } else { row };
            for col in 0..w {
                let x = if left { w - 1 - col } else { col };
                let id = grid.get(y / 2 * w + x).copied().unwrap_or(0);
                let tile = u32::from(frame.bank) * 64 + u32::from(id & 62) + (y % 2) as u32;
                let palette = if lit {
                    1
                } else if id & 1 == 0 {
                    sprite.attributes & 3
                } else {
                    sprite.palette & 3
                };
                self.cells.push(if id == 0 {
                    Cell::EMPTY
                } else {
                    Cell::new(tile, flags, Self::player_colors(hw, player, palette))
                });
            }
        }
        self.quad(
            [
                at[0] - 16 + i32::from(pose.offset[0]),
                at[1] - 16
                    + if inverted {
                        0
                    } else {
                        i32::from(pose.offset[1])
                    },
            ],
            [w, h * 2],
            1,
            0,
        );
        if r[SHIELD] != 0 && r[OBJ_ACTIVE + 1] != 0 {
            let x = at[0] - 16 + i32::from(r[OBJ_XLO + 1]) - i32::from(r[OBJ_XLO]);
            let y = at[1] - 16 + i32::from(r[OBJ_YLO + 1]) - i32::from(r[OBJ_YLO]);
            let flags = r[OBJ_RENDER_FLAGS + 1];
            if r[OBJ_POSE + 1] != 0 {
                self.weapon(hw, [x, y], 0x1d, flags & 128);
                self.weapon(hw, [x + 8, y], 0x1f, flags & 128);
                self.weapon(hw, [x + 16, y], 0x1d, flags | 64);
            } else {
                self.weapon(hw, [x, y], 0x1b, flags & 64);
                self.weapon(hw, [x, y + 16], 0x1b, flags | 128);
            }
        }
    }

    pub(crate) fn weapon(&mut self, hw: &Hardware, at: [i32; 2], id: u8, flags: u8) {
        let colors = Self::player_colors(hw, 0, 1);
        let bank = if id < 64 {
            0x81
        } else {
            hw.data.gunner.poses[7].frames[2].bank
        };
        for half in 0..2 {
            let tile = u32::from(bank) * 64 + u32::from(id & 62) + (half ^ u32::from(flags >> 7));
            self.cells.push(Cell::new(tile, flags, colors));
        }
        self.quad(at, [1, 2], 1, 0);
    }

    /// Reassemble Stage 1-1 blocks in 16-pixel quarters. Like the stage
    /// loader, use the stationary bank for structures and scroll the other one.
    pub(crate) fn stage_one(
        &mut self,
        hw: &Hardware,
        size: [usize; 2],
        top: i32,
        scroll: u8,
        block: impl Fn(i32, i32) -> usize,
    ) {
        let stage = hw.data.stage(0);
        let blocks = &hw.data.block_sets[stage.block_set];
        let banks = [
            hw.table(crate::tables::STAGE_TILES, 0) & !1,
            0x80 | (scroll & 0x3e),
        ];
        // The game uploads its palette buffer in reverse order.
        let colors: [[_; 3]; 4] = std::array::from_fn(|i| {
            [2, 1, 0].map(|j| RGB[usize::from(stage.palettes[3 - i][j] & 63)])
        });
        self.view.palette[0] = RGB[usize::from(stage.palettes[0][3] & 63)];
        let grid = size.map(|n| n.div_ceil(8));
        for y in 0..grid[1] {
            for x in 0..grid[0] {
                let id = block((x / 2 * 16) as i32, (y / 2 * 16) as i32);
                // Open spans alternate with the striped support columns.
                let id = if id == 9 && x / 4 % 3 == 2 { 10 } else { id };
                let Some(b) = blocks.get(id) else {
                    self.cells.push(Cell::EMPTY);
                    continue;
                };
                // The spine is centered halfway between two block boundaries.
                let col = if id == 15 { (x + 2) % 4 } else { x % 4 };
                let tile = b.tiles[(y % 4) * 4 + col];
                let bank = banks[usize::from(tile / 128)];
                let tile = u32::from(bank) * 64 + u32::from(tile % 128);
                let palette = (b.palettes >> ((y & 2) * 2 + (col & 2))) & 3;
                self.cells
                    .push(Cell::new(tile, 0, colors[usize::from(palette)]));
            }
        }
        self.quad([0, top], grid, 1, 0);
    }

    /// Let what is behind the quads from this one on show through.
    pub(crate) fn fade(&mut self, first: usize, opacity: f32) {
        for q in &mut self.quads[first..] {
            q.flags |= FADED | ((opacity.clamp(0., 1.) * 255.) as u32) << 8;
        }
    }

    /// Draw the quads from this one on larger, around a new place for the origin.
    pub(crate) fn enlarge(&mut self, first: usize, origin: [i32; 2], scale: i32) {
        for q in &mut self.quads[first..] {
            for (axis, origin) in origin.into_iter().enumerate() {
                q.at[axis] = q.at[axis] * scale as f32 + origin as f32;
                q.size[axis] *= scale as f32;
            }
        }
    }
    /// Take the colors out of the quads from this one on. They show cells.
    pub(crate) fn gray(&mut self, first: usize) {
        for q in &self.quads[first..] {
            let cells = q.first as usize..(q.first + q.grid[0] * q.grid[1]) as usize;
            for color in self.cells[cells].iter_mut().flat_map(|c| &mut c.colors) {
                let [_, r, g, b] = color.to_be_bytes().map(u32::from);
                *color = (r * 77 + g * 150 + b * 29) / 256 * 0x010101;
            }
        }
    }

    /// Look at world quads through a camera. The positions keep their fractions,
    /// so slow movement and zoom stay smooth in the more detailed picture.
    pub(crate) fn camera(&mut self, hud: usize, top: f32, center: [f32; 2], zoom: f32) {
        self.zoomed = true;
        for q in &mut self.quads[hud..] {
            for (axis, focus) in center.iter().enumerate() {
                let top = if axis == 1 { top } else { 0. };
                let middle = (self.view.size[axis] as f32 + top) * 0.5;
                q.at[axis] = (q.at[axis] - focus) * zoom + middle;
                q.size[axis] *= zoom;
            }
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
        let passage = hw.passage(width).filter(|_| stage.is_none());
        if let Some((level, at)) = stage {
            left = view_left(at, hw.data.stage(level).width, width);
            origin = at - left;
            scene.view.background = [0, width as i32];
        } else {
            origin = passage.unwrap_or(spare / 2);
            left = i32::from(video.scroll[0]) + 256 * i32::from(video.ctrl & 1) - origin;
            let clip = |shown: u8| [origin + if shown != 0 { 0 } else { 8 }, origin + W as i32];
            scene.view.background = clip(video.mask & 2);
            if passage.is_none() {
                scene.view.sprites = clip(video.mask & 4);
            }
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
                    at: [quad.at[0] + 8. * x as f32, quad.at[1] + 8. * y as f32],
                    size: [8.; 2],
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
            zoomed: self.zoomed,
        }
    }
    /// Show the cells that were added last.
    fn quad(&mut self, at: [i32; 2], grid: [usize; 2], scale: u32, flags: u32) {
        let size = grid.map(|n| (n as u32 * 8 * scale) as f32);
        self.quads.push(Quad {
            at: at.map(|n| n as f32),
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
            at: at.map(|n| n as f32),
            size: size.map(|n| n as f32),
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
