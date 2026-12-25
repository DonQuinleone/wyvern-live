use std::path::Path;
use std::sync::atomic::Ordering::Acquire;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::Result;
use wyvern_live_show::{Frame, Output, Sound, Voice as Id};

use crate::control::{self, Control};
use crate::driver::{self, Driver, Event, OpenOptions, Stage, Status};
use crate::media::Media;
use crate::render::{Shared, Stats};

/// The rate until there is a device to ask.
const USUAL_RATE: u32 = 48_000;

pub struct Engine {
    rate: u32,
    // Taken when the engine closes, which tells the disk thread to finish.
    control: Mutex<Option<Control>>,
    outputs: Mutex<usize>,
    shared: Arc<Shared>,
    stage: Arc<Stage>,
    status: Arc<Mutex<Status>>,
    events: Sender<Event>,
    threads: Vec<JoinHandle<()>>,
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Engine {
    /// Always opens. Without the device it keeps time in silence until the device appears, and
    /// `status` says so.
    pub fn open(options: OpenOptions) -> Result<Self> {
        let OpenOptions {
            device,
            buffer,
            driver,
            tap,
        } = options;
        let rate = match driver {
            Driver::Null => USUAL_RATE,
            Driver::Device => driver::device_rate(device.as_deref()).unwrap_or(USUAL_RATE),
        };
        let shared = Shared::new();
        let (control, disk, renderer) = control::build(rate, tap, shared.clone());
        let stage = Stage::new(renderer, shared.clone(), rate);
        let (events, received) = channel();
        let mut engine = Self {
            rate,
            control: Mutex::new(Some(control)),
            outputs: Mutex::new(0),
            shared,
            stage: stage.clone(),
            status: Arc::default(),
            events: events.clone(),
            threads: Vec::new(),
        };
        engine.spawn("wyvern-disk", move || disk.run())?;
        let timer = stage.clone();
        engine.spawn("wyvern-timer", move || timer.keep_time(buffer))?;
        if driver == Driver::Device {
            let status = engine.status.clone();
            let (opened, wait) = channel();
            engine.spawn("wyvern-device", move || {
                driver::supervise(stage, device, buffer, (events, received), status, opened);
            })?;
            let _ = wait.recv_timeout(Duration::from_secs(5));
        }
        Ok(engine)
    }

    fn spawn(&mut self, name: &str, work: impl FnOnce() + Send + 'static) -> Result<()> {
        let thread = thread::Builder::new().name(name.into()).spawn(work)?;
        self.threads.push(thread);
        Ok(())
    }

    fn control<T>(&self, work: impl FnOnce(&mut Control) -> T) -> T {
        work(lock(&self.control).as_mut().expect("taken only by drop"))
    }

    /// Frames a second. Files must be prepared at this rate.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Makes a prepared file ready for `Sound::Start` to name.
    pub fn load(&self, path: &Path, media: Media) -> Result<()> {
        self.control(|c| c.load(path, media))
    }

    pub fn unload(&self, path: &Path) {
        self.control(|c| c.unload(path));
    }

    /// Keeps the sound at these places of a loaded file in memory, instead of any before, so
    /// that starting there does not wait for the disk.
    pub fn prime(&self, path: &Path, positions: &[Frame]) -> Result<()> {
        let (media, old) = self.control(|c| c.file(path))?;
        let heads = control::read_heads(&media, &old, positions)?;
        self.control(|c| c.set_heads(path, &media, heads));
        Ok(())
    }

    /// Everything that can be sent happens together. Returns what could not be sent, and why.
    pub fn send(&self, batch: Vec<(Id, Sound)>) -> Vec<(Id, anyhow::Error)> {
        self.control(|c| c.send(batch))
    }

    /// There are none until this is called.
    pub fn set_outputs(&self, outputs: &[Output]) -> Result<()> {
        self.control(|c| c.set_outputs(outputs))?;
        *lock(&self.outputs) = outputs.len();
        Ok(())
    }

    /// The next frame to be rendered.
    pub fn clock(&self) -> Frame {
        self.shared.clock.load(Acquire)
    }

    /// A recent frame and when it is expected to be heard. Others follow at `rate`.
    pub fn clock_at(&self) -> (Frame, Instant) {
        self.shared.heard()
    }

    /// The highest sample of each named output since the last call.
    pub fn meters(&self) -> Vec<f32> {
        self.shared.meters(*lock(&self.outputs))
    }

    pub fn stats(&self) -> Stats {
        self.shared.stats()
    }

    pub fn status(&self) -> Status {
        lock(&self.status).clone()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.events.send(Event::Close);
        self.stage.close();
        lock(&self.control).take();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs an audio device"]
    fn comes_back_to_a_lost_device_without_losing_time() {
        let engine = Engine::open(OpenOptions::default()).unwrap();
        thread::sleep(Duration::from_millis(500));
        assert!(engine.status().device.is_some(), "{:?}", engine.status());
        let (from, began) = (engine.clock(), Instant::now());
        engine
            .events
            .send(Event::Lost(1, "pulled out".into()))
            .unwrap();
        let mut last = from;
        while began.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(5));
            let clock = engine.clock();
            assert!(clock >= last);
            last = clock;
        }
        let due = began.elapsed().as_secs_f64() * f64::from(engine.rate());
        let behind = (due - (last - from) as f64) / f64::from(engine.rate());
        println!("{:?}, {:.1} ms behind", engine.status(), behind * 1e3);
        assert!(behind.abs() < 0.05);
        assert!(engine.status().device.is_some());
        let (frame, heard) = engine.clock_at();
        let ahead = heard.saturating_duration_since(Instant::now());
        assert!(frame <= engine.clock() && ahead < Duration::from_millis(100));
    }
}
