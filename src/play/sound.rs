//! Decode effects and music once per frame. The original chip still receives
//! the game's channel priorities. In Full Music mode only its effects are
//! audible, and a second chip plays the uninterrupted music.
use crate::ram::*;
use crate::{data::Data, machine::Hardware, tables};
use rp2a03::Rp2a03;

const SILENCE: u8 = 1;
const MUTE_ALL: u8 = 0x1f;
const DMC: u8 = 0x10;

/// An effect suppresses vibrato and may zero the original pulse volume.
/// Keep just these values independent, sharing the notes and decay clock.
#[derive(Clone, Copy)]
struct Pulse {
    volume: u8,
    vibrato: u8,
    phase: u8,
}
impl Pulse {
    fn read(ram: &[u8], offset: usize) -> Self {
        Self {
            volume: ram[MUSIC_REGISTERS + offset],
            vibrato: ram[VIBRATO_ACTIVE + offset],
            phase: ram[VIBRATO_PHASE + offset],
        }
    }

    fn advance(
        &mut self,
        chip: &mut Rp2a03,
        data: &Data,
        offset: usize,
        period: u8,
        decay: bool,
        interrupted: bool,
    ) {
        let address = 0x4000 + offset as u16;
        if self.vibrato != 0 {
            self.phase = self.phase.wrapping_add(1);
            if self.phase == 20 {
                self.phase = 12;
            }
            let delta = data.table(tables::VIBRATO, self.phase.into());
            chip.write_register(address + 2, period.wrapping_add(delta));
        }
        if decay && self.volume & 15 != 0 {
            if interrupted {
                self.volume &= 0xf0;
            } else {
                self.volume -= 1;
                chip.write_register(address, self.volume);
            }
        }
    }
}

pub(crate) struct OwnChip {
    chip: Rp2a03,
    pulses: [Pulse; 2],
    silencing: bool,
    samples: Vec<f32>,
}

fn mute(chip: &mut Rp2a03, bit: u8, muted: bool) {
    let mask = chip.mute_mask();
    chip.set_mute_mask(if muted { mask | bit } else { mask & !bit });
}

impl OwnChip {
    pub(crate) fn add(&mut self, rate: u32, out: &mut [f32]) {
        // Use the same render block length for both resamplers, including
        // the fractional-frame adjustments made by the device queue.
        self.samples.resize(out.len(), 0.);
        self.chip.render_mono_f32(rate, &mut self.samples);
        for (sum, sample) in out.iter_mut().zip(&self.samples) {
            *sum = (*sum + sample).clamp(-1., 1.);
        }
    }
}

impl Hardware {
    fn route_audio(&mut self) {
        if self.full_music == self.music.is_some() {
            return;
        }
        if !self.full_music {
            // The original chip has kept playing the shared arrangement.
            self.music = None;
            self.apu.set_mute_mask(0);
            return;
        }
        let mut chip = self.apu.clone();
        let mut effects = 0;
        for offset in CHANNELS {
            if self.ram[CHANNEL_ACTIVE + offset] >= 128 {
                effects |= 1 << (offset / 4);
            }
        }
        // A held effect at switch time belongs only on the original chip.
        // Each new music note reopens its channel on the music chip.
        chip.set_mute_mask(effects);
        self.apu.set_mute_mask(MUTE_ALL & !effects);
        self.music = Some(OwnChip {
            chip,
            pulses: [0, 4].map(|i| Pulse::read(&self.ram, i)),
            silencing: false,
            samples: Vec::new(),
        });
    }

