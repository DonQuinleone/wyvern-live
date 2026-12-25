//! The edit list of an MP4 or MOV track. Without it, AAC plays late by the encoder's own delay,
//! which is enough to put sound visibly out of step with a picture.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const LARGEST: u64 = 256 << 20;

/// A length of time as a count of ticks and the ticks in a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Time {
    ticks: u64,
    per_second: u32,
}

impl Time {
    pub fn seconds(self) -> f64 {
        self.ticks as f64 / f64::from(self.per_second.max(1))
    }

    pub fn frames(self, rate: u32) -> u64 {
        let per_second = u128::from(self.per_second.max(1));
        ((u128::from(self.ticks) * u128::from(rate) + per_second / 2) / per_second) as u64
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Edit {
    /// Silence before the track begins.
    pub lead: Time,
    /// How far into the track it begins.
    pub skip: Time,
    pub length: Option<Time>,
}

impl Edit {
    pub fn read(path: &Path, track: u32) -> Option<Self> {
        // Its own handle, as a clone would share its place with whatever is decoding.
        let mut file = File::open(path).ok()?;
        let moov = top_level(&mut file, b"moov")?;
        let movie = timescale(child(&moov, b"mvhd")?)?;
        let track = boxes(&moov).find_map(|(kind, body)| {
            (kind == b"trak" && track_id(child(body, b"tkhd")?)? == track).then_some(body)
        })?;
        let media = timescale(child(child(track, b"mdia")?, b"mdhd")?)?;
        let list = child(child(track, b"edts")?, b"elst")?;

        let wide = *list.first()? == 1;
        let entries = list.get(8..)?.chunks_exact(if wide { 20 } else { 12 });
        let mut edit = Self::default();
        let mut played = 0;
        for entry in entries.map(|e| match wide {
            true => (u64_at(e, 0), u64_at(e, 8).map(|t| t as i64)),
            false => (
                u32_at(e, 0).map(u64::from),
                u32_at(e, 4).map(|t| i64::from(t as i32)),
            ),
        }) {
            let (duration, start) = (entry.0?, entry.1?);
            if start < 0 {
                if played == 0 {
                    edit.lead.ticks += duration;
                    edit.lead.per_second = movie;
                }
                continue;
            }
            played += 1;
            if played == 1 {
                edit.skip = Time {
                    ticks: start as u64,
                    per_second: media,
                };
                edit.length = (duration > 0).then_some(Time {
                    ticks: duration,
                    per_second: movie,
                });
            } else {
                // Tracks cut into several pieces play whole from the first piece on.
                edit.length = None;
            }
        }
        Some(edit)
    }
}

fn top_level(file: &mut File, wanted: &[u8; 4]) -> Option<Vec<u8>> {
    let end = file.metadata().ok()?.len();
    let mut at = 0;
    while at + 8 <= end {
        file.seek(SeekFrom::Start(at)).ok()?;
        let mut head = [0; 16];
        file.read_exact(&mut head[..8]).ok()?;
        let (size, start) = match u32_at(&head, 0)? {
            0 => (end - at, 8),
            1 => {
                file.read_exact(&mut head[8..]).ok()?;
                (u64_at(&head, 8)?, 16)
            }
            n => (n.into(), 8),
        };
        if size < start || size > end - at {
            return None;
        }
        if &head[4..8] == wanted {
            if size > LARGEST {
                return None;
            }
            let mut body = vec![0; (size - start) as usize];
            file.read_exact(&mut body).ok()?;
            return Some(body);
        }
        at += size;
    }
    None
}

fn boxes(mut data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let size = u32_at(data, 0)? as usize;
        if size < 8 || size > data.len() {
            return None;
        }
        let (this, rest) = data.split_at(size);
        data = rest;
        Some((&this[4..8], &this[8..]))
    })
}

fn child<'a>(data: &'a [u8], wanted: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(data)
        .find(|(kind, _)| kind == wanted)
        .map(|(_, body)| body)
}

/// Of an `mvhd` or `mdhd`, which begin alike.
fn timescale(body: &[u8]) -> Option<u32> {
    u32_at(body, if *body.first()? == 1 { 20 } else { 12 })
}

fn track_id(tkhd: &[u8]) -> Option<u32> {
    u32_at(tkhd, if *tkhd.first()? == 1 { 20 } else { 12 })
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(data: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(data.get(at..at + 8)?.try_into().ok()?))
}
