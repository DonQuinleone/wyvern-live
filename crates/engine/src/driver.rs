//! Calls the renderer in time: the device when there is one, and a timer when there is not.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig, SupportedBufferSize,
};

use crate::render::{Renderer, Shared, TapFn};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    /// Stays the same between runs, so it can be saved in a show.
    pub id: String,
    pub name: String,
    pub channels: u16,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Driver {
    #[default]
    Device,
    /// Keeps time but plays to nobody.
    Null,
}

pub struct OpenOptions {
    /// The system's choice, when there is none.
    pub device: Option<String>,
    pub buffer: u32,
    pub driver: Driver,
    pub tap: Option<TapFn>,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            device: None,
            buffer: 256,
            driver: Driver::Device,
            tap: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// The device being played through. Without one the show runs on in silence.
    pub device: Option<String>,
    pub problem: Option<String>,
}

pub fn devices() -> Vec<DeviceInfo> {
    let host = cpal::default_host();
    let default = host.default_output_device().and_then(|d| d.id().ok());
    let Ok(all) = host.output_devices() else {
        return Vec::new();
    };
    all.filter_map(|device| {
        let id = device.id().ok()?;
        Some(DeviceInfo {
            name: device.to_string(),
            channels: format(&device).ok()?.0,
            default: Some(&id) == default.as_ref(),
            id: id.to_string(),
        })
    })
    .collect()
}

fn find(id: Option<&str>) -> Result<cpal::Device> {
    let host = cpal::default_host();
    match id {
        None => host
            .default_output_device()
            .context("there is no audio device"),
        Some(id) => host
            .output_devices()?
            .find(|d| d.id().is_ok_and(|i| i.to_string() == id))
            .context("the audio device is not connected"),
    }
}

/// All the device's channels, its own rate, and its kind of sample.
fn format(device: &cpal::Device) -> Result<(u16, u32, SampleFormat, SupportedBufferSize)> {
    let own = device.default_output_config()?;
    let mut channels = own.channels();
    // ALSA's software devices claim any number of channels, so only hardware is believed.
    let believed = cfg!(target_os = "macos")
        || device
            .id()
            .is_ok_and(|id| id.id().starts_with("hw:") || id.id().starts_with("plughw:"));
    if believed {
        for config in device.supported_output_configs()? {
            let rates = config.min_sample_rate()..=config.max_sample_rate();
            if config.sample_format() == own.sample_format() && rates.contains(&own.sample_rate()) {
                channels = channels.max(config.channels());
            }
        }
    }
    let buffer = own.buffer_size();
    Ok((channels, own.sample_rate(), own.sample_format(), *buffer))
}

pub fn device_rate(id: Option<&str>) -> Result<u32> {
    Ok(format(&find(id)?)?.1)
}

/// The renderer, and who may call it. The audio callback only ever tries the lock, and the
/// timer only takes it once the callback has gone quiet.
pub struct Stage {
    renderer: Mutex<Renderer>,
    shared: Arc<Shared>,
    rate: u32,
    /// The stream allowed to play. Any older one that is still being called stays silent.
    current: AtomicU64,
    /// Whether that stream has started asking for sound.
    playing: AtomicBool,
    /// When the next block is due, in nanoseconds of the shared clock.
    due: AtomicU64,
    closing: AtomicBool,
}

impl Stage {
    pub fn new(renderer: Renderer, shared: Arc<Shared>, rate: u32) -> Arc<Self> {
        Arc::new(Self {
            renderer: Mutex::new(renderer),
            due: AtomicU64::new(shared.nanos(Instant::now())),
            shared,
            rate,
            current: AtomicU64::new(0),
            playing: AtomicBool::new(false),
            closing: AtomicBool::new(false),
        })
    }

    fn length(&self, frames: usize) -> u64 {
        frames as u64 * 1_000_000_000 / u64::from(self.rate)
    }

    pub fn close(&self) {
        self.closing.store(true, Release);
    }

