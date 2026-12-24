//! The sound itself: an endless run of short tones at random pitches.
//!
//! This knows nothing about audio devices, so it can be tested directly and
//! later driven by something other than plain chance, such as CPU load.

use std::f32::consts::TAU;
use std::ops::RangeInclusive;

/// Range of starting pitches, in Hz.
const PITCH_HZ: RangeInclusive<f32> = 300.0..=2350.0;

/// How far each tone slides upward while it sounds, as a ratio.
const SLIDE: f32 = 1.03;

/// Time from the start of one tone to the start of the next, in seconds.
const BEAT_SECS: f32 = 0.120;

/// How long each tone sounds, in seconds. The rest of the beat is silent.
const TONE_SECS: f32 = 0.080;

/// Chance that a beat is silent, unless the one before it was.
const REST_CHANCE: f32 = 0.125;

/// Fade at each end of a tone, in seconds. Without it, tones click.
const FADE_SECS: f32 = 0.004;

/// Strength of the fundamental and each overtone, which add a slight buzz.
const HARMONICS: [f32; 4] = [1.0, 0.25, 0.10, 0.05];

/// Output level, out of 1.0.
const LEVEL: f32 = 0.2;

pub struct Synth {
    rng: fastrand::Rng,
    sample_rate: f32,
    /// Whether the current beat is silent.
    rest: bool,
    /// Starting pitch of the current tone, in Hz.
    hz: f32,
    /// Position within the wave's cycle, from 0 to 1.
    phase: f32,
    /// Samples already played of the current beat.
    pos: u32,
    /// Length of a beat in samples.
    beat_len: u32,
    /// Length of the sounding part of a beat in samples.
    tone_len: u32,
}

impl Synth {
    pub fn new(sample_rate: u32, rng: fastrand::Rng) -> Self {
        let sample_rate = sample_rate as f32;
        let mut synth = Synth {
            rng,
            sample_rate,
            rest: false,
            hz: 0.0,
            phase: 0.0,
            pos: 0,
            beat_len: (BEAT_SECS * sample_rate) as u32,
            tone_len: (TONE_SECS * sample_rate) as u32,
        };
        synth.next_beat();
        synth
    }

    fn next_beat(&mut self) {
        self.rest = !self.rest && self.rng.f32() < REST_CHANCE;

        // Pitch is heard logarithmically, so choose evenly in octaves.
        let (low, high) = (PITCH_HZ.start(), PITCH_HZ.end());
        self.hz = low * (high / low).powf(self.rng.f32());
        self.phase = 0.0;
        self.pos = 0;
    }

    /// Produce the next mono sample.
    pub fn next_sample(&mut self) -> f32 {
        if self.pos >= self.beat_len {
            self.next_beat();
        }
        let pos = self.pos;
        self.pos += 1;
        if self.rest || pos >= self.tone_len {
            return 0.0;
        }

        let from_edge = pos.min(self.tone_len - pos) as f32;
        let fade = (from_edge / (FADE_SECS * self.sample_rate)).min(1.0);
        let wave: f32 = (1u8..)
            .zip(HARMONICS)
            .map(|(n, strength)| strength * (self.phase * TAU * f32::from(n)).sin())
            .sum();

        let progress = pos as f32 / self.tone_len as f32;
        let hz = self.hz * (1.0 + (SLIDE - 1.0) * progress);
        self.phase = (self.phase + hz / self.sample_rate).fract();
        wave * fade * LEVEL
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
    fn pitches_stay_in_range() {
        let mut synth = synth();
        for _ in 0..10_000 {
            synth.next_beat();
            assert!((299.9..=2350.1).contains(&synth.hz), "{} Hz", synth.hz);
        }
    }

    #[test]
    fn tones_keep_a_steady_beat() {
        let mut synth = synth();
        for _ in 0..100 {
            // Skip rests, which have their own test.
            while synth.rest {
                synth.next_beat();
            }
            let beat: Vec<f32> = (0..synth.beat_len).map(|_| synth.next_sample()).collect();
            let (tone, gap) = beat.split_at(synth.tone_len as usize);
            assert!(tone.iter().any(|s| s.abs() > LEVEL * 0.9));
            assert!(gap.iter().all(|&s| s == 0.0));
            synth.next_beat();
        }
    }

    #[test]
    fn rests_are_silent_occasional_and_never_adjacent() {
        let mut synth = synth();
        let (mut rests, mut last) = (0, false);
        for _ in 0..1_000 {
            let rest = synth.rest;
            let silent = (0..synth.beat_len).all(|_| synth.next_sample() == 0.0);
            assert_eq!(silent, rest);
            assert!(!(rest && last));
            rests += u32::from(rest);
            last = rest;
            synth.next_beat();
        }
        assert!((70..=150).contains(&rests), "{rests} rests");
    }

    #[test]
    fn output_has_no_clicks_or_clipping() {
        let mut synth = synth();
        // The steepest the wave can be at the top pitch, plus the slope that
        // the fade adds.
        let total: f32 = HARMONICS.iter().sum();
        let steepness: f32 = (1u8..)
            .zip(HARMONICS)
            .map(|(n, strength)| f32::from(n) * strength)
            .sum();
        let limit =
            LEVEL * (TAU * PITCH_HZ.end() * SLIDE * steepness + total / FADE_SECS) / RATE as f32;
        let mut last = 0.0f32;
        for _ in 0..RATE * 60 {
            let sample = synth.next_sample();
            assert!((sample - last).abs() <= limit * 1.01);
            assert!(sample.abs() < 1.0);
            last = sample;
        }
    }
}
