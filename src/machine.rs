use crate::{
    data::{ARENA, Content, Data},
    play::{Locals, cheats::Cheats},
    ram::RAM_SIZE,
    routines::tables::Table,
    video::{Column, Video},
};
use rp2a03::{OutputFilter, Region, Rp2a03};
pub struct Hardware {
    /// Work memory. [`crate::ram`] names its parts.
    pub ram: [u8; RAM_SIZE],
    apu: Rp2a03,
    pub data: Data,
    pub video: Video,
    pub cheats: Cheats,
    select: u8,
    pub(crate) pad: u8,
    /// Whether enemies act on the edges of the widescreen view.
    pub wide: bool,
    /// The last stage column whose enemies were loaded.
    pub(crate) enemies_to: u8,
    /// The stage column that each part of the collision map holds.
    pub(crate) terrain: [Option<Column>; 20],
}
impl Hardware {
    pub fn mix(&mut self, rate: u32, out: &mut [f32]) {
        // The game plays no recorded samples.
        self.apu.render_mono_f32_with_dma(rate, out, &mut |_| 0);
    }
}
impl Hardware {
    pub fn ptr(&self, index: usize) -> u16 {
        u16::from_le_bytes([self.ram[index], self.ram[index + 1]])
    }
    pub fn word(&mut self, a: u16) -> u16 {
        u16::from_le_bytes([self.read(a), self.read(a.wrapping_add(1))])
    }
    pub fn put_ptr(&mut self, index: usize, value: u16) {
        self.ram[index..index + 2].copy_from_slice(&value.to_le_bytes());
    }
    pub fn table(&self, table: Table, index: u16) -> u8 {
        self.data.table(table, index)
    }
    pub fn read(&mut self, a: u16) -> u8 {
        match a {
            0..=0x1fff => self.ram[a as usize % RAM_SIZE],
            0x2000..=0x3fff => self.video.read(a & 7),
            0x4015 => self.apu.read_status(0),
            ARENA.. => self.data.byte(a),
            _ => 0,
        }
    }
    pub fn write(&mut self, a: u16, v: u8) {
        match a {
            0..=0x1fff => self.ram[a as usize % RAM_SIZE] = v,
            0x2000..=0x3fff => self.video.write(a & 7, v),
            0x4000..=0x4013 | 0x4015 | 0x4017 => {
                self.apu.write_register_with_dma(a, v, &mut |_| 0);
            }
            0x4014 => {
                for i in 0..256 {
                    let value = self.read((v as u16) << 8 | i);
                    self.video.write(4, value)
                }
                self.video.sprites.clone_from(&self.video.next_sprites);
            }
            _ => {}
        }
    }
    /// Choose which window of tiles the next `set_bank` changes.
    pub fn select_bank(&mut self, v: u8) {
        self.select = v;
        self.video.invert = v & 128 != 0;
    }
    pub fn set_bank(&mut self, bank: u8) {
        // Windows 6 and 7 held program banks, which the port does not have.
        if let Some(window) = self.video.banks.get_mut(usize::from(self.select & 7)) {
            *window = bank;
        }
    }
    pub fn set_mirroring(&mut self, v: u8) {
        self.video.horizontal = v & 1 != 0;
    }
}
pub struct Machine {
    pub(crate) reg: Locals,
    pub(crate) outer_call: u16,
    pub(crate) pending: Option<u16>,
    pub(crate) next_stage: Option<u8>,
    pub(crate) restart: bool,
    pub hw: Hardware,
}
impl Machine {
    pub fn new(content: &Content) -> Result<Self, String> {
        let hw = Hardware {
            ram: [0; RAM_SIZE],
            apu: Rp2a03::new(Region::Ntsc).with_output_filter(OutputFilter::NesAnalog),
            data: Data::new(content)?,
            video: Video::new(&content.chr),
            cheats: Cheats::default(),
            select: 0,
            pad: 0,
            wide: false,
            enemies_to: 0,
            terrain: [None; 20],
        };
        let mut game = Self {
            hw,
            reg: Locals::default(),
            pending: None,
            next_stage: None,
            restart: false,
            outer_call: 0,
        };
        game.start()?;
        Ok(game)
    }
    /// Play straight from a cartridge image, through the same extraction.
    #[cfg(test)]
    pub fn load(rom: &[u8]) -> Result<Self, String> {
        Self::new(&crate::assets::from_rom(rom)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ram::*;
    #[test]
    #[ignore = "requires local US cartridge"]
    fn cartridge_smoke() {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        let mut m = Machine::load(&rom).unwrap();
        let mut pixels = vec![0; 256 * 240];
        let mut samples = [0.; 800];
        let mut peak = 0f32;
        let mut x = 0;
        for f in 1..=1400 {
            let pad = match f {
                30 | 250 | 560 | 590 => 8,
                501..=540 => 128,
                620.. => 128 | ((f / 6 % 2) * 2) as u8 | u8::from(f % 80 < 25),
                _ => 0,
            };
            m.frame(pad).unwrap();
            m.hw.mix(48000, &mut samples);
            for s in samples {
                assert!(s.is_finite());
                peak = peak.max(s.abs())
            }
            if [180, 500, 540, 570, 600, 800, 1400].contains(&f) {
                m.hw.video.render(&mut pixels);
                println!(
                    "{f}: mode {:?}, x {} audio peak {peak}",
                    &m.hw.ram[MODE..MODE + 2],
                    m.hw.ram[OBJ_XLO]
                );
                assert!(pixels.iter().any(|&v| v != pixels[0]));
            }
            match f {
                180 => assert_eq!(m.hw.ram[MODE], mode::TITLE, "title"),
                570 => assert_eq!(m.hw.ram[MODE], mode::PAUSE, "paused"),
                600 => assert_eq!(m.hw.ram[MODE], mode::PLAY, "resumed"),
                _ => {}
            }
            if f == 500 {
                x = m.hw.ram[OBJ_XLO];
                assert_eq!(m.hw.ram[MODE], mode::PLAY)
            }
            if f == 540 {
                assert_ne!(m.hw.ram[OBJ_XLO], x)
            }
        }
        assert!(peak > 0.01);
    }
}
