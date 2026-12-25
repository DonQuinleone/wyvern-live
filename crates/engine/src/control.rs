use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, MutexGuard, PoisonError, Weak};

use anyhow::{Context, Result, bail, ensure};
use rtrb::{Producer, RingBuffer};
use wyvern_live_show::{Frame, Output, Segment, Sound, Voice as Id};

use crate::disk::{Cursor, Disk, Playing, READ, Stream};
use crate::media::{Clip, Media};
use crate::render::{
    Bin, Command, Due, MAX_BATCHES, MAX_OUTPUTS, MAX_VOICES, MAX_WAITING, Patch, Renderer, Shared,
    TapFn, What,
};
use crate::voice::{Source, Voice};

/// Turns what the show asks for into what the audio thread can use without waiting.
pub struct Control {
    rate: u32,
    files: HashMap<PathBuf, Loaded>,
    playing: Playing,
    inbox: Producer<Vec<Command>>,
    streams: Sender<Stream>,
    order: u64,
    shared: Arc<Shared>,
}

type Heads = Arc<Vec<(Frame, Vec<f32>)>>;

struct Loaded {
    media: Media,
    /// The sound from each place the file is likely to be started.
    heads: Heads,
    clip: Weak<Clip>,
}

/// Frames at the start of a plan kept in memory, while the disk gets going.
fn head_frames(rate: u32) -> usize {
    rate as usize / 4
}

fn ring_frames(rate: u32) -> usize {
    (rate as usize).max(4 * READ)
}

pub fn build(rate: u32, tap: Option<TapFn>, shared: Arc<Shared>) -> (Control, Disk, Renderer) {
    let (inbox, from_control) = RingBuffer::new(MAX_BATCHES);
    let (streams, fresh) = channel();
    let (bin, garbage) = Bin::new();
    let playing = Playing::default();
    let control = Control {
        rate,
        files: HashMap::new(),
        playing: playing.clone(),
        inbox,
        streams,
        order: 0,
        shared: shared.clone(),
    };
    let renderer = Renderer::new(rate, tap, from_control, bin, shared);
    (control, Disk::new(fresh, garbage, playing), renderer)
}

/// Reads the sound at `positions`, taking what it can from `old`.
pub fn read_heads(
    media: &Media,
    old: &[(Frame, Vec<f32>)],
    positions: &[Frame],
) -> Result<Vec<(Frame, Vec<f32>)>> {
    let clip = Clip::open(media)?;
    positions
        .iter()
        .map(|&at| {
            if let Some(same) = old.iter().find(|h| h.0 == at) {
                return Ok(same.clone());
            }
            let mut sound = vec![0.0; head_frames(media.rate) * clip.channels];
            clip.read(at, &mut sound)?;
            Ok((at, sound))
        })
        .collect()
}

impl Control {
    pub fn load(&mut self, path: &Path, media: Media) -> Result<()> {
        ensure!(
            media.rate == self.rate,
            "{} was prepared for {} Hz, but the engine runs at {} Hz",
            path.display(),
            media.rate,
            self.rate
        );
        if self.files.get(path).is_none_or(|f| f.media != media) {
            let loaded = Loaded {
                media,
                heads: Arc::default(),
                clip: Weak::new(),
            };
            self.files.insert(path.into(), loaded);
        }
        Ok(())
    }

    pub fn unload(&mut self, path: &Path) {
        self.files.remove(path);
    }

    pub fn file(&self, path: &Path) -> Result<(Media, Heads)> {
        let file = self.loaded(path)?;
        Ok((file.media.clone(), file.heads.clone()))
    }

    fn loaded(&self, path: &Path) -> Result<&Loaded> {
        self.files
            .get(path)
            .with_context(|| format!("{} is not ready to play", path.display()))
    }

    pub fn set_heads(&mut self, path: &Path, media: &Media, heads: Vec<(Frame, Vec<f32>)>) {
        if let Some(file) = self.files.get_mut(path).filter(|f| f.media == *media) {
            file.heads = Arc::new(heads);
        }
    }

    pub fn set_outputs(&mut self, outputs: &[Output]) -> Result<()> {
        ensure!(
            outputs.len() <= MAX_OUTPUTS,
            "there can be no more than {MAX_OUTPUTS} outputs"
        );
        self.push(vec![Command::Patch(Patch::new(outputs))])
    }

