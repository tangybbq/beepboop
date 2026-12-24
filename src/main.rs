//! Beep Boop: 1960s-style computer sounds that follow the CPU load.

mod load;
mod synth;

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

use load::LoadMeter;
use synth::Synth;

const USAGE: &str = "usage: beepboop [SECONDS] [--load PERCENT]

Plays until Ctrl-C if SECONDS is not given. --load sounds as if the CPU were
that busy, from 0 to 100, instead of measuring it.";

struct Options {
    duration: Option<Duration>,
    /// Load to use in place of the real one, from 0 to 1.
    fixed_load: Option<f32>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Option<Options> {
    let mut options = Options {
        duration: None,
        fixed_load: None,
    };
    while let Some(arg) = args.next() {
        if arg == "--load" {
            let percent: f32 = args.next()?.parse().ok()?;
            if !(0.0..=100.0).contains(&percent) {
                return None;
            }
            options.fixed_load = Some(percent / 100.0);
        } else if options.duration.is_none() {
            let secs = arg.parse().ok()?;
            options.duration = Some(Duration::try_from_secs_f64(secs).ok()?);
        } else {
            return None;
        }
    }
    Some(options)
}

/// The load, shared with the audio thread, which must never wait on a lock.
#[derive(Clone)]
struct SharedLoad(Arc<AtomicU32>);

impl SharedLoad {
    fn new(load: f32) -> Self {
        SharedLoad(Arc::new(AtomicU32::new(load.to_bits())))
    }

    fn set(&self, load: f32) {
        self.0.store(load.to_bits(), Ordering::Relaxed);
    }

    fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let Some(options) = parse_args(std::env::args().skip(1)) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };

    // Take a first reading before playing, so the sound starts out right.
    let mut meter = match options.fixed_load {
        Some(_) => None,
        None => Some(LoadMeter::new()?),
    };
    let first = match (&mut meter, options.fixed_load) {
        (Some(meter), _) => {
            std::thread::sleep(LoadMeter::INTERVAL);
            meter.read()
        }
        (None, fixed) => fixed.unwrap_or_default(),
    };
    let load = SharedLoad::new(first);

    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no audio output device")?;
    let supported = device.default_output_config()?;
    let format = supported.sample_format();
    let config = supported.into();

    let stream = match format {
        SampleFormat::F32 => open::<f32>(&device, config, load.clone()),
        SampleFormat::I16 => open::<i16>(&device, config, load.clone()),
        SampleFormat::I32 => open::<i32>(&device, config, load.clone()),
        SampleFormat::U16 => open::<u16>(&device, config, load.clone()),
        other => return Err(format!("unsupported sample format {other}").into()),
    }?;
    stream.play()?;

    let start = Instant::now();
    loop {
        let wait = match options.duration {
            Some(duration) => match duration.checked_sub(start.elapsed()) {
                Some(left) => left.min(LoadMeter::INTERVAL),
                None => return Ok(()),
            },
            None => LoadMeter::INTERVAL,
        };
        std::thread::sleep(wait);
        if let Some(meter) = &mut meter
            && wait == LoadMeter::INTERVAL
        {
            load.set(meter.read());
        }
    }
}

/// Open an output stream that plays the synth on every channel.
fn open<T>(device: &Device, config: StreamConfig, load: SharedLoad) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels);
    let mut synth = Synth::new(config.sample_rate, fastrand::Rng::new());
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            synth.set_load(load.get());
            for frame in data.chunks_mut(channels) {
                frame.fill(T::from_sample(synth.next_sample()));
            }
        },
        |err| eprintln!("audio: {err}"),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Option<(Option<f64>, Option<f32>)> {
        let options = parse_args(args.split_whitespace().map(String::from))?;
        Some((
            options.duration.map(|d| d.as_secs_f64()),
            options.fixed_load,
        ))
    }

    #[test]
    fn arguments() {
        assert_eq!(parse(""), Some((None, None)));
        assert_eq!(parse("10"), Some((Some(10.0), None)));
        assert_eq!(parse("10 --load 50"), Some((Some(10.0), Some(0.5))));
        assert_eq!(parse("--load 100 5"), Some((Some(5.0), Some(1.0))));
        for bad in ["x", "-1", "1 2", "--load", "--load 101", "--load nan"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
