//! Tiles as pictures, and the screen layouts built from them.
use super::{
    Files,
    json::{Node, hex},
};
use crate::{
    data::{Block, Content},
    video::RGB,
};
use serde_json::{Value, json};

pub const CHR: usize = 0x40000;
const BANK: usize = 1024;
/// Each sheet shows 16 by 16 tiles, which are four 1 KB tile banks.
const SHEET: usize = 4 * BANK;
const SIDE: usize = 128;

/// The cartridge keeps these among its tiles, and the game reads them from
/// there: name, tile bank and first byte. They are left blank in the pictures.
const LAYOUTS: [(&str, usize); 3] = [
    ("screens/title-layout.json", 127),
    ("screens/layout-71.json", 71),
    ("screens/layout-118.json", 118),
];
const SPRITES: [(&str, usize, usize, usize); 3] = [
    ("screens/sprites-57.json", 57, 512, 512),
    ("screens/sprites-70.json", 70, 512, 512),
    ("screens/sprites-119.json", 119, 0, 1024),
];
const PAGE: usize = 256;
/// Places a sprite below the screen.
const UNUSED: [u8; 4] = [0xf0; 4];
/// Tiles on a screen, in front of its palette numbers.
const CELLS: usize = 960;

fn sheet_path(sheet: usize) -> String {
    format!("tiles/{sheet:02}.png")
}
fn shade(tile: &[u8], x: usize, y: usize) -> u8 {
    let bit = 7 - x % 8;
    (tile[y % 8] >> bit & 1) | (tile[y % 8 + 8] >> bit & 1) << 1
}
/// Unpack two-bit planar tiles into one shade per pixel, 0 to 3.
fn unpack(tiles: &[u8]) -> Vec<u8> {
    let pixel = |i| {
        let (x, y) = (i % SIDE, i / SIDE);
        shade(&tiles[(y / 8 * 16 + x / 8) * 16..], x, y)
    };
    (0..SIDE * SIDE).map(pixel).collect()
}
fn pack(shades: &[u8]) -> Vec<u8> {
    let mut tiles = vec![0; SHEET];
    for (i, shade) in shades.iter().enumerate() {
        let (x, y) = (i % SIDE, i / SIDE);
        let row = (y / 8 * 16 + x / 8) * 16 + y % 8;
        let bit = 7 - x % 8;
        tiles[row] |= (shade & 1) << bit;
        tiles[row + 8] |= (shade >> 1) << bit;
    }
    tiles
}

fn encode(
    size: [usize; 2],
    color: png::ColorType,
    depth: png::BitDepth,
    data: &[u8],
) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, size[0] as u32, size[1] as u32);
    encoder.set_color(color);
    encoder.set_depth(depth);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(data).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}
fn encode_sheet(tiles: &[u8]) -> Result<Vec<u8>, String> {
    let shades = unpack(tiles);
    let pixels = shades.as_chunks::<4>().0.iter();
    let rows: Vec<u8> = pixels
        .map(|p| p.iter().fold(0, |byte, shade| byte << 2 | shade))
        .collect();
    encode(
        [SIDE; 2],
        png::ColorType::Grayscale,
        png::BitDepth::Two,
        &rows,
    )
}
/// Accepts any PNG of the right size, since editors often save as full color.
fn decode_sheet(file: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (width, height) = reader.info().size();
    if (width, height) != (SIDE as u32, SIDE as u32) {
        return Err(format!(
            "expected {SIDE}x{SIDE} pixels, got {width}x{height}"
        ));
    }
    let size = reader.output_buffer_size().ok_or("picture is too large")?;
    let mut data = vec![0; size];
    let info = reader.next_frame(&mut data).map_err(|e| e.to_string())?;
    let channels = info.color_type.samples();
    let shades = data[..info.buffer_size()].chunks(channels).map(|p| {
        let (color, alpha) = match channels {
            2 | 4 => (&p[..channels - 1], u32::from(p[channels - 1])),
            _ => (p, 255),
        };
        let sum: u32 = color.iter().map(|&c| u32::from(c)).sum();
        let gray = sum * alpha / (255 * color.len() as u32);
        ((gray * 3 + 127) / 255) as u8
    });
    Ok(pack(&shades.collect::<Vec<_>>()))
}

