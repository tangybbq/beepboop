//! Measures how busy the CPU is, smoothed so that the sound shifts gradually.

use std::sync::Arc;
use std::time::{Duration, Instant};

use sysinfo::System;

use crate::audio::Controls;

/// Roughly how long the smoothed load takes to follow a change.
const SMOOTH_SECS: f32 = 1.5;

/// Keep the controls up to date with the load, from a thread of its own so that
/// it carries on while the window is hidden.
pub fn follow(controls: Arc<Controls>) -> Result<(), sysinfo::Error> {
    let mut meter = LoadMeter::new()?;
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(LoadMeter::INTERVAL);
            controls.load.set(meter.read());
        }
    });
    Ok(())
}

pub struct LoadMeter {
    system: System,
    last: Instant,
    /// Smoothed load from 0 to 1, once there has been a reading.
    load: Option<f32>,
}

impl LoadMeter {
    /// How often to call `read`. The system's figures need at least 200 ms
    /// between readings.
    pub const INTERVAL: Duration = Duration::from_millis(250);

    fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        // Usage is measured between refreshes, so this sets the baseline.
        system.refresh_cpu_usage();
        Ok(LoadMeter {
            system,
            last: Instant::now(),
            load: None,
        })
    }

    /// Read the load across all cores, from 0 to 1.
    fn read(&mut self) -> f32 {
        self.system.refresh_cpu_usage();
        let now = Instant::now();
        let elapsed = now - self.last;
        self.last = now;

        let raw = (self.system.global_cpu_usage() / 100.0).clamp(0.0, 1.0);
        let load = match self.load {
            Some(load) => smooth(load, raw, elapsed),
            None => raw,
        };
        self.load = Some(load);
        load
    }
}

fn smooth(load: f32, raw: f32, elapsed: Duration) -> f32 {
    raw + (load - raw) * (-elapsed.as_secs_f32() / SMOOTH_SECS).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_follows_changes_gradually() {
        let after = |secs: f32| {
            let steps = (secs / LoadMeter::INTERVAL.as_secs_f32()) as u32;
            (0..steps).fold(0.0, |load, _| smooth(load, 1.0, LoadMeter::INTERVAL))
        };
        assert!(after(0.25) < 0.2);
        assert!((0.6..0.7).contains(&after(1.5)));
        assert!(after(6.0) > 0.95);
    }
}
