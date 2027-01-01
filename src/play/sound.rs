//! The stream decoders populate two sets of four channel records.
//! Sound effects get first choice of hardware channels each frame.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::tables,
};

impl Machine {
    pub(super) fn sound_frame(&mut self) -> Result<(), String> {
        let h = &mut self.hw;
        for offset in CHANNELS {
            h.ram[MUSIC_ACTIVE + offset] = 0;
            h.ram[CHANNEL_ACTIVE + offset] &= 128;
        }
        let priority = h.ram[PRIORITY_SOUND];
        let effect = if priority == 0 {
            h.ram[SOUND_EFFECT]
        } else {
            h.ram[PRIORITY_SOUND] = 255;
            priority
        };
        update_group(h, 0, effect)?;
        update_group(h, 16, h.ram[MUSIC_REQUEST])?;
        for offset in CHANNELS {
            let effect = h.ram[CHANNEL_ACTIVE + offset];
            let base = match effect {
                128 => continue,
                129.. => CHANNEL_REGISTERS,
                _ if h.ram[MUSIC_ACTIVE + offset] != 0 => MUSIC_REGISTERS,
                _ => continue,
            };
            for i in offset..offset + 4 {
                h.write(0x4000 + i as u16, h.ram[base + i]);
            }
            if offset < 8 {
                h.ram[VIBRATO_ACTIVE + offset] = if base == CHANNEL_REGISTERS {
                    0
                } else {
                    h.ram[VIBRATO + offset]
                }
            }
        }
        // The two pulse channels have software vibrato and volume decay.
        for offset in [4, 0] {
            h.ram[CURRENT_PULSE] = (offset / 4) as u8;
            if h.ram[VIBRATO_ACTIVE + offset] != 0 {
                let phase = h.ram[VIBRATO_PHASE + offset].wrapping_add(1);
                let phase = if phase == 20 { 12 } else { phase };
                h.ram[VIBRATO_PHASE + offset] = phase;
                let delta = h.table(tables::VIBRATO, phase.into());
                h.write(
                    0x4002 + offset as u16,
                    h.ram[MUSIC_REGISTERS + 2 + offset].wrapping_add(delta),
                );
            }
            if h.ram[DECAY + offset] == 0 {
                continue;
            }
            let delay = &mut h.ram[DECAY_DELAY + offset];
            *delay = delay.wrapping_sub(1);
            if *delay != 0 {
                continue;
            }
            h.ram[DECAY_DELAY + offset] = h.ram[DECAY_RATE + offset];
            let volume = h.ram[MUSIC_REGISTERS + offset];
            if volume & 15 == 0 {
                continue;
            }
            if h.ram[CHANNEL_ACTIVE + offset] >= 128 {
                h.ram[MUSIC_REGISTERS + offset] = volume & 0xf0
            } else {
                h.ram[MUSIC_REGISTERS + offset] = volume - 1;
                h.write(0x4000 + offset as u16, volume - 1);
            }
        }
        h.ram[CURRENT_PULSE] = 255;
        self.reg.x = 0;
        Ok(())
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
                        h.write(0x4011, level)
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