    /// Sends everything that can be sent, together, and returns what could not be.
    pub fn send(&mut self, batch: Vec<(Id, Sound)>) -> Vec<(Id, anyhow::Error)> {
        let mut commands = Vec::with_capacity(batch.len() + 8);
        let mut failed = Vec::new();
        let mut voices = Vec::with_capacity(batch.len());
        for (id, sound) in batch {
            voices.push(id);
            if let Err(e) = self.command(id, sound, &mut commands) {
                failed.push((id, e));
            }
        }
        if commands.is_empty() {
            return failed;
        }
        let waiting = |c: &&Command| matches!(c, Command::At(_));
        let waiting = commands.iter().filter(waiting).count();
        let before = self.shared.waiting.fetch_add(waiting, Relaxed);
        let sent = if before + waiting > MAX_WAITING {
            Err("too many changes are waiting to happen")
        } else {
            self.push(commands).map_err(|_| "the audio has stopped")
        };
        if let Err(why) = sent {
            self.shared.waiting.fetch_sub(waiting, Relaxed);
            failed.extend(voices.into_iter().map(|id| (id, anyhow::anyhow!(why))));
        }
        failed
    }

    fn push(&mut self, commands: Vec<Command>) -> Result<()> {
        if self.inbox.push(commands).is_err() {
            bail!("the audio has stopped");
        }
        Ok(())
    }

    fn playing(&self) -> MutexGuard<'_, HashMap<Id, Arc<Clip>>> {
        self.playing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn command(&mut self, id: Id, sound: Sound, out: &mut Vec<Command>) -> Result<()> {
        let (at, what) = match sound {
            Sound::Start {
                at,
                file,
                plan,
                levels,
                fade_in,
                fade_out,
            } => {
                ensure!(
                    self.playing().len() < MAX_VOICES,
                    "{MAX_VOICES} sounds are playing already"
                );
                let clip = self.open(&file)?;
                let heads = self.loaded(&file)?.heads.clone();
                let source = self.source(&clip, &heads, 0, plan)?;
                let voice = Voice::new(id, clip.channels, source, &levels, fade_in, fade_out);
                self.playing().insert(id, clip);
                out.push(Command::Voice(Box::new(voice)));
                (at, What::Start)
            }
            Sound::Splice { after, plan } => {
                let clip = self.playing().get(&id).cloned();
                // Otherwise the voice has ended, and there is nothing to change.
                if let Some(clip) = clip {
                    let heads = self.heads_of(&clip);
                    out.push(Command::Splice(
                        id,
                        self.source(&clip, &heads, after, plan)?,
                    ));
                }
                return Ok(());
            }
            Sound::Fade { ramp, to } => (ramp.at, What::Fade(ramp.frames, ramp.curve, to)),
            Sound::Pause { at } => (at, What::Pause),
            Sound::Resume { at } => (at, What::Resume),
            Sound::Stop { at, fade } => (at, What::Stop(fade)),
        };
        self.order += 1;
        out.push(Command::At(Due {
            at,
            order: self.order,
            voice: id,
            what,
        }));
        Ok(())
    }

    /// One open file serves every voice that plays it.
    fn open(&mut self, path: &Path) -> Result<Arc<Clip>> {
        let file = self
            .files
            .get_mut(path)
            .with_context(|| format!("{} is not ready to play", path.display()))?;
        if let Some(clip) = file.clip.upgrade() {
            return Ok(clip);
        }
        let clip = Clip::open(&file.media).with_context(|| path.display().to_string())?;
        let clip = Arc::new(clip);
        file.clip = Arc::downgrade(&clip);
        Ok(clip)
    }

    fn heads_of(&self, clip: &Arc<Clip>) -> Heads {
        let same = |f: &&Loaded| std::ptr::eq(f.clip.as_ptr(), Arc::as_ptr(clip));
        let file = self.files.values().find(same);
        file.map(|f| f.heads.clone()).unwrap_or_default()
    }

    fn source(
        &self,
        clip: &Arc<Clip>,
        heads: &[(Frame, Vec<f32>)],
        at: Frame,
        plan: Vec<Segment>,
    ) -> Result<Box<Source>> {
        let channels = clip.channels;
        let mut cursor = Cursor::new(plan);
        let length = cursor.length();
        let frames = length.min(head_frames(self.rate) as Frame) as usize;
        let mut head = vec![0.0; frames * channels];
        cursor
            .fill(&mut head, channels, |from, out| {
                let known = heads.iter().find_map(|(start, sound)| {
                    let skip = from.checked_sub(*start)? as usize * channels;
                    sound.get(skip..skip + out.len())
                });
                match known {
                    Some(sound) => out.copy_from_slice(sound),
                    None => clip.read(from, out)?,
                }
                Ok(())
            })
            .context("reading the sound")?;
        let ring = (!cursor.finished()).then(|| {
            let (into, ring) = RingBuffer::new(ring_frames(self.rate) * channels);
            let _ = self.streams.send(Stream {
                clip: clip.clone(),
                cursor,
                ring: into,
            });
            ring
        });
        Ok(Box::new(Source {
            at,
            length,
            head,
            ring,
            owed: 0,
            next: None,
        }))
    }
}
