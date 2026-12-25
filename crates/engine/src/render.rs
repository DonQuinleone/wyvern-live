use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::*, fence};
use std::time::{Duration, Instant};

use assert_no_alloc::assert_no_alloc;
use rtrb::{Consumer, Producer, PushError, RingBuffer};
use wyvern_live_show::{Change, Curve, DECLICK, Frame, Output, Param, Voice as Id};

use crate::ramp::amplitude;
use crate::voice::{Source, Voice};

pub const MAX_OUTPUTS: usize = 64;
pub const MAX_VOICES: usize = 256;
/// Changes waiting for their time.
pub const MAX_WAITING: usize = 4096;
pub const MAX_BATCHES: usize = 1024;
/// Frames mixed at once.
pub const CHUNK: usize = 256;

pub enum Command {
    Voice(Box<Voice>),
    Splice(Id, Box<Source>),
    At(Due),
    Patch(Box<Patch>),
}

pub struct Due {
    pub at: Frame,
    /// Keeps changes for the same frame in the order they were sent.
    pub order: u64,
    pub voice: Id,
    pub what: What,
}

pub enum What {
    Start,
    Fade(Frame, Curve, Vec<(Param, Change)>),
    Pause,
    Resume,
    Stop(Frame),
}

impl PartialEq for Due {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Due {}
impl PartialOrd for Due {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Due {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.at, self.order).cmp(&(other.at, other.order))
    }
}

/// How the named outputs reach the device.
pub struct Patch {
    outputs: usize,
    feeds: Vec<(usize, usize, f32)>,
}

impl Patch {
    pub fn new(outputs: &[Output]) -> Box<Self> {
        let feeds = outputs.iter().enumerate().flat_map(|(output, o)| {
            o.feeds
                .iter()
                .map(move |f| (output, usize::from(f.channel), amplitude(f.db) as f32))
        });
        Box::new(Self {
            outputs: outputs.len(),
            feeds: feeds.filter(|f| f.2 > 0.0).collect(),
        })
    }
}

/// What the audio thread has finished with, for another thread to free.
#[expect(dead_code, reason = "only ever dropped")]
pub enum Garbage {
    Voice(Box<Voice>),
    Source(Box<Source>),
    Changes(Vec<(Param, Change)>),
    Batch(Vec<Command>),
    Patch(Box<Patch>),
}

pub struct Bin(Producer<Garbage>);

impl Bin {
    pub fn new() -> (Self, Consumer<Garbage>) {
        let (into, from) = RingBuffer::new(4 * MAX_WAITING);
        (Self(into), from)
    }

    pub fn push(&mut self, garbage: Garbage) {
        // Better to lose the memory than to free it on the audio thread.
        if let Err(PushError::Full(garbage)) = self.0.push(garbage) {
            std::mem::forget(garbage);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub blocks: u64,
    /// Blocks that took longer to make than to play.
    pub missed: u64,
    /// Times a voice's sound had not come from the disk in time.
    pub underruns: u64,
    /// Dropouts the device itself reported.
    pub xruns: u64,
    pub slowest: Duration,
    /// From a block being asked for to its being heard, as the device reports it.
    pub latency: Duration,
}

/// What the audio thread tells everyone else.
pub struct Shared {
    epoch: Instant,
    pub clock: AtomicU64,
    /// Even when `heard_frame` and `heard_at` belong together.
    heard_version: AtomicU64,
    heard_frame: AtomicU64,
    heard_at: AtomicU64,
    pub blocks: AtomicU64,
    pub missed: AtomicU64,
    pub underruns: AtomicU64,
    pub xruns: AtomicU64,
    pub slowest: AtomicU64,
    pub latency: AtomicU64,
    pub waiting: AtomicUsize,
    meters: [AtomicU32; MAX_OUTPUTS],
}

impl Shared {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            epoch: Instant::now(),
            clock: AtomicU64::new(0),
            heard_version: AtomicU64::new(0),
            heard_frame: AtomicU64::new(0),
            heard_at: AtomicU64::new(0),
            blocks: AtomicU64::new(0),
            missed: AtomicU64::new(0),
            underruns: AtomicU64::new(0),
            xruns: AtomicU64::new(0),
            slowest: AtomicU64::new(0),
            latency: AtomicU64::new(0),
            waiting: AtomicUsize::new(0),
            meters: std::array::from_fn(|_| AtomicU32::new(0)),
        })
    }

    pub fn nanos(&self, at: Instant) -> u64 {
        at.saturating_duration_since(self.epoch).as_nanos() as u64
    }

    pub fn instant(&self, nanos: u64) -> Instant {
        self.epoch + Duration::from_nanos(nanos)
    }

    fn set_heard(&self, frame: Frame, at: u64) {
        let version = self.heard_version.load(Relaxed);
        self.heard_version.store(version + 1, Relaxed);
        fence(Release);
        self.heard_frame.store(frame, Relaxed);
        self.heard_at.store(at, Relaxed);
        self.heard_version.store(version + 2, Release);
    }

    pub fn heard(&self) -> (Frame, Instant) {
        loop {
            let version = self.heard_version.load(Acquire);
            let frame = self.heard_frame.load(Relaxed);
            let at = self.heard_at.load(Relaxed);
            fence(Acquire);
            if version.is_multiple_of(2) && self.heard_version.load(Relaxed) == version {
                return (frame, self.instant(at));
            }
            std::hint::spin_loop();
        }
    }

    /// The highest sample of each output since the last call.
    pub fn meters(&self, outputs: usize) -> Vec<f32> {
        self.meters[..outputs]
            .iter()
            .map(|m| f32::from_bits(m.swap(0, Relaxed)))
            .collect()
    }

    pub fn stats(&self) -> Stats {
        Stats {
            blocks: self.blocks.load(Relaxed),
            missed: self.missed.load(Relaxed),
            underruns: self.underruns.load(Relaxed),
            xruns: self.xruns.load(Relaxed),
            slowest: Duration::from_nanos(self.slowest.load(Relaxed)),
            latency: Duration::from_nanos(self.latency.load(Relaxed)),
        }
    }
}