    pub(super) fn sound_frame(&mut self) -> Result<(), String> {
        self.route_audio();
        for offset in CHANNELS {
            self.ram[MUSIC_ACTIVE + offset] = 0;
            self.ram[CHANNEL_ACTIVE + offset] &= 128;
        }
        let priority = self.ram[PRIORITY_SOUND];
        let effect = if priority == 0 {
            self.ram[SOUND_EFFECT]
        } else {
            self.ram[PRIORITY_SOUND] = 255;
            priority
        };
        if let (Some(music), 1..=254) = (&mut self.music, effect) {
            music.silencing = effect & 127 == SILENCE;
        }
        update_group(self, 0, effect)?;
        update_group(self, 16, self.ram[MUSIC_REQUEST])?;
        for offset in CHANNELS {
            self.route_channel(offset);
        }
        for offset in [4, 0] {
            self.ram[CURRENT_PULSE] = (offset / 4) as u8;
            self.advance_pulse(offset);
        }
        self.ram[CURRENT_PULSE] = 255;
        Ok(())
    }

    fn route_channel(&mut self, offset: usize) {
        let effect = self.ram[CHANNEL_ACTIVE + offset];
        let note = self.ram[MUSIC_ACTIVE + offset] != 0;
        let bit = 1 << (offset / 4);
        let address = 0x4000 + offset as u16;
        if let Some(music) = &mut self.music {
            if note {
                mute(&mut music.chip, bit, false);
                for i in 0..4 {
                    music
                        .chip
                        .write_register(address + i as u16, self.ram[MUSIC_REGISTERS + offset + i]);
                }
                if offset < 8 {
                    music.pulses[offset / 4] = Pulse {
                        volume: self.ram[MUSIC_REGISTERS + offset],
                        vibrato: self.ram[VIBRATO + offset],
                        phase: self.ram[VIBRATO_PHASE + offset],
                    };
                }
            }
            // Pause deliberately silences both chips.
            if music.silencing && effect > 128 {
                mute(&mut music.chip, bit, true);
            }
        }
        let base = match effect {
            128 => return, // An effect is holding its last note.
            129.. => CHANNEL_REGISTERS,
            _ if note => MUSIC_REGISTERS,
            _ => return,
        };
        if self.music.is_some() {
            mute(&mut self.apu, bit, base == MUSIC_REGISTERS);
        }
        for i in 0..4 {
            self.apu
                .write_register(address + i as u16, self.ram[base + offset + i]);
        }
        if offset < 8 {
            self.ram[VIBRATO_ACTIVE + offset] = if base == CHANNEL_REGISTERS {
                0
            } else {
                self.ram[VIBRATO + offset]
            };
        }
    }

    fn advance_pulse(&mut self, offset: usize) {
        let r = &mut self.ram;
        let mut decay = false;
        if r[DECAY + offset] != 0 {
            r[DECAY_DELAY + offset] = r[DECAY_DELAY + offset].wrapping_sub(1);
            if r[DECAY_DELAY + offset] == 0 {
                r[DECAY_DELAY + offset] = r[DECAY_RATE + offset];
                decay = true;
            }
        }
        let period = r[MUSIC_REGISTERS + 2 + offset];
        let mut shared = Pulse::read(r, offset);
        shared.advance(
            &mut self.apu,
            &self.data,
            offset,
            period,
            decay,
            r[CHANNEL_ACTIVE + offset] >= 128,
        );
        r[VIBRATO_PHASE + offset] = shared.phase;
        r[MUSIC_REGISTERS + offset] = shared.volume;
        if let Some(music) = &mut self.music {
            music.pulses[offset / 4].advance(
                &mut music.chip,
                &self.data,
                offset,
                period,
                decay,
                false,
            );
        }
    }
}

const CHANNELS: [usize; 4] = [0, 4, 8, 12];
/// Wave lengths of two octaves, from which all others are halved.
const PERIODS: [u16; 24] = [
    1710, 1614, 1524, 1438, 1357, 1281, 1209, 1141, 1077, 1017, 960, 906, 855, 807, 762, 719, 679,
    641, 605, 571, 539, 508, 480, 453,
];

/// The triangle part of song 49 plays notes above the scale. They all sound
/// this wave length.
const OFF_SCALE: u16 = 0xa5b2;

