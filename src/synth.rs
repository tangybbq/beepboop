//! The sound itself: an endless run of short sine tones at random pitches.
//!
//! This knows nothing about audio devices, so it can be tested directly and
//! later driven by something other than plain chance, such as CPU load.

use std::f32::consts::TAU;
use std::ops::RangeInclusive;

/// Range of pitches, in Hz.
const PITCH_HZ: RangeInclusive<f32> = 200.0..=2000.0;

/// Range of tone lengths, in seconds.
const TONE_SECS: RangeInclusive<f32> = 0.08..=0.30;

/// Fade at each end of a tone, in seconds. Without it, tones click.
const FADE_SECS: f32 = 0.004;

/// Peak output level, out of 1.0.
const LEVEL: f32 = 0.2;

pub struct Synth {
    rng: fastrand::Rng,
    sample_rate: f32,
    /// Position within the sine cycle, from 0 to 1.
    phase: f32,
    /// Fraction of a cycle to advance on each sample.
    step: f32,
    /// Samples already played of the current tone.
    pos: u32,
    /// Length of the current tone in samples.
    len: u32,
}

impl Synth {
    pub fn new(sample_rate: u32, rng: fastrand::Rng) -> Self {
        let mut synth = Synth {
            rng,
            sample_rate: sample_rate as f32,
            phase: 0.0,
            step: 0.0,
            pos: 0,
            len: 0,
        };
        synth.next_tone();
        synth
    }

    fn next_tone(&mut self) {
        // Pitch is heard logarithmically, so choose evenly in octaves.
        let (low, high) = (PITCH_HZ.start(), PITCH_HZ.end());
        let hz = low * (high / low).powf(self.rng.f32());

        let (short, long) = (TONE_SECS.start(), TONE_SECS.end());
        let secs = short + (long - short) * self.rng.f32();

        self.phase = 0.0;
        self.step = hz / self.sample_rate;
        self.pos = 0;
        self.len = (secs * self.sample_rate) as u32;
    }

    /// Produce the next mono sample.
    pub fn next_sample(&mut self) -> f32 {
        if self.pos >= self.len {
            self.next_tone();
        }

        let from_edge = self.pos.min(self.len - self.pos) as f32;
        let fade = (from_edge / (FADE_SECS * self.sample_rate)).min(1.0);
        let sample = (self.phase * TAU).sin() * fade * LEVEL;

        self.phase = (self.phase + self.step).fract();
        self.pos += 1;
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn synth() -> Synth {
        Synth::new(RATE, fastrand::Rng::with_seed(1))
    }

    #[test]
    fn tones_stay_in_range() {
        let mut synth = synth();
        for _ in 0..10_000 {
            synth.next_tone();
            let hz = synth.step * RATE as f32;
            let secs = synth.len as f32 / RATE as f32;
            assert!((199.9..=2000.1).contains(&hz), "{hz} Hz");
            assert!((0.0799..=0.3001).contains(&secs), "{secs} s");
        }
    }

    #[test]
    fn output_is_audible_without_clicks() {
        let mut synth = synth();
        // The steepest a full-level sine at the top pitch can be, plus the
        // slope that the fade adds.
        let limit = LEVEL * (TAU * PITCH_HZ.end() + 1.0 / FADE_SECS) / RATE as f32;
        let (mut last, mut peak) = (0.0f32, 0.0f32);
        for _ in 0..RATE * 60 {
            let sample = synth.next_sample();
            assert!((sample - last).abs() <= limit * 1.01);
            peak = peak.max(sample.abs());
            last = sample;
        }
        assert!(peak > LEVEL * 0.95 && peak <= LEVEL);
    }
}
