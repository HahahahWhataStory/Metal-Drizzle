//! The game's drawing commands, and the tiles, colors and sprites they leave.
//! `scene` turns this state into what the GPU draws. The software renderer here
//! serves the tests and the command line, as the reference for the GPU.
//! No scanline engine or eight-sprites-per-line evaluation.
pub const W: usize = 256;
pub const H: usize = 240;
pub const RGB: [u32; 64] = [
    0x666666, 0x002a88, 0x1412a7, 0x3b00a4, 0x5c007e, 0x6e0040, 0x6c0600, 0x561d00, 0x333500,
    0x0b4800, 0x005200, 0x004f08, 0x00404d, 0, 0, 0, 0xadadad, 0x155fd9, 0x4240ff, 0x7527fe,
    0xa01acc, 0xb71e7b, 0xb53120, 0x994e00, 0x6b6d00, 0x388700, 0x0c9300, 0x008f32, 0x007c8d, 0, 0,
    0, 0xfffeff, 0x64b0ff, 0x9290ff, 0xc676ff, 0xf36aff, 0xfe6ecc, 0xfe8170, 0xea9e22, 0xbcbe00,
    0x88d800, 0x5ce430, 0x45e082, 0x48cdde, 0x4f4f4f, 0, 0, 0xfffeff, 0xc0dfff, 0xd3d2ff, 0xe8c8ff,
    0xfbc2ff, 0xfec4ea, 0xfeccc5, 0xf7d8a5, 0xe4e594, 0xcfef96, 0xbdf4ab, 0xb3f3cc, 0xb5ebf2,
    0xb8b8b8, 0, 0,
];

/// Bank holding a full alphabet, as used by the staff credits.
pub const LETTERS: usize = 11;

/// The characters of the game's alphabet, in the order of its tiles.
pub const GLYPHS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-!.,?;:";
pub fn glyph(c: u8) -> Option<usize> {
    GLYPHS.iter().position(|&g| g == c)
}

/// An 8 by 16 pixel part of a metasprite.
#[derive(Clone, Copy)]
pub struct Cell {
    /// Upper and lower tile, counted through all banks.
    pub tiles: [u32; 2],
    pub attr: u8,
    /// The object's own colors, if the loaded palettes might belong to others.
    pub colors: Option<[u8; 3]>,
}
/// The complete picture of one object. It may reach over any edge of the screen.
#[derive(Clone)]
pub struct Metasprite {
    /// Distance from the upper left corner of the original picture.
    pub x: i32,
    pub y: i32,
    /// Width in cells.
    pub columns: usize,
    /// Row by row. Some places are empty.
    pub cells: Vec<Option<Cell>>,
}
impl Metasprite {
    pub fn rows(&self) -> usize {
        self.cells.len() / self.columns
    }
    /// The cells that are not empty, with their places.
    pub fn parts(&self) -> impl Iterator<Item = (i32, i32, &Cell)> {
        self.cells.iter().enumerate().filter_map(|(i, cell)| {
            let (column, row) = (i % self.columns, i / self.columns);
            let cell = cell.as_ref()?;
            Some((self.x + 8 * column as i32, self.y + 16 * row as i32, cell))
        })
    }
}
/// Everything that the original wanted to draw. Its own list has room for 64
/// sprites and changes their order in every frame, which made them flicker.
#[derive(Clone)]
pub struct SpriteList {
    pub sprites: Vec<Metasprite>,
    /// The score and the timer, behind the others.
    pub hud: Vec<Metasprite>,
    /// The original list that this one replaces.
    pub list: [u8; 256],
    /// Where the player is, from the left edge of the original picture.
    pub player: i32,
}
impl Default for SpriteList {
    fn default() -> Self {
        Self {
            sprites: Vec::new(),
            hud: Vec::new(),
            list: [0; 256],
            player: 0,
        }
    }
}
/// A 16-pixel column of a stage.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Column {
    pub level: u8,
    pub number: u8,
}