/// Where a stage's blocks get their looks from.
pub struct Look {
    /// Tile banks for the first and the second half of the background tiles.
    pub banks: [u8; 2],
    pub palettes: [[u8; 4]; 4],
}
/// A picture of every block, for the map editor.
pub fn blocks(
    blocks: &[Block],
    chr: &[u8],
    look: &Look,
    columns: usize,
) -> Result<Vec<u8>, String> {
    const BLOCK: usize = 32;
    let size = [columns * BLOCK, blocks.len().div_ceil(columns) * BLOCK];
    let mut data = vec![0; size[0] * size[1] * 3];
    for (i, pixel) in data.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let (x, y) = (i % size[0], i / size[0]);
        let Some(block) = blocks.get(y / BLOCK * columns + x / BLOCK) else {
            continue;
        };
        let (x, y) = (x % BLOCK, y % BLOCK);
        let tile = usize::from(block.tiles[y / 8 * 4 + x / 8]);
        let bank = usize::from(look.banks[tile / 128] & !1);
        let shade = shade(&chr[bank * BANK + tile % 128 * 16..], x, y);
        let palette = block.palettes >> (2 * (y / 16 * 2 + x / 16)) & 3;
        // The background color comes last, and is the same in all palettes.
        let palette = look.palettes[if shade == 0 { 0 } else { usize::from(palette) }];
        let color = RGB[usize::from(palette[3 - usize::from(shade)] & 63)];
        pixel.copy_from_slice(&color.to_be_bytes()[1..]);
    }
    encode(size, png::ColorType::Rgb, png::BitDepth::Eight, &data)
}

fn layout(data: &[u8]) -> Value {
    let (tiles, palettes) = data.split_at(CELLS);
    let rows = |bytes: &[u8], width| -> Vec<String> { bytes.chunks(width).map(hex).collect() };
    json!({"tiles": rows(tiles, 32), "palettes": rows(palettes, 8)})
}
fn read_layout(file: &Node) -> Result<Vec<u8>, String> {
    let (tiles, palettes) = (file.get("tiles")?, file.get("palettes")?);
    let tiles: [u8; CELLS] = tiles.fixed(tiles.rows()?)?;
    let palettes: [u8; BANK - CELLS] = palettes.fixed(palettes.rows()?)?;
    Ok([&tiles[..], &palettes].concat())
}
fn sprites(data: &[u8]) -> Value {
    let pages = data.chunks(PAGE).map(|page| {
        let all = page.as_chunks::<4>().0;
        let used = all
            .iter()
            .rposition(|s| *s != UNUSED)
            .map_or(0, |last| last + 1);
        let sprites = all[..used].iter();
        let sprites = sprites.map(|[y, tile, attributes, x]| {
            json!({"x": x, "y": y, "tile": tile, "attributes": attributes})
        });
        sprites.collect::<Vec<_>>()
    });
    json!({ "pages": pages.collect::<Vec<_>>() })
}
fn read_sprites(file: &Node, size: usize) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    for page in file.get("pages")?.list()? {
        let start = data.len();
        for sprite in page.list()? {
            for key in ["y", "tile", "attributes", "x"] {
                data.push(sprite.get(key)?.number()?);
            }
        }
        if data.len() - start > PAGE {
            return Err(page.error("a page has at most 64 sprites"));
        }
        data.resize(start + PAGE, UNUSED[0]);
    }
    match data.len() == size {
        true => Ok(data),
        false => Err(file.error(format!("expected {} pages", size / PAGE))),
    }
}

pub fn save(content: &Content, files: &mut Files) -> Result<(), String> {
    let mut pictures = content.chr.clone();
    for (path, bank) in LAYOUTS {
        let data = &mut pictures[bank * BANK..][..BANK];
        files.json(path, &layout(data))?;
        data.fill(0);
    }
    for (path, bank, first, size) in SPRITES {
        let data = &mut pictures[bank * BANK + first..][..size];
        files.json(path, &sprites(data))?;
        data.fill(0);
    }
    for (i, tiles) in pictures.chunks(SHEET).enumerate() {
        files.write(&sheet_path(i), &encode_sheet(tiles)?)?;
    }
    Ok(())
}
pub fn load(content: &mut Content, files: &Files) -> Result<(), String> {
    for i in 0..CHR / SHEET {
        content
            .chr
            .extend(files.read(&sheet_path(i), decode_sheet)?);
    }
    for (path, bank) in LAYOUTS {
        let data = files.read_json(path, read_layout)?;
        content.chr[bank * BANK..][..BANK].copy_from_slice(&data);
    }
    for (path, bank, first, size) in SPRITES {
        let data = files.read_json(path, |file| read_sprites(file, size))?;
        content.chr[bank * BANK + first..][..size].copy_from_slice(&data);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_full_color_pictures() {
        let tiles: Vec<u8> = (0..SHEET).map(|i| (i * 31 + i / 17) as u8).collect();
        let pixels = unpack(&tiles)
            .into_iter()
            .flat_map(|s| [s * 85, s * 85, s * 85, 255]);
        let pixels: Vec<u8> = pixels.collect();
        let file = encode(
            [SIDE; 2],
            png::ColorType::Rgba,
            png::BitDepth::Eight,
            &pixels,
        );
        assert!(decode_sheet(&file.unwrap()).unwrap() == tiles);
        assert!(decode_sheet(&encode_sheet(&tiles).unwrap()).unwrap() == tiles);
    }
}