/// Each channel has one record in each of four parallel arrays. The upper
/// four records (offsets 16..28) are the background track.
#[derive(Clone, Copy)]
struct Voice(usize);
impl Voice {
    fn pulse(self) -> bool {
        matches!(self.0, 16 | 20)
    }
    fn start(self, h: &mut Hardware, ptr: u16) {
        let i = self.0;
        h.put_ptr(STREAM_PTR + i, ptr);
        for field in [NOTE_LENGTH, FINE_TUNE, CHANNEL_ACTIVE, IN_PHRASE, TRANSPOSE] {
            h.ram[field + i] = 0
        }
        h.ram[NOTE_AGE + i] = 255;
        h.ram[CHANNEL_REGISTERS + 1 + i] = 127;
        h.ram[LENGTH_BITS + i] = 64;
    }
    fn play(self, h: &mut Hardware, note: u8) {
        let i = self.0;
        let period = if i % 16 == 12 {
            u16::from(note & 15)
        } else {
            h.ram[SOUND_PTR] = note;
            let index = (note & 15).wrapping_add(h.ram[TRANSPOSE + i]) & 127;
            PERIODS.get(usize::from(index)).unwrap_or(&OFF_SCALE) >> (note >> 4)
        };
        let [lo, hi] = period.to_le_bytes();
        h.ram[CHANNEL_REGISTERS + 2 + i] = if i % 16 == 12 {
            lo
        } else {
            lo.wrapping_add(h.ram[FINE_TUNE + i])
        };
        h.ram[CHANNEL_REGISTERS + 3 + i] = hi | h.ram[LENGTH_BITS + i];
        if self.pulse() {
            h.ram[CHANNEL_REGISTERS + i] = h.ram[PULSE_VOLUME + i];
            h.ram[DECAY_DELAY - 16 + i] = h.ram[DECAY_RATE - 16 + i];
            h.ram[VIBRATO_PHASE - 16 + i] = 0;
        }
        h.ram[CHANNEL_ACTIVE + i] = 0x81;
    }