/// The named outputs' sound before it goes to the device.
pub struct Tap<'a> {
    pub frame: Frame,
    pub frames: usize,
    buses: &'a [[f32; CHUNK]],
}

impl Tap<'_> {
    pub fn output(&self, index: usize) -> Option<&[f32]> {
        Some(&self.buses.get(index)?[..self.frames])
    }
}

/// Runs on the audio thread, so it must not allocate, lock or wait.
pub type TapFn = Box<dyn FnMut(Tap) + Send>;

pub struct Renderer {
    rate: u32,
    clock: Frame,
    inbox: Consumer<Vec<Command>>,
    bin: Bin,
    due: BinaryHeap<Reverse<Due>>,
    #[expect(clippy::vec_box, reason = "a voice is large, and leaves in its box")]
    voices: Vec<Box<Voice>>,
    buses: Vec<[f32; CHUNK]>,
    patch: Box<Patch>,
    /// The patch being faded out, and how far that has got.
    leaving: Option<(Box<Patch>, usize)>,
    next_patch: Option<Box<Patch>>,
    tap: Option<TapFn>,
    shared: Arc<Shared>,
}

impl Renderer {
    pub fn new(
        rate: u32,
        tap: Option<TapFn>,
        inbox: Consumer<Vec<Command>>,
        bin: Bin,
        shared: Arc<Shared>,
    ) -> Self {
        Self {
            rate,
            clock: 0,
            inbox,
            bin,
            due: BinaryHeap::with_capacity(MAX_WAITING),
            voices: Vec::with_capacity(MAX_VOICES),
            buses: vec![[0.0; CHUNK]; MAX_OUTPUTS],
            patch: Patch::new(&[]),
            leaving: None,
            next_patch: None,
            tap,
            shared,
        }
    }

    /// Makes the next block, whose first frame will be heard at `heard`, in nanoseconds of the
    /// shared clock.
    pub fn render(&mut self, out: &mut [f32], channels: usize, heard: u64) {
        let began = Instant::now();
        let frames = out.len() / channels;
        self.shared.set_heard(self.clock, heard);
        assert_no_alloc(|| self.fill(out, channels, frames));
        let shared = &self.shared;
        shared.clock.store(self.clock, Release);
        let took = began.elapsed().as_nanos() as u64;
        shared.blocks.fetch_add(1, Relaxed);
        shared.slowest.fetch_max(took, Relaxed);
        if took > frames as u64 * 1_000_000_000 / u64::from(self.rate) {
            shared.missed.fetch_add(1, Relaxed);
        }
    }

    fn fill(&mut self, out: &mut [f32], channels: usize, frames: usize) {
        out.fill(0.0);
        self.receive();
        let mut done = 0;
        while done < frames {
            while self.due.peek().is_some_and(|d| d.0.at <= self.clock) {
                let due = self.due.pop().unwrap().0;
                self.shared.waiting.fetch_sub(1, Relaxed);
                self.apply(due);
            }
            let next = self.due.peek().map_or(Frame::MAX, |d| d.0.at);
            let n = (frames - done)
                .min(CHUNK)
                .min((next - self.clock).try_into().unwrap_or(usize::MAX));
            self.mix(n);
            self.send_out(&mut out[done * channels..][..n * channels], channels, n);
            self.clock += n as Frame;
            done += n;
        }
    }

