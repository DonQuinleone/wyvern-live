use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rtrb::{Consumer, Producer};
use wyvern_live_show::{Frame, Segment, Voice as Id};

use crate::media::Clip;
use crate::render::Garbage;

/// Frames read at once.
pub const READ: usize = 8192;

pub type Playing = Arc<Mutex<HashMap<Id, Arc<Clip>>>>;

/// A place in a plan.
pub struct Cursor {
    plan: Vec<Segment>,
    index: usize,
    pass: u32,
    offset: Frame,
}

impl Cursor {
    pub fn new(mut plan: Vec<Segment>) -> Self {
        plan.retain(|s| s.to > s.from && s.times != Some(0));
        Self {
            plan,
            index: 0,
            pass: 0,
            offset: 0,
        }
    }

    /// The whole plan's length, or `Frame::MAX` for ever.
    pub fn length(&self) -> Frame {
        self.plan.iter().fold(0, |sum: Frame, s| {
            let times = s.times.map_or(Frame::MAX, Frame::from);
            sum.saturating_add((s.to - s.from).saturating_mul(times))
        })
    }

    pub fn finished(&self) -> bool {
        self.index == self.plan.len()
    }

    /// The next stretch of the file, no longer than `most` frames.
    fn next(&mut self, most: usize) -> Option<(Frame, usize)> {
        let segment = self.plan.get(self.index)?;
        let from = segment.from + self.offset;
        let n = (segment.to - from).min(most as Frame);
        self.offset += n;
        if from + n == segment.to {
            self.offset = 0;
            if let Some(times) = segment.times {
                self.pass += 1;
                if self.pass == times {
                    self.pass = 0;
                    self.index += 1;
                }
            }
        }
        Some((from, n as usize))
    }

    /// Fills `out` with what comes next, and returns how many frames there were. `read` gets
    /// each stretch from the file.
    pub fn fill(
        &mut self,
        out: &mut [f32],
        channels: usize,
        mut read: impl FnMut(Frame, &mut [f32]) -> std::io::Result<()>,
    ) -> std::io::Result<usize> {
        let mut done = 0;
        while done < out.len()
            && let Some((from, n)) = self.next((out.len() - done) / channels)
        {
            read(from, &mut out[done..][..n * channels])?;
            done += n * channels;
        }
        Ok(done / channels)
    }
}

/// A voice's ring and where its sound comes from.
pub struct Stream {
    pub clip: Arc<Clip>,
    pub cursor: Cursor,
    pub ring: Producer<f32>,
}

/// Keeps the rings full, and frees what the audio thread has finished with.
pub struct Disk {
    fresh: Receiver<Stream>,
    bin: Consumer<Garbage>,
    playing: Playing,
    streams: Vec<Stream>,
    buffer: Vec<f32>,
}

impl Disk {
    pub fn new(fresh: Receiver<Stream>, bin: Consumer<Garbage>, playing: Playing) -> Self {
        Self {
            fresh,
            bin,
            playing,
            streams: Vec::new(),
            buffer: Vec::new(),
        }
    }

    pub fn run(mut self) {
        loop {
            self.pump();
            match self.fresh.recv_timeout(Duration::from_millis(10)) {
                Ok(stream) => self.streams.push(stream),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    pub fn pump(&mut self) {
        while let Ok(garbage) = self.bin.pop() {
            if let Garbage::Voice(voice) = &garbage {
                let mut playing = self.playing.lock().unwrap_or_else(PoisonError::into_inner);
                playing.remove(&voice.id);
            }
        }
        self.streams.retain(|s| !s.ring.is_abandoned());
        loop {
            self.streams.extend(self.fresh.try_iter());
            // The emptiest first, as it will run out first.
            let room = |s: &Stream| s.ring.slots() / s.clip.channels;
            let Some((index, room)) = self
                .streams
                .iter()
                .map(room)
                .enumerate()
                .max_by_key(|&(_, room)| room)
            else {
                return;
            };
            if room < READ {
                return;
            }
            let stream = &mut self.streams[index];
            let channels = stream.clip.channels;
            self.buffer.resize(READ * channels, 0.0);
            let clip = &stream.clip;
            let read = stream
                .cursor
                .fill(&mut self.buffer, channels, |from, out| {
                    // The voice stays in time, silent, while its file cannot be read.
                    if clip.read(from, out).is_err() {
                        out.fill(0.0);
                    }
                    Ok(())
                })
                .unwrap_or(0);
            let _ = stream
                .ring
                .push_entire_slice(&self.buffer[..read * channels]);
            if stream.cursor.finished() {
                self.streams.swap_remove(index);
            }
        }
    }
}