#[derive(Clone)]
pub struct Video {
    pub(crate) chr: Box<[u8]>,
    pub banks: [u8; 6],
    pub invert: bool,
    pub horizontal: bool,
    pub(crate) tiles: [u8; 2048],
    pub(crate) palette: [u8; 32],
    pub(crate) oam: [u8; 256],
    oam_addr: u8,
    pub ctrl: u8,
    pub(crate) mask: u8,
    pub(crate) scroll: [u8; 2],
    addr: usize,
    second: bool,
    buffer: u8,
    /// Width of the view. This affects only the picture.
    pub width: u32,
    /// The bank of the moving background, and its replacement in a wide view.
    pub next_backdrop: [u8; 2],
    pub backdrop: [u8; 2],
    /// The full camera position behind the current scroll registers.
    pub camera: u16,
    /// The stage column that each part of the tile map holds.
    pub columns: [Option<Column>; 32],
    /// The stage column in the upload queue.
    pub queued: Option<Column>,
    /// Built with the next sprite list, and shown together with it.
    pub next_sprites: SpriteList,
    pub sprites: SpriteList,
}
impl Video {
    pub fn new(chr: &[u8]) -> Self {
        Self {
            chr: chr.into(),
            banks: [0; 6],
            invert: false,
            horizontal: true,
            tiles: [0; 2048],
            palette: [0; 32],
            oam: [255; 256],
            oam_addr: 0,
            ctrl: 0,
            mask: 0,
            scroll: [0; 2],
            addr: 0,
            second: false,
            buffer: 0,
            width: W as u32,
            next_backdrop: [0; 2],
            backdrop: [0; 2],
            camera: 0,
            columns: [None; 32],
            queued: None,
            next_sprites: SpriteList::default(),
            sprites: SpriteList::default(),
        }
    }
    /// The place of a pattern byte once a set of banks is in use.
    fn banked(banks: &[u8; 6], invert: bool, a: usize) -> usize {
        let slot = (a >> 10) ^ if invert { 4 } else { 0 };
        let bank = if slot < 4 {
            (banks[slot / 2] as usize & !1) | (slot & 1)
        } else {
            banks[slot - 2] as usize
        };
        bank * 1024 + (a & 1023)
    }
    fn pattern(&self, a: usize) -> u8 {
        self.chr[Self::banked(&self.banks, self.invert, a)]
    }
    /// A background tile of the widescreen view.
    pub fn wide_tile(&self, a: usize) -> u32 {
        let mut banks = self.banks;
        // Other routines can use the same place for pictures of their own.
        if banks[1] == self.backdrop[0] {
            banks[1] = self.backdrop[1];
        }
        (Self::banked(&banks, self.invert, a) / 16) as u32
    }
    /// The number of the tile at a pattern address, counted through all banks.
    pub fn tile(&self, a: usize) -> u32 {
        (Self::banked(&self.banks, self.invert, a) / 16) as u32
    }
    /// Both tiles of an 8 by 16 sprite, with the given banks.
    pub fn tall_sprite(banks: &[u8; 6], invert: bool, tile: u8) -> [u32; 2] {
        let a = usize::from(tile & 1) * 4096 + usize::from(tile & 254) * 16;
        [a, a + 16].map(|a| (Self::banked(banks, invert, a) / 16) as u32)
    }
    pub fn color(&self, value: u8) -> u32 {
        RGB[usize::from(value & if self.mask & 1 != 0 { 0x30 } else { 63 })]
    }
    pub(crate) fn nt(&self, a: usize) -> usize {
        let page = if self.horizontal {
            (a >> 11) & 1
        } else {
            (a >> 10) & 1
        };
        page * 1024 + (a & 1023)
    }
    fn pal(a: usize) -> usize {
        if a & 3 == 0 { a & 15 } else { a & 31 }
    }
    fn advance(&mut self) {
        self.addr = (self.addr + if self.ctrl & 4 != 0 { 32 } else { 1 }) & 0x3fff
    }
    pub fn read(&mut self, r: u16) -> u8 {
        match r {
            2 => {
                self.second = false;
                0x80
            }
            4 => self.oam[self.oam_addr as usize],
            7 => {
                let a = self.addr;
                self.advance();
                let old = self.buffer;
                self.buffer = if a < 0x2000 {
                    self.pattern(a)
                } else {
                    self.tiles[self.nt(a)]
                };
                if a >= 0x3f00 {
                    self.palette[Self::pal(a)]
                } else {
                    old
                }
            }
            _ => 0,
        }
    }
    pub fn write(&mut self, r: u16, v: u8) {
        match r {
            0 => self.ctrl = v,
            1 => self.mask = v,
            3 => self.oam_addr = v,
            4 => {
                self.oam[self.oam_addr as usize] = v;
                self.oam_addr = self.oam_addr.wrapping_add(1)
            }
            5 => {
                self.scroll[self.second as usize] = v;
                self.second = !self.second
            }
            6 => {
                if self.second {
                    self.addr = (self.addr & 0x3f00) | v as usize
                } else {
                    self.addr = (v as usize & 63) << 8
                }
                self.second = !self.second;
            }
            7 => {
                let a = self.addr;
                if a >= 0x3f00 {
                    self.palette[Self::pal(a)] = v & 63
                } else if a >= 0x2000 {
                    let i = self.nt(a);
                    self.tiles[i] = v
                }
                self.advance()
            }
            _ => {}
        }
    }
    fn pixel(&self, base: usize, x: usize, y: usize) -> usize {
        let a = base + (y & 7);
        let shift = 7 - (x & 7);
        (((self.pattern(a) >> shift) & 1) | (((self.pattern(a + 8) >> shift) & 1) << 1)) as usize
    }
    fn background(&self, x: usize, y: usize) -> usize {
        let x = x + self.scroll[0] as usize + 256 * (self.ctrl as usize & 1);
        let y = y + self.scroll[1] as usize + 240 * ((self.ctrl as usize >> 1) & 1);
        let page = self.nt((x / 256 % 2) * 1024 + (y / 240 % 2) * 2048);
        let (tx, ty) = (x % 256 / 8, y % 240 / 8);
        let tile = self.tiles[page + ty * 32 + tx] as usize;
        let base = if self.ctrl & 16 != 0 { 4096 } else { 0 };
        let p = self.pixel(base + tile * 16, x, y);
        if p == 0 {
            return 0;
        }
        let attr = self.tiles[page + 960 + (ty / 4) * 8 + tx / 4];
        let shift = (ty & 2) * 2 + (tx & 2);
        ((attr as usize >> shift) & 3) * 4 + p
    }
    /// The level and the exact position in it, while the picture shows a stage.
    pub fn stage_view(&self) -> Option<(u8, i32)> {
        let scroll = i32::from(self.scroll[0]) + 256 * i32::from(self.ctrl & 1);
        let camera = i32::from(self.camera);
        // The scroll can differ from the camera by a few pixels.
        let shift = (scroll - camera + 256).rem_euclid(512) - 256;
        let left = camera + shift;
        if self.horizontal || shift.abs() > 16 || left < 0 {
            return None;
        }
        let level = self.columns[(left / 16 % 32) as usize]?.level;
        let shown = (left / 16..=(left + 255) / 16).all(|number| {
            self.columns[(number % 32) as usize]
                .is_some_and(|c| c.level == level && i32::from(c.number) == number)
        });
        shown.then_some((level, left))
    }
    pub fn render(&self, out: &mut [u32]) {
        let mut opaque = [false; W * H];
        let mut claimed = [false; W * H];
        let color = |index: usize| self.color(self.palette[index]);
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                let p = if self.mask & 8 != 0 && (x >= 8 || self.mask & 2 != 0) {
                    self.background(x, y)
                } else {
                    0
                };
                opaque[i] = p != 0;
                out[i] = color(p);
            }
        }
        if self.mask & 16 == 0 {
            return;
        }
        let height = if self.ctrl & 32 != 0 { 16 } else { 8 };
        for s in self.oam.as_chunks::<4>().0 {
            let top = s[0] as usize + 1;
            if top >= H {
                continue;
            }
            let tile = s[1] as usize;
            let base = if height == 16 {
                (tile & 1) * 4096 + (tile & 254) * 16
            } else {
                ((self.ctrl as usize >> 3) & 1) * 4096 + tile * 16
            };
            let attr = s[2];
            for dy in 0..height.min(H - top) {
                let row = if attr & 128 != 0 { height - 1 - dy } else { dy };
                for dx in 0..8 {
                    let x = s[3] as usize + dx;
                    if x >= W || (x < 8 && self.mask & 4 == 0) {
                        continue;
                    }
                    let i = (top + dy) * W + x;
                    if claimed[i] {
                        continue;
                    }
                    let col = if attr & 64 != 0 { 7 - dx } else { dx };
                    let p = self.pixel(base + 16 * (row / 8), col, row);
                    if p != 0 {
                        claimed[i] = true;
                        if attr & 32 == 0 || !opaque[i] {
                            out[i] = color(16 + 4 * (attr as usize & 3) + p)
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draws_sixteen_sprites_across_one_row() {
        let mut v = Video::new(&vec![0; 262144]);
        v.mask = 0x14;
        v.chr[0] = 255;
        v.palette[17] = 32;
        for i in 0..16 {
            v.oam[i * 4..i * 4 + 4].copy_from_slice(&[19, 0, 0, (i * 8) as u8])
        }
        let mut pixels = vec![0; W * H];
        v.render(&mut pixels);
        assert!(pixels[20 * W..20 * W + 128].iter().all(|&p| p == RGB[32]));
    }
    #[test]
    fn buffered_reads_and_mirroring() {
        let mut v = Video::new(&vec![0; 262144]);
        v.write(6, 0x20);
        v.write(6, 0);
        v.write(7, 42);
        v.write(6, 0x24);
        v.write(6, 0);
        assert_eq!(v.read(7), 0);
        assert_eq!(v.read(7), 42);
        v.horizontal = false;
        assert_eq!(v.nt(0x2000), v.nt(0x2800));
        assert_ne!(v.nt(0x2000), v.nt(0x2400));
        v.write(6, 0x3f);
        v.write(6, 0x10);
        v.write(7, 31);
        assert_eq!(v.palette[0], 31);
    }
}
