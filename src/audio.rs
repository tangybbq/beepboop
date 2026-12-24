//! Plays the synth on the default audio device.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

use crate::synth::{QUIET_LOAD, Synth};

/// A number shared with the audio thread, which must never wait on a lock.
pub struct Shared(AtomicU32);

impl Shared {
    fn new(value: f32) -> Self {
        Shared(AtomicU32::new(value.to_bits()))
    }

    pub fn set(&self, value: f32) {
        self.0.store(value.to_bits(), Ordering::Relaxed);
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// What the rest of the program can change while the sound plays. All run
/// from 0 to 1.
pub struct Controls {
    pub load: Shared,
    pub quiet_load: Shared,
    pub volume: Shared,
}

impl Controls {
    pub const DEFAULT_VOLUME: f32 = 0.5;

    pub fn new(load: f32) -> Arc<Self> {
        Arc::new(Controls {
            load: Shared::new(load),
            quiet_load: Shared::new(QUIET_LOAD),
            volume: Shared::new(Self::DEFAULT_VOLUME),
        })
    }
}

/// Start playing. The sound stops when the returned stream is dropped.
pub fn play(controls: Arc<Controls>) -> Result<Stream, Box<dyn Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no audio output device")?;
    let supported = device.default_output_config()?;
    let format = supported.sample_format();
    let config = supported.into();

    let stream = match format {
        SampleFormat::F32 => open::<f32>(&device, config, controls),
        SampleFormat::I16 => open::<i16>(&device, config, controls),
        SampleFormat::I32 => open::<i32>(&device, config, controls),
        SampleFormat::U16 => open::<u16>(&device, config, controls),
        other => return Err(format!("unsupported sample format {other}").into()),
    }?;
    stream.play()?;
    Ok(stream)
}

/// Open an output stream that plays the synth on every channel.
fn open<T>(
    device: &Device,
    config: StreamConfig,
    controls: Arc<Controls>,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels);
    let mut synth = Synth::new(config.sample_rate, fastrand::Rng::new());
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            synth.set_load(controls.load.get());
            synth.set_quiet_load(controls.quiet_load.get());
            synth.set_volume(controls.volume.get());
            for frame in data.chunks_mut(channels) {
                frame.fill(T::from_sample(synth.next_sample()));
            }
        },
        |err| eprintln!("audio: {err}"),
        None,
    )
}