    fn tick(self, h: &mut Hardware) -> Result<(), String> {
        let i = self.0;
        let age = h.ram[NOTE_AGE + i].wrapping_add(1);
        h.ram[NOTE_AGE + i] = age;
        if age != h.ram[NOTE_LENGTH + i] {
            return Ok(());
        }
        h.ram[NOTE_AGE + i] = 0;
        let mut cursor = h.ptr(STREAM_PTR + i);
        // Control commands consume no frames. A note or rest ends the tick.
        for _ in 0..1024 {
            let event = h.music(cursor);
            if event < 128 {
                self.play(h, event);
                cursor = cursor.wrapping_add(1);
            } else if event >= 0x90 {
                h.ram[NOTE_LENGTH + i] = event - 0x90;
                cursor = cursor.wrapping_add(1);
                continue;
            } else {
                let cmd = event & 15;
                let mut argument = |h: &mut Hardware| {
                    cursor = cursor.wrapping_add(1);
                    h.music(cursor)
                };
                match cmd {
                    0 => {
                        let volume = argument(h);
                        h.ram[CHANNEL_REGISTERS + i] = volume;
                        if self.pulse() {
                            h.ram[PULSE_VOLUME + i] = volume
                        }
                    }
                    1 => h.ram[CHANNEL_REGISTERS + 1 + i] = argument(h),
                    2 => h.ram[FINE_TUNE + i] = argument(h),
                    3 => h.ram[LENGTH_BITS + i] = argument(h),
                    4 => h.ram[SOUND_COMMAND] = argument(h),
                    5 | 11 => {
                        let target = u16::from_le_bytes([argument(h), argument(h)]);
                        h.put_ptr(SOUND_PTR, target);
                        if cmd == 5 {
                            // A voice supports a single saved phrase position.
                            h.ram[IN_PHRASE + i] = 128;
                            h.put_ptr(PHRASE_RETURN_PTR + i, cursor);
                        }
                        cursor = target;
                        continue;
                    }
                    6 if h.ram[IN_PHRASE + i] >= 128 => {
                        h.ram[IN_PHRASE + i] = 0;
                        cursor = h.ptr(PHRASE_RETURN_PTR + i).wrapping_add(1);
                        continue;
                    }
                    6 => {
                        let group = i & 16;
                        if group == 0 {
                            h.ram[PRIORITY_SOUND] = 0
                        }
                        h.ram[SOUND_EFFECT + group] = 0;
                        for c in CHANNELS {
                            h.ram[CHANNEL_ACTIVE + group + c] = 0
                        }
                    }
                    7 => {} // Hold at this command until a new stream is queued.
                    8 => {
                        let level = argument(h);
                        h.write(0x4011, level);
                        if let Some(music) = &mut h.music {
                            mute(&mut h.apu, DMC, i >= 16);
                            if i >= 16 {
                                music.chip.write_register(0x4011, level);
                            }
                        }
                    }
                    9 => {} // One rest.
                    10 => h.ram[TRANSPOSE + i] = argument(h),
                    12 => {
                        let enabled = argument(h) != 0;
                        if self.pulse() {
                            h.ram[VIBRATO - 16 + i] = u8::from(enabled)
                        }
                    }
                    13 => {
                        let enabled = argument(h) != 0;
                        let rate = if enabled { argument(h) } else { 0 };
                        if self.pulse() {
                            h.ram[DECAY - 16 + i] = u8::from(enabled);
                            h.ram[DECAY_RATE - 16 + i] = rate;
                            h.ram[DECAY_DELAY - 16 + i] = rate;
                        }
                    }
                    _ => return Err(format!("Unknown sound command {event:02X} at {cursor:04X}")),
                }
                if cmd != 7 {
                    cursor = cursor.wrapping_add(1)
                }
                if !matches!(cmd, 6 | 7 | 9) {
                    continue;
                }
            }
            h.put_ptr(SOUND_CURSOR, cursor);
            h.put_ptr(STREAM_PTR + i, cursor);
            return Ok(());
        }
        Err(format!("Unterminated sound sequence at {cursor:04X}"))
    }
}
impl Hardware {
    fn music(&self, at: u16) -> u8 {
        // Past the end, hold until the next song.
        self.data
            .music
            .get(usize::from(at))
            .copied()
            .unwrap_or(0x87)
    }
}
fn update_group(h: &mut Hardware, group: usize, request: u8) -> Result<(), String> {
    match request {
        0 => {}
        255 => {
            for offset in CHANNELS {
                Voice(group + offset).tick(h)?
            }
        }
        id => {
            let song = h.data.songs.get(usize::from(id & 127));
            let song = *song.ok_or_else(|| format!("No sound {id}"))?;
            for (offset, ptr) in CHANNELS.into_iter().zip(song) {
                Voice(group + offset).start(h, ptr);
            }
            h.ram[SOUND_EFFECT + group] = 255;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Machine;

    const FRAMES: usize = 2200;
    /// Play the first stage's song with an effect now and then. Returns the
    /// sound of the music alone, or of everything, and the RAM.
    fn play(full: bool, effects: &[u8]) -> (Vec<f32>, Vec<f32>, [u8; RAM_SIZE]) {
        let rom = std::fs::read(crate::ROM).unwrap();
        let mut game = Machine::load(&rom).unwrap();
        let h = &mut game.hw;
        h.full_music = full;
        h.ram[MUSIC_REQUEST] = 0x30;
        let (mut music, mut all) = (Vec::new(), Vec::new());
        for frame in 0..FRAMES {
            if frame % 50 == 20 && !effects.is_empty() {
                h.ram[PRIORITY_SOUND] = effects[frame / 50 % effects.len()];
            }
            h.sound_frame().unwrap();
            let mut samples = [0.; 800];
            h.mix(48000, &mut samples);
            if let Some(own) = &h.music {
                music.extend_from_slice(&own.samples);
            }
            all.extend(samples);
        }
        (music, all, h.ram)
    }
    #[test]
    #[ignore = "requires local US cartridge"]
    fn effects_leave_the_music_alone() {
        // The effects that play during a stage, but not the one for the pause.
        let effects: Vec<u8> = (3..=0x2f).filter(|i| !matches!(i, 0x12 | 0x22)).collect();
        let (alone, no_effects, _) = play(true, &[]);
        let (music, all, ram) = play(true, &effects);
        assert!(music == alone, "the music changed");
        assert!(all != alone, "no effect was heard");
        let (_, original, before) = play(false, &effects);
        assert!(ram == before, "the RAM depends on the setting");
        assert!(all != original);
        assert!(all.iter().all(|s| s.abs() < 1.), "clipped output");
        let (_, one, _) = play(false, &[]);
        assert!(
            one == no_effects,
            "the second chip changed music-only samples"
        );
    }

    #[test]
    #[ignore = "requires local US cartridge"]
    fn switching_chips_preserves_the_shared_driver() {
        let rom = std::fs::read(crate::ROM).unwrap();
        let mut original = Machine::load(&rom).unwrap();
        let mut switched = Machine::load(&rom).unwrap();
        let mut samples = [0.; 800];
        let mut heard = false;
        for frame in 0..800 {
            // Include switches during held effects and sustained music notes.
            let enabled = matches!(frame, 51..=200 | 305..=423 | 500..=550);
            switched.hw.full_music = enabled;
            let count = 735 + frame % 17;
            for h in [&mut original.hw, &mut switched.hw] {
                if frame == 0 {
                    h.ram[MUSIC_REQUEST] = 0x30;
                }
                if frame % 100 == 48 {
                    h.ram[PRIORITY_SOUND] = 3;
                }
                h.sound_frame().unwrap();
                h.mix(44100, &mut samples[..count]);
            }
            assert!(
                original.hw.ram == switched.hw.ram,
                "driver diverged at {frame}"
            );
            assert_eq!(switched.hw.music.is_some(), enabled);
            if !enabled {
                assert_eq!(switched.hw.apu.mute_mask(), 0);
            }
            assert!(samples[..count].iter().all(|s| s.abs() < 1.));
            if frame > 570 {
                heard |= samples[..count].iter().any(|s| s.abs() > 0.01);
            }
        }
        assert!(heard, "music did not resume on the shared chip");
    }

    #[test]
    #[ignore = "requires local US cartridge"]
    fn the_pause_silences_everything() {
        let rom = std::fs::read(crate::ROM).unwrap();
        let mut game = Machine::load(&rom).unwrap();
        let h = &mut game.hw;
        h.full_music = true;
        h.ram[MUSIC_REQUEST] = 0x30;
        let mut resumed = false;
        for frame in 0..500 {
            if frame == 300 {
                h.ram[SOUND_EFFECT] = SILENCE;
            }
            // The pause starts right after the silence was played.
            if frame == 400 {
                h.ram[PRIORITY_SOUND] = 0x11;
            }
            if frame <= 301 || frame >= 400 {
                h.sound_frame().unwrap();
            }
            let mut samples = [0.; 800];
            h.mix(48000, &mut samples);
            let peak = samples.iter().fold(0f32, |p, s| p.max(s.abs()));
            assert!(
                !(330..400).contains(&frame) || peak < 0.01,
                "frame {frame}: {peak}"
            );
            if frame >= 420 {
                resumed |= h
                    .music
                    .as_ref()
                    .unwrap()
                    .samples
                    .iter()
                    .any(|s| s.abs() > 0.01);
            }
        }
        assert!(resumed, "music stayed silent when play resumed");
    }
}