    fn receive(&mut self) {
        while let Ok(mut batch) = self.inbox.pop() {
            for command in batch.drain(..) {
                match command {
                    Command::Voice(voice) => self.voices.push(voice),
                    Command::At(due) => self.due.push(Reverse(due)),
                    Command::Splice(id, source) => {
                        match self.voices.iter_mut().find(|v| v.id == id) {
                            Some(voice) => voice.splice(source, &mut self.bin),
                            None => self.bin.push(Garbage::Source(source)),
                        }
                    }
                    Command::Patch(patch) => {
                        if let Some(old) = self.next_patch.replace(patch) {
                            self.bin.push(Garbage::Patch(old));
                        }
                    }
                }
            }
            self.bin.push(Garbage::Batch(batch));
        }
    }

    fn apply(&mut self, due: Due) {
        let index = self.voices.iter().position(|v| v.id == due.voice);
        match (index.map(|i| (i, &mut self.voices[i])), due.what) {
            (Some((_, voice)), What::Start) => voice.started = true,
            (Some((_, voice)), What::Fade(frames, curve, to)) => {
                voice.fade(frames, curve, &to);
                self.bin.push(Garbage::Changes(to));
            }
            (Some((_, voice)), What::Pause) => voice.pause(),
            (Some((_, voice)), What::Resume) => voice.resume(),
            (Some((_, voice)), What::Stop(fade)) if voice.started => voice.stop(fade),
            (Some((index, _)), What::Stop(_)) => {
                let voice = self.voices.remove(index);
                self.bin.push(Garbage::Voice(voice));
            }
            (None, What::Fade(_, _, to)) => self.bin.push(Garbage::Changes(to)),
            (None, _) => {}
        }
    }

    fn mix(&mut self, frames: usize) {
        if self.leaving.is_none()
            && let Some(next) = self.next_patch.take()
        {
            let old = std::mem::replace(&mut self.patch, next);
            // Nothing could be heard before the first patch, so it needs no fade.
            let gone = if old.outputs == 0 {
                DECLICK as usize
            } else {
                0
            };
            self.leaving = Some((old, gone));
        }
        let outputs = match &self.leaving {
            Some((old, _)) => old.outputs.max(self.patch.outputs),
            None => self.patch.outputs,
        };
        let buses = &mut self.buses[..outputs];
        for bus in buses.iter_mut() {
            bus[..frames].fill(0.0);
        }
        let mut index = 0;
        // Kept in order, so that the sum does not depend on the size of the blocks.
        while index < self.voices.len() {
            let voice = &mut self.voices[index];
            if voice.started {
                let (more, missing) = voice.mix(buses, frames, &mut self.bin);
                if missing > 0 {
                    self.shared.underruns.fetch_add(1, Relaxed);
                }
                if !more {
                    let voice = self.voices.remove(index);
                    self.bin.push(Garbage::Voice(voice));
                    continue;
                }
            }
            index += 1;
        }
        for (meter, bus) in self.shared.meters.iter().zip(buses.iter()) {
            let peak = bus[..frames].iter().fold(0f32, |p, s| p.max(s.abs()));
            // Positive floats sort as their bits do.
            meter.fetch_max(peak.to_bits(), Relaxed);
        }
        if let Some(tap) = &mut self.tap {
            tap(Tap {
                frame: self.clock,
                frames,
                buses,
            });
        }
    }

    fn send_out(&mut self, out: &mut [f32], channels: usize, frames: usize) {
        let (buses, over) = (&self.buses, DECLICK as f32);
        let mut feed = |patch: &Patch, from: f32, slope: f32| {
            for &(output, channel, gain) in patch.feeds.iter().filter(|f| f.1 < channels) {
                let bus = &buses[output][..frames];
                let out = out[channel..].iter_mut().step_by(channels);
                for (i, (out, s)) in out.zip(bus).enumerate() {
                    *out += s * gain * (from + slope * i as f32).clamp(0.0, 1.0);
                }
            }
        };
        let Some((old, gone)) = &mut self.leaving else {
            return feed(&self.patch, 1.0, 0.0);
        };
        let in_already = *gone as f32 / over;
        feed(&self.patch, in_already, 1.0 / over);
        feed(old, 1.0 - in_already, -1.0 / over);
        *gone += frames;
        if *gone >= DECLICK as usize
            && let Some((old, _)) = self.leaving.take()
        {
            self.bin.push(Garbage::Patch(old));
        }
    }
}
