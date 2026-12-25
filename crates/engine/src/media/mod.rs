//! Turns any sound file into raw samples at the engine's rate, kept in a cache folder.

mod decode;
mod edit;

use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow};

pub use decode::{Probe, probe};

/// Changing how files are converted needs a new number, so that old ones are not reused.
const VERSION: u32 = 1;
const MAGIC: &[u8; 4] = b"WYVL";
const TRAILER: usize = 16;

/// A converted file: interleaved little-endian `f32`, ready to be read from anywhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    pub frames: u64,
    pub channels: u16,
    pub rate: u32,
    pub(crate) file: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("the file has no audio track")]
    NoAudio,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// Converts the file unless an up-to-date conversion is already in `cache`.
pub fn prepare(path: &Path, rate: u32, cache: &Path) -> Result<Media, MediaError> {
    let about = fs::metadata(path).with_context(|| path.display().to_string())?;
    let mut key = blake3::Hasher::new();
    let full = std::path::absolute(path).context("finding the file")?;
    key.update(full.as_os_str().as_encoded_bytes());
    for number in [
        VERSION.into(),
        rate.into(),
        about.size() as i64,
        about.mtime(),
        about.mtime_nsec(),
    ] {
        key.update(&number.to_le_bytes());
    }
    let file = cache.join(format!("{}.f32", key.finalize().to_hex()));
    if let Some(media) = existing(&file, rate) {
        return Ok(media);
    }

    fs::create_dir_all(cache).context("creating the cache folder")?;
    let new = tempfile::NamedTempFile::new_in(cache).context("writing to the cache folder")?;
    let mut out = BufWriter::with_capacity(1 << 20, new);
    let (channels, frames) = decode::decode(path, rate, &mut out)?;
    let save = || -> anyhow::Result<()> {
        out.write_all(MAGIC)?;
        out.write_all(&u32::from(channels).to_le_bytes())?;
        out.write_all(&frames.to_le_bytes())?;
        let new = out.into_inner().map_err(|e| anyhow!(e.to_string()))?;
        new.as_file().sync_all()?;
        new.persist(&file)?;
        Ok(())
    };
    save().context("writing to the cache folder")?;
    Ok(Media {
        frames,
        channels,
        rate,
        file,
    })
}

fn existing(path: &Path, rate: u32) -> Option<Media> {
    let mut file = File::open(path).ok()?;
    let mut end = [0; TRAILER];
    let samples = file.seek(SeekFrom::End(-(TRAILER as i64))).ok()?;
    file.read_exact(&mut end).ok()?;
    let channels = u32::from_le_bytes(end[4..8].try_into().unwrap());
    let frames = u64::from_le_bytes(end[8..].try_into().unwrap());
    let whole = &end[..4] == MAGIC && samples == frames * u64::from(channels) * 4;
    whole.then(|| Media {
        frames,
        channels: channels as u16,
        rate,
        file: path.into(),
    })
}

/// The lowest and highest sample of any channel in each of `buckets` equal parts of the file.
pub fn peaks(media: &Media, buckets: usize) -> std::io::Result<Vec<(f32, f32)>> {
    let clip = Clip::open(media)?;
    let mut buffer = vec![0f32; 16_384 * clip.channels];
    let edge = |bucket: usize| (u128::from(media.frames) * bucket as u128 / buckets as u128) as u64;
    (0..buckets)
        .map(|bucket| {
            let (mut at, to) = (edge(bucket), edge(bucket + 1));
            let (mut low, mut high) = (0f32, 0f32);
            while at < to {
                let n = (to - at).min(16_384) as usize;
                let part = &mut buffer[..n * clip.channels];
                clip.read(at, part)?;
                for &s in part.iter() {
                    low = low.min(s);
                    high = high.max(s);
                }
                at += n as u64;
            }
            Ok((low, high))
        })
        .collect()
}

/// Converted samples open for reading.
pub(crate) struct Clip {
    file: File,
    frames: u64,
    pub channels: usize,
}

impl Clip {
    pub fn open(media: &Media) -> std::io::Result<Self> {
        Ok(Self {
            file: File::open(&media.file)?,
            frames: media.frames,
            channels: media.channels.into(),
        })
    }

    /// Fills `out` with whole frames. Past the end of the file there is silence.
    pub fn read(&self, from: u64, out: &mut [f32]) -> std::io::Result<()> {
        let wanted = (out.len() / self.channels) as u64;
        let have = self.frames.saturating_sub(from).min(wanted) as usize;
        let (sound, silence) = out.split_at_mut(have * self.channels);
        silence.fill(0.0);
        self.file.read_exact_at(
            bytemuck::cast_slice_mut(sound),
            from * self.channels as u64 * 4,
        )
    }
}

#[cfg(target_endian = "big")]
compile_error!("converted files are read as they are, so the machine must be little-endian");
