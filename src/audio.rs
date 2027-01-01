//! Host output for the cartridge's sound driver. Register writes are grouped by frame.
//!
//! The game loop and the sound device run from different clocks. Each frame
//! therefore renders slightly more or less than 1/60 second of sound to hold
//! the queue near a target depth. The chip always runs at its true rate, so
//! this changes note lengths by a fraction of a frame and never the pitch.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    Arc,
    atomic::{AtomicU32, AtomicUsize, Ordering},
};

/// Single-producer, single-consumer sample queue. The device callback must not
/// lock or touch the allocator.
struct Ring {
    slots: Box<[AtomicU32]>,
    /// Total samples read and written. Both wrap, and the length is a power of two.
    read: AtomicUsize,
    written: AtomicUsize,
    /// Largest block the device has requested, in frames.
    block: AtomicUsize,
}

impl Ring {
    fn new(capacity: usize) -> Self {
        Self {
            slots: (0..capacity.next_power_of_two())
                .map(|_| AtomicU32::new(0))
                .collect(),
            read: AtomicUsize::new(0),
            written: AtomicUsize::new(0),
            block: AtomicUsize::new(0),
        }
    }
    fn len(&self) -> usize {
        // Load `read` first: it can never pass a later view of `written`.
        let read = self.read.load(Ordering::Acquire);
        self.written.load(Ordering::Acquire).wrapping_sub(read)
    }
    /// Producer only. Samples that do not fit are discarded.
    fn push(&self, samples: &[f32]) {
        let at = self.written.load(Ordering::Relaxed);
        let count = samples.len().min(self.slots.len() - self.len());
        for (i, s) in samples[..count].iter().enumerate() {
            self.slots[at.wrapping_add(i) & (self.slots.len() - 1)]
                .store(s.to_bits(), Ordering::Relaxed);
        }
        self.written
            .store(at.wrapping_add(count), Ordering::Release);
    }
    /// Consumer only.
    fn pop(&self) -> Option<f32> {
        if self.len() == 0 {
            return None;
        }
        let at = self.read.load(Ordering::Relaxed);
        let bits = self.slots[at & (self.slots.len() - 1)].load(Ordering::Relaxed);
        self.read.store(at.wrapping_add(1), Ordering::Release);
        Some(f32::from_bits(bits))
    }
    /// Queue depth to aim for: 50 ms, or more if the device takes large blocks.
    fn target(&self, rate: u32) -> usize {
        let block = self.block.load(Ordering::Relaxed);
        (rate as usize / 20)
            .max(block * 2 + rate as usize / 60)
            .min(self.slots.len() / 2)
    }
}

/// Device side of the queue. Waits for a full cushion before starting, and
/// fades around any gap so that a stall does not click.
struct Player {
    ring: Arc<Ring>,
    rate: u32,
    playing: bool,
    last: f32,
    gain: f32,
}

impl Player {
    fn new(ring: Arc<Ring>, rate: u32) -> Self {
        Self {
            ring,
            rate,
            playing: false,
            last: 0.0,
            gain: 0.0,
        }
    }
    fn fill(&mut self, out: &mut [f32], channels: usize) {
        self.ring
            .block
            .fetch_max(out.len() / channels, Ordering::Relaxed);
        // Let a fade-out finish before resuming.
        if !self.playing && self.gain == 0.0 {
            self.playing = self.ring.len() >= self.ring.target(self.rate);
        }
        let step = 200.0 / self.rate as f32; // 5 ms fade
        for frame in out.chunks_exact_mut(channels) {
            if self.playing {
                match self.ring.pop() {
                    Some(s) => self.last = s,
                    None => self.playing = false,
                }
            }
            self.gain = if self.playing {
                (self.gain + step).min(1.0)
            } else {
                (self.gain - step).max(0.0)
            };
            frame.fill(self.last * self.gain);
        }
    }
}

/// Samples to render for one frame, given the current queue depth.
fn frame_samples(nominal: usize, queued: usize, target: usize) -> usize {
    let correction = (target as isize - queued as isize) / 16;
    let limit = nominal as isize / 4;
    nominal.saturating_add_signed(correction.clamp(-limit, limit))
}

