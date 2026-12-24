//! Beep Boop: 1960s-style computer sounds.
//!
//! Usage: `beepboop [SECONDS]`. Without a time, it plays until Ctrl-C.

mod synth;

use std::error::Error;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

use synth::Synth;

fn main() -> Result<(), Box<dyn Error>> {
    let duration = match std::env::args().nth(1) {
        Some(arg) => Some(
            arg.parse()
                .ok()
                .and_then(|secs| Duration::try_from_secs_f64(secs).ok())
                .ok_or("usage: beepboop [SECONDS]")?,
        ),
        None => None,
    };

    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no audio output device")?;
    let supported = device.default_output_config()?;
    let format = supported.sample_format();
    let config = supported.into();

    let stream = match format {
        SampleFormat::F32 => open::<f32>(&device, config),
        SampleFormat::I16 => open::<i16>(&device, config),
        SampleFormat::I32 => open::<i32>(&device, config),
        SampleFormat::U16 => open::<u16>(&device, config),
        other => return Err(format!("unsupported sample format {other}").into()),
    }?;
    stream.play()?;

    match duration {
        Some(duration) => std::thread::sleep(duration),
        None => loop {
            std::thread::park();
        },
    }
    Ok(())
}

/// Open an output stream that plays the synth on every channel.
fn open<T>(device: &Device, config: StreamConfig) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels);
    let mut synth = Synth::new(config.sample_rate, fastrand::Rng::new());
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            for frame in data.chunks_mut(channels) {
                frame.fill(T::from_sample(synth.next_sample()));
            }
        },
        |err| eprintln!("audio: {err}"),
        None,
    )
}