    /// A stream wants its next block. Does nothing, leaving silence, if it is not its turn.
    fn asked(&self, stream: u64, frames: usize, render: impl FnOnce(&mut Renderer, u64)) {
        let mut renderer = match self.renderer.try_lock() {
            Ok(renderer) => renderer,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        if self.current.load(Acquire) != stream {
            return;
        }
        self.playing.store(true, Release);
        let now = self.shared.nanos(Instant::now());
        render(&mut renderer, now);
        self.due.store(now + self.length(frames), Release);
    }

    /// Stands in for the device whenever it is not asking for sound.
    pub fn keep_time(&self, buffer: u32) {
        let buffer = buffer.max(1) as usize;
        let block = self.length(buffer);
        let patience = (4 * block).max(100_000_000);
        let mut out = vec![0.0; buffer * 2];
        while !self.closing.load(Acquire) {
            let now = self.shared.nanos(Instant::now());
            let due = self.due.load(Acquire);
            if self.playing.load(Acquire) {
                if now < due + patience {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                self.playing.store(false, Release);
            }
            if now < due {
                std::thread::sleep(Duration::from_nanos(due - now));
                continue;
            }
            let mut renderer = self.renderer.lock().unwrap_or_else(PoisonError::into_inner);
            if !self.playing.load(Acquire) {
                let due = self.due.load(Acquire);
                renderer.render(&mut out, 2, due + block);
                self.due.store(due + block, Release);
            }
        }
    }
}

/// Wireless devices can take seconds to begin.
const SLOWEST_START: Duration = Duration::from_secs(5);

pub enum Event {
    Lost(u64, String),
    Problem(String),
    Close,
}

/// Keeps a stream open on the wanted device, for as long as there is such a device.
pub fn supervise(
    stage: Arc<Stage>,
    wanted: Option<String>,
    buffer: u32,
    events: (Sender<Event>, Receiver<Event>),
    status: Arc<Mutex<Status>>,
    opened: Sender<()>,
) {
    let (to_us, events) = events;
    let mut stream: Option<(cpal::Stream, String, Instant)> = None;
    let mut number = 0;
    let set = |device: Option<String>, problem: Option<String>| {
        *status.lock().unwrap_or_else(PoisonError::into_inner) = Status { device, problem };
    };
    loop {
        if stream.is_none() {
            number += 1;
            stage.current.store(number, Release);
            match open(&stage, number, wanted.as_deref(), buffer, to_us.clone()) {
                Ok((new, name)) => {
                    set(Some(name.clone()), None);
                    stream = Some((new, name, Instant::now()));
                }
                Err(e) => set(None, Some(format!("{e:#}"))),
            }
            let _ = opened.send(());
        }
        let lost = match events.recv_timeout(Duration::from_secs(1)) {
            Ok(Event::Lost(which, why)) => (which == number).then_some(why),
            Ok(Event::Problem(what)) => {
                set(stream.as_ref().map(|s| s.1.clone()), Some(what));
                None
            }
            Ok(Event::Close) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => match &stream {
                Some((_, name, _)) if stage.playing.load(Acquire) => {
                    // Whatever the device complained of has passed.
                    set(Some(name.clone()), None);
                    None
                }
                Some((.., opened)) if opened.elapsed() > SLOWEST_START => {
                    Some("the audio device has stopped".into())
                }
                _ => None,
            },
        };
        if let Some(why) = lost.filter(|_| stream.is_some()) {
            stage.current.store(0, Release);
            stage.playing.store(false, Release);
            stream = None;
            set(None, Some(why));
        }
    }
}

fn open(
    stage: &Arc<Stage>,
    number: u64,
    wanted: Option<&str>,
    buffer: u32,
    events: Sender<Event>,
) -> Result<(cpal::Stream, String)> {
    let device = find(wanted)?;
    let (channels, _, sample, sizes) = format(&device)?;
    let buffer = match sizes {
        SupportedBufferSize::Range { min, max } => buffer.clamp(min, max.max(min)),
        SupportedBufferSize::Unknown => buffer,
    };
    let config = StreamConfig {
        channels,
        // A device that comes back at another rate is asked to go back to ours, which every
        // file has been converted to.
        sample_rate: stage.rate,
        buffer_size: BufferSize::Fixed(buffer),
    };
    let start = match sample {
        SampleFormat::F32 => stream::<f32>,
        SampleFormat::F64 => stream::<f64>,
        SampleFormat::I8 => stream::<i8>,
        SampleFormat::I16 => stream::<i16>,
        SampleFormat::I24 => stream::<cpal::I24>,
        SampleFormat::I32 => stream::<i32>,
        SampleFormat::U8 => stream::<u8>,
        SampleFormat::U16 => stream::<u16>,
        SampleFormat::U32 => stream::<u32>,
        other => bail!("the audio device wants samples as {other}, which is not supported"),
    };
    let stream = start(&device, config, stage.clone(), number, events)?;
    stream.play()?;
    Ok((stream, device.to_string()))
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    stage: Arc<Stage>,
    number: u64,
    events: Sender<Event>,
) -> Result<cpal::Stream> {
    const MOST: usize = 4096;
    let channels = usize::from(config.channels);
    let mut block = vec![0.0f32; MOST * channels];
    // The device's clock and ours tick alike. The callback comes a little late, by an amount
    // that varies, so the smallest difference seen is nearest the truth.
    let mut offset = i128::MAX;
    let shared = stage.shared.clone();
    let on_error = move |e: cpal::Error| match e.kind() {
        ErrorKind::Xrun => {
            shared.xruns.fetch_add(1, Relaxed);
        }
        ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated | ErrorKind::DeviceChanged => {
            let _ = events.send(Event::Lost(number, e.to_string()));
        }
        _ => {
            let _ = events.send(Event::Problem(e.to_string()));
        }
    };
    let on_block = move |out: &mut [T], info: &cpal::OutputCallbackInfo| {
        let frames = out.len() / channels;
        stage.asked(number, frames, |renderer, now| {
            let time = info.timestamp();
            let latency = time.playback.duration_since(time.callback).as_nanos() as u64;
            stage.shared.latency.store(latency, Relaxed);
            let called = time.callback.as_nanos() as i128;
            offset = offset.min(i128::from(now) - called);
            let mut heard = (called + offset) as u64 + latency;
            for part in out.chunks_mut(MOST * channels) {
                let block = &mut block[..part.len()];
                renderer.render(block, channels, heard);
                for (to, from) in part.iter_mut().zip(block.iter()) {
                    *to = T::from_sample(*from);
                }
                heard += stage.length(part.len() / channels);
            }
        });
    };
    Ok(device.build_output_stream(config, on_block, on_error, None)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two devices, one after the other, each of which simply stops being called.
    #[test]
    fn the_clock_keeps_time_as_devices_come_and_go() {
        const RATE: u32 = 48_000;
        let shared = Shared::new();
        let (_control, _disk, renderer) = crate::control::build(RATE, None, shared.clone());
        let stage = Stage::new(renderer, shared.clone(), RATE);
        let timer = stage.clone();
        let timer = std::thread::spawn(move || timer.keep_time(128));
        let began = Instant::now();
        let behind = || {
            let due = began.elapsed().as_secs_f64() * f64::from(RATE);
            (due - shared.clock.load(Acquire) as f64) / f64::from(RATE)
        };
        for stream in [1, 2] {
            stage.current.store(stream, Release);
            let mut next = Instant::now();
            for _ in 0..40 {
                stage.asked(stream, 480, |renderer, now| {
                    renderer.render(&mut [0.0; 960], 2, now);
                });
                // The one before is still being called, and must not count.
                stage.asked(stream - 1, 480, |_, _| panic!("not its turn"));
                next += Duration::from_millis(10);
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
            assert!(stage.playing.load(Acquire));
            std::thread::sleep(Duration::from_millis(300));
            assert!(!stage.playing.load(Acquire));
            assert!(behind().abs() < 0.05, "{} s behind", behind());
        }
        stage.close();
        timer.join().unwrap();
    }
}