pub struct Output {
    _stream: cpal::Stream,
    ring: Arc<Ring>,
    samples: Vec<f32>,
    rate: u32,
    fraction: u32,
}

impl Output {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no output device")?;
        let config = device.default_output_config()?;
        if config.sample_format() != cpal::SampleFormat::F32 {
            return Err("expected floating-point device output".into());
        }
        let channels = config.channels() as usize;
        let rate = config.sample_rate().0;
        let ring = Arc::new(Ring::new(rate as usize / 2));
        let mut player = Player::new(ring.clone(), rate);
        let stream = device.build_output_stream(
            &config.into(),
            move |out: &mut [f32], _| player.fill(out, channels),
            |e| eprintln!("Audio stream: {e}"),
            None,
        )?;
        stream.play()?;
        Ok(Self {
            _stream: stream,
            ring,
            samples: Vec::new(),
            rate,
            fraction: 0,
        })
    }
    pub fn submit(&mut self, hw: &mut crate::machine::Hardware) {
        self.fraction += self.rate;
        let nominal = (self.fraction / 60) as usize;
        self.fraction %= 60;
        let count = frame_samples(nominal, self.ring.len(), self.ring.target(self.rate));
        self.samples.resize(count, 0.0);
        hw.mix(self.rate, &mut self.samples);
        self.ring.push(&self.samples);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simulates ten seconds at a given game speed and device block size.
    /// Returns samples lost to gaps after startup, and the deepest queue.
    fn run(fps: f64, rate: u32, block: usize) -> (usize, usize) {
        let ring = Arc::new(Ring::new(rate as usize / 2));
        let mut player = Player::new(ring.clone(), rate);
        let mut out = vec![0.0; block * 2];
        let (mut frame, mut gaps, mut deepest) = (0u32, 0, 0);
        for n in 0..rate as usize * 10 / block {
            let now = (n * block) as f64 / rate as f64;
            while f64::from(frame) / fps <= now {
                let count = frame_samples(rate as usize / 60, ring.len(), ring.target(rate));
                ring.push(&vec![1.0; count]);
                frame += 1;
            }
            player.fill(&mut out, 2);
            if now > 1.0 {
                gaps += out.chunks(2).filter(|f| f[0] != 1.0).count();
                deepest = deepest.max(ring.len());
            }
        }
        (gaps, deepest)
    }

    #[test]
    fn clock_mismatch_has_no_gaps() {
        for rate in [44100, 48000, 96000] {
            for block in [128, 512, 1024, 4096] {
                for fps in [56.8, 59.94, 60.0, 60.1, 63.0] {
                    let (gaps, deepest) = run(fps, rate, block);
                    assert_eq!(gaps, 0, "{fps} fps, {rate} Hz, block {block}");
                    assert!(
                        deepest < rate as usize / 4,
                        "latency {deepest} at {fps} fps"
                    );
                }
            }
        }
    }

    #[test]
    fn stall_fades_and_recovers() {
        let ring = Arc::new(Ring::new(24000));
        let mut player = Player::new(ring.clone(), 48000);
        let mut out = [0.0; 500];
        let mut heard = Vec::new();
        for _ in 0..2 {
            ring.push(&[1.0; 3000]);
            for _ in 0..8 {
                player.fill(&mut out, 1);
                heard.extend_from_slice(&out);
            }
        }
        assert!(heard.windows(2).all(|w| (w[0] - w[1]).abs() < 0.01));
        assert_eq!(heard[2000], 1.0);
        assert_eq!(heard[3999], 0.0);
        assert_eq!(heard[6000], 1.0);
    }

    #[test]
    fn full_ring_discards_and_keeps_order() {
        let ring = Ring::new(4);
        ring.push(&[1., 2., 3.]);
        assert_eq!(ring.pop(), Some(1.));
        ring.push(&[4., 5., 6.]);
        let rest: Vec<_> = std::iter::from_fn(|| ring.pop()).collect();
        assert_eq!(rest, [2., 3., 4., 5.]);
    }
}
