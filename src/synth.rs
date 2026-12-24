//! The sound itself: an endless run of short tones at random pitches.
//!
//! This knows nothing about audio devices or where the load comes from, so it
//! can be tested directly.

use std::f32::consts::TAU;
use std::ops::RangeInclusive;

/// Range of starting pitches, in Hz.
const PITCH_HZ: RangeInclusive<f32> = 300.0..=2350.0;

/// How far each tone slides upward while it sounds, as a ratio.
const SLIDE: f32 = 1.03;

/// Time from the start of one tone to the start of the next, in seconds.
const BEAT_SECS: f32 = 0.120;

/// The shortest beat, reached at full load.
const FAST_BEAT_SECS: f32 = 0.095;

/// Load, from 0 to 1, above which the beat starts to speed up.
const FAST_LOAD: f32 = 0.5;

/// How long each tone sounds, in seconds. The rest of the beat is silent.
const TONE_SECS: f32 = 0.080;

/// Load, from 0 to 1, at or below which there is only silence. This is above
/// zero because a desktop with nothing much to do still uses some CPU.
const QUIET_LOAD: f32 = 0.12;

/// Load, from 0 to 1, at which `REST_CHANCE` applies. At or above this, two
/// beats in a row are never silent.
const NORMAL_LOAD: f32 = 0.20;

/// Chance that a beat is silent at normal load and at full load.
const REST_CHANCE: f32 = 0.125;
const BUSY_REST_CHANCE: f32 = 0.02;

/// Fade at each end of a tone, in seconds. Without it, tones click.
const FADE_SECS: f32 = 0.004;

/// Strength of the fundamental and each overtone, which add a slight buzz.
const HARMONICS: [f32; 4] = [1.0, 0.25, 0.10, 0.05];

/// Output level, out of 1.0.
const LEVEL: f32 = 0.2;

pub struct Synth {
    rng: fastrand::Rng,
    sample_rate: f32,
    /// How busy to sound, from 0 to 1.
    load: f32,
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
        // The first beat is chosen on the first sample, once the load is set.
        Synth {
            rng,
            sample_rate,
            load: NORMAL_LOAD,
            rest: false,
            hz: 0.0,
            phase: 0.0,
            pos: 0,
            beat_len: 0,
            tone_len: (TONE_SECS * sample_rate) as u32,
        }
    }

    /// Set how busy to sound, from 0 to 1. Takes effect on the next beat.
    pub fn set_load(&mut self, load: f32) {
        self.load = load.clamp(0.0, 1.0);
    }

    fn next_beat(&mut self) {
        let may_rest = !self.rest || self.load < NORMAL_LOAD;
        self.rest = may_rest && self.rng.f32() < rest_chance(self.load);
        self.beat_len = (beat_secs(self.load) * self.sample_rate) as u32;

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

fn rest_chance(load: f32) -> f32 {
    if load < NORMAL_LOAD {
        let above = (load - QUIET_LOAD).max(0.0) / (NORMAL_LOAD - QUIET_LOAD);
        lerp(1.0, REST_CHANCE, above)
    } else {
        let above = (load - NORMAL_LOAD) / (1.0 - NORMAL_LOAD);
        lerp(REST_CHANCE, BUSY_REST_CHANCE, above)
    }
}

fn beat_secs(load: f32) -> f32 {
    let above = (load - FAST_LOAD).max(0.0) / (1.0 - FAST_LOAD);
    lerp(BEAT_SECS, FAST_BEAT_SECS, above)
}

fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn synth() -> Synth {
        let mut synth = Synth::new(RATE, fastrand::Rng::with_seed(1));
        synth.next_beat();
        synth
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

    #[test]
    fn load_adds_beeps_and_speed_but_never_shortens_tones() {
        // Count tones in a minute, and check that each one is full length.
        let tones_at = |load: f32| {
            let mut synth = synth();
            synth.set_load(load);
            synth.next_beat();
            let (mut samples, mut tones) = (0, 0);
            while samples < RATE * 60 {
                assert!(synth.beat_len > synth.tone_len);
                assert_eq!(synth.tone_len, (TONE_SECS * RATE as f32) as u32);
                samples += synth.beat_len;
                tones += u32::from(!synth.rest);
                synth.next_beat();
            }
            tones
        };
        let counts = [QUIET_LOAD, 0.16, 0.2, 0.5, 1.0].map(tones_at);
        assert!(counts.is_sorted_by(|a, b| a < b), "{counts:?}");
        assert_eq!(counts[0], 0);
        assert!((590..=632).contains(&counts[4]), "{counts:?}");
    }

    #[test]
    fn quiet_machine_is_silent_from_the_first_sample() {
        for load in [0.0, QUIET_LOAD] {
            let mut synth = Synth::new(RATE, fastrand::Rng::with_seed(1));
            synth.set_load(load);
            assert!((0..RATE * 10).all(|_| synth.next_sample() == 0.0));
        }
    }
}
