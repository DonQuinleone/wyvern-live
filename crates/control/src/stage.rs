use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};
use serde::Serialize;
use wyvern_live_engine::{self as engine, Driver, Engine, MediaError, OpenOptions, Stats};
use wyvern_live_show::check::{self, Problem};
use wyvern_live_show::edit::{self, Edit};
use wyvern_live_show::plan::{self, Length, Library, cue_length, sequence};
use wyvern_live_show::sequencer::{self, Sequencer};
use wyvern_live_show::*;

use crate::osc::{self, Request};
use crate::outbox::{Message, Outbox};
use crate::work::Workers;
use crate::{Job, is_still, midi};

const STATUS_EVERY: Duration = Duration::from_millis(33);
const CLOCK_EVERY: Duration = Duration::from_secs(1);
const RECOVERY_EVERY: Duration = Duration::from_secs(5);
/// Edits closer together than this can be undone as one.
const MERGE_WITHIN: Duration = Duration::from_secs(1);
const UNDO_STEPS: usize = 200;

pub struct Options {
    /// Where converted sound is kept.
    pub cache: PathBuf,
    /// Where an unsaved show is kept in case of a crash.
    pub recovery: PathBuf,
    pub driver: Driver,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Document {
        document: Box<Document>,
    },
    Status {
        status: Box<Status>,
    },
    Picture {
        voice: Voice,
        picture: Picture,
        clock: Clock,
    },
    /// Sent every second while pictures are on, as a device's clock drifts from the computer's.
    Clock {
        clock: Clock,
    },
    Notice {
        text: String,
    },
}

/// The show and what is known about it, sent whenever any of it changes.
#[derive(Clone, Debug, Serialize)]
pub struct Document {
    pub show: Arc<Show>,
    pub path: Option<PathBuf>,
    pub unsaved: bool,
    pub locked: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub problems: Vec<Problem>,
    pub lengths: HashMap<Id, Length>,
    pub media: HashMap<PathBuf, Media>,
    /// Films whose length nobody has said yet.
    pub to_measure: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Media {
    pub ready: bool,
    pub channels: u16,
    pub seconds: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    pub list: Id,
    pub playheads: HashMap<Id, Option<Id>>,
    pub runs: Vec<sequencer::Status>,
    /// What GO will start after the cue standing by.
    pub next: Vec<Follower>,
    pub arming: HashMap<Id, bool>,
    /// Peaks of each output, as amplitudes.
    pub meters: Vec<f32>,
    pub device: Option<String>,
    pub problem: Option<String>,
    pub dropouts: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Follower {
    pub cue: Id,
    pub at: Option<f64>,
}

/// When a frame is heard, in milliseconds since 1970. Others follow at `rate` a second.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Clock {
    pub frame: Frame,
    pub at: f64,
    pub rate: u32,
}

enum File {
    Waiting,
    Sound(engine::Media),
    /// A film without sound.
    Silent,
    Still,
    Fault(String),
}

pub struct Stage {
    options: Options,
    jobs: Sender<Job>,
    out: Box<dyn Fn(Event) + Send>,
    engine: Arc<Engine>,
    sequencer: Sequencer,
    outbox: Outbox,
    media: Workers,
    writer: Workers,
    osc: Option<osc::Listener>,
    _midi: midi::Listener,

    show: Arc<Show>,
    saved: Arc<Show>,
    recovered: Arc<Show>,
    path: Option<PathBuf>,
    undo: Vec<Arc<Show>>,
    redo: Vec<Arc<Show>>,
    merge: Option<(String, Instant)>,
    locked: bool,
    list: Id,

    library: Arc<Library>,
    files: HashMap<PathBuf, File>,
    films: HashMap<PathBuf, Option<f64>>,
    primed: HashMap<PathBuf, Vec<Frame>>,

    status: Option<Status>,
    status_at: Instant,
    recovery_at: Instant,
    clock_at: Instant,
}

fn open_engine(show: &Show, driver: Driver) -> Result<Arc<Engine>> {
    let engine = Engine::open(OpenOptions {
        device: show.audio.device.clone(),
        buffer: show.audio.buffer,
        driver,
        ..OpenOptions::default()
    })?;
    engine.set_outputs(&show.audio.outputs)?;
    Ok(Arc::new(engine))
}

fn new_sequencer(show: &Arc<Show>, rate: u32) -> Sequencer {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    Sequencer::new(show.clone(), Arc::default(), rate, seed)
}

impl Stage {
    pub fn new(
        options: Options,
        jobs: Sender<Job>,
        out: Box<dyn Fn(Event) + Send>,
    ) -> Result<Self> {
        let show = Arc::new(Show::default());
        let engine = open_engine(&show, options.driver)?;
        let ask = {
            let jobs = jobs.clone();
            move |job: Job| {
                let _ = jobs.send(job);
            }
        };
        let failed = ask.clone();
        let outbox = Outbox::new(move |why| failed(Box::new(|s| s.notice(why))))?;
        let midi = midi::Listener::new(move |kind, channel, number| {
            ask(Box::new(move |s| s.heard(kind, channel, number)));
        })?;
        Ok(Self {
            options,
            jobs,
            out,
            sequencer: new_sequencer(&show, engine.rate()),
            engine,
            outbox,
            media: Workers::new("media", 2)?,
            writer: Workers::new("recovery", 1)?,
            osc: None,
            _midi: midi,
            saved: show.clone(),
            recovered: show.clone(),
            path: None,
            undo: Vec::new(),
            redo: Vec::new(),
            merge: None,
            locked: false,
            list: show.lists[0].id,
            show,
            library: Arc::default(),
            files: HashMap::new(),
            films: HashMap::new(),
            primed: HashMap::new(),
            status: None,
            status_at: Instant::now(),
            recovery_at: Instant::now(),
            clock_at: Instant::now(),
        })
    }

    pub fn tick(&mut self) {
        // Far enough ahead that what follows a cue is with the engine before it is due.
        let ahead = Frame::from(self.engine.rate() / 20);
        let actions = self.sequencer.advance(self.engine.clock() + ahead);
        self.carry_out(actions);
        let now = Instant::now();
        if now >= self.status_at {
            self.status_at = now + STATUS_EVERY;
            self.send_status();
        }
        if now >= self.clock_at {
            self.clock_at = now + CLOCK_EVERY;
            let picture = |run: &sequencer::Status| {
                matches!(
                    self.show.cue(run.cue).map(|c| &c.kind),
                    Some(Kind::Video(_))
                )
            };
            if self.status.iter().flat_map(|s| &s.runs).any(picture) {
                let clock = self.clock();
                (self.out)(Event::Clock { clock });
            }
        }
        if now >= self.recovery_at {
            self.recovery_at = now + RECOVERY_EVERY;
            self.keep_recovery();
        }
    }

    pub fn act(&mut self, act: impl FnOnce(&mut Sequencer, Frame) -> Vec<Action>) {
        let now = self.engine.clock();
        let actions = act(&mut self.sequencer, now);
        self.carry_out(actions);
    }

    fn carry_out(&mut self, actions: Vec<Action>) {
        let mut sounds = Vec::new();
        for action in actions {
            match action {
                Action::Sound(voice, sound) => sounds.push((voice, sound)),
                Action::Picture(voice, picture) => {
                    let clock = self.clock();
                    (self.out)(Event::Picture {
                        voice,
                        picture,
                        clock,
                    });
                }
                Action::Osc {
                    at,
                    to,
                    address,
                    args,
                } => match osc::encode(&address, &args) {
                    Some(bytes) => self
                        .outbox
                        .send(self.moment(at), Message::Osc { to, bytes }),
                    None => self.notice(format!("Cannot send {address}")),
                },
                Action::Midi {
                    at,
                    port,
                    message,
                    channel,
                    number,
                    value,
                } => {
                    let bytes = midi::encode(message, channel, number, value);
                    self.outbox
                        .send(self.moment(at), Message::Midi { port, bytes });
                }
            }
        }
        if !sounds.is_empty() {
            for (_, why) in self.engine.send(sounds) {
                self.notice(why.to_string());
            }
        }
    }

    /// When a frame is heard.
    fn moment(&self, frame: Frame) -> Instant {
        let (heard, at) = self.engine.clock_at();
        let away = |a: Frame, b| Duration::from_secs_f64(plan::seconds(a - b, self.engine.rate()));
        if frame >= heard {
            at + away(frame, heard)
        } else {
            at.checked_sub(away(heard, frame)).unwrap_or(at)
        }
    }

    fn clock(&self) -> Clock {
        let (frame, at) = self.engine.clock_at();
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0.0, |d| d.as_secs_f64());
        // Usually still to come, by the latency of the device.
        let ahead = at.saturating_duration_since(Instant::now()).as_secs_f64();
        let ago = at.elapsed().as_secs_f64();
        Clock {
            frame,
            at: (now + ahead - ago) * 1000.0,
            rate: self.engine.rate(),
        }
    }

    pub fn notice(&self, text: String) {
        (self.out)(Event::Notice { text });
    }

    pub fn request(&mut self, request: Request) {
        let by_number = |s: &Self, n: String| s.show.by_number(&n).map(|c| c.id);
        match request {
            Request::Do(control) => self.control(control),
            Request::Start(n) => {
                if let Some(cue) = by_number(self, n) {
                    self.act(|q, now| q.start(cue, now));
                }
            }
            Request::Stop(n) => {
                if let Some(cue) = by_number(self, n) {
                    self.act(|q, now| q.stop(cue, now, 0.0));
                }
            }
            Request::Pause(n) => {
                if let Some(cue) = by_number(self, n) {
                    self.act(|q, now| q.pause(cue, now));
                }
            }
            Request::Resume(n) => {
                if let Some(cue) = by_number(self, n) {
                    self.act(|q, now| q.resume(cue, now));
                }
            }
        }
    }

    fn control(&mut self, control: Control) {
        let list = self.list;
        let standing_by = self.sequencer.playhead(list);
        match control {
            Control::Go => self.act(|q, now| q.go(list, now).1),
            Control::StopAll => self.act(Sequencer::stop_all),
            Control::PauseAll => self.act(Sequencer::pause_all),
            Control::ResumeAll => self.act(Sequencer::resume_all),
            Control::Next => {
                if let Some(cue) = standing_by {
                    let next = self.show.next_go(cue);
                    self.sequencer.set_playhead(list, next);
                }
            }
            Control::Previous => {
                let previous = match standing_by {
                    Some(cue) => self.show.previous_go(cue).or(Some(cue)),
                    None => self.show.last_go(list),
                };
                self.sequencer.set_playhead(list, previous);
            }
        }
    }

    fn heard(&mut self, kind: MidiKind, channel: u8, number: u8) {
        let matches = |on: &MidiMatch| midi::matches(on, kind, channel, number);
        let show = self.show.clone();
        for control in show.midi.iter().filter(|c| matches(&c.on)) {
            self.control(control.does);
        }
        for cue in show.cues() {
            let starts = |t: &Trigger| matches!(t, Trigger::Midi(on) if matches(on));
            if cue.triggers.iter().any(starts) {
                self.act(|q, now| q.start(cue.id, now));
            }
        }
    }

    pub fn choose_list(&mut self, list: Id) {
        if self.show.list(list).is_some() {
            self.list = list;
        }
    }

    pub fn stand_by(&mut self, cue: Option<Id>) {
        let list = match cue.map(|id| self.show.place(id)) {
            Some(Some(place)) => place.list,
            Some(None) => return,
            None => self.list,
        };
        self.sequencer.set_playhead(list, cue);
    }

    pub fn lock(&mut self, locked: bool) {
        self.locked = locked;
        self.send_document();
    }

    pub fn cue(&self, id: Id) -> Option<Cue> {
        self.show.cue(id).cloned()
    }

    pub fn outputs(&self) -> u16 {
        self.show.audio.outputs.len() as u16
    }

    pub fn stats(&self) -> Stats {
        self.engine.stats()
    }

    fn check_unlocked(&self) -> Result<()> {
        if self.locked {
            bail!("the show is locked");
        }
        Ok(())
    }

    pub fn edit(&mut self, edit: Edit, merge: Option<String>) -> Result<Vec<Id>> {
        self.check_unlocked()?;
        let mut show = Show::clone(&self.show);
        let selected = edit::apply(&mut show, edit);
        if show == *self.show {
            return Ok(selected);
        }
        let now = Instant::now();
        let again = matches!((&self.merge, &merge), (Some((last, at)), Some(this))
            if last == this && now < *at + MERGE_WITHIN);
        self.merge = merge.map(|m| (m, now));
        if !again {
            self.undo.push(self.show.clone());
            if self.undo.len() > UNDO_STEPS {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.take_up(Arc::new(show));
        Ok(selected)
    }

    pub fn undo(&mut self) -> Result<()> {
        self.check_unlocked()?;
        if let Some(show) = self.undo.pop() {
            self.redo.push(self.show.clone());
            self.merge = None;
            self.take_up(show);
        }
        Ok(())
    }

    pub fn redo(&mut self) -> Result<()> {
        self.check_unlocked()?;
        if let Some(show) = self.redo.pop() {
            self.undo.push(self.show.clone());
            self.merge = None;
            self.take_up(show);
        }
        Ok(())
    }

    fn take_up(&mut self, show: Arc<Show>) {
        let old = std::mem::replace(&mut self.show, show);
        if self.show.list(self.list).is_none() {
            self.list = self.show.lists[0].id;
        }
        let (was, is) = (&old.audio, &self.show.audio);
        if (&was.device, was.buffer) != (&is.device, is.buffer) {
            self.change_device();
        } else {
            let library = self.library.clone();
            let show = self.show.clone();
            if was.outputs != is.outputs
                && let Err(why) = self.engine.set_outputs(&is.outputs)
            {
                self.notice(why.to_string());
            }
            self.act(|q, now| q.edit(show, library, now));
        }
        if old.osc != self.show.osc {
            self.listen();
        }
        self.find_files(false);
    }

    /// Everything stops, because the new device has its own clock and perhaps another rate.
    fn change_device(&mut self) {
        self.act(|q, now| {
            q.stop_all(now);
            q.stop_all(now)
        });
        let engine = match open_engine(&self.show, self.options.driver) {
            Ok(engine) => engine,
            Err(why) => return self.notice(why.to_string()),
        };
        let mut sequencer = new_sequencer(&self.show, engine.rate());
        for list in &self.show.lists {
            let standing_by = self.sequencer.playhead(list.id);
            let standing_by = standing_by.filter(|&c| self.show.cue(c).is_some());
            sequencer.set_playhead(list.id, standing_by);
        }
        self.sequencer = sequencer;
        self.engine = engine;
        self.files.clear();
        self.primed.clear();
    }

    fn listen(&mut self) {
        self.osc = None;
        if !self.show.osc.on {
            return;
        }
        let jobs = self.jobs.clone();
        let ask = move |request| {
            let _ = jobs.send(Box::new(|s: &mut Self| s.request(request)));
        };
        match osc::Listener::new(&self.show.osc, ask) {
            Ok(listener) => self.osc = Some(listener),
            Err(why) => self.notice(format!("OSC port {}: {why}", self.show.osc.port)),
        }
    }

    pub fn replace(&mut self, show: Show, path: Option<PathBuf>, saved: bool) -> Result<()> {
        self.check_unlocked()?;
        self.act(Sequencer::stop_all);
        self.act(Sequencer::stop_all);
        self.sequencer.forget();
        let show = Arc::new(show);
        self.path = path;
        self.saved = if saved { show.clone() } else { Arc::default() };
        self.undo.clear();
        self.redo.clear();
        self.merge = None;
        self.list = show.lists[0].id;
        let wanted: HashSet<_> = show.cues().into_iter().filter_map(|c| c.file()).collect();
        for (path, _) in self.files.extract_if(|path, _| !wanted.contains(path)) {
            self.engine.unload(&path);
            self.primed.remove(&path);
        }
        self.take_up(show);
        for list in &self.show.lists {
            let first = list.cues.first().map(|c| c.id);
            self.sequencer.set_playhead(list.id, first);
        }
        Ok(())
    }

    pub fn to_save(&self) -> (Arc<Show>, Option<PathBuf>) {
        (self.show.clone(), self.path.clone())
    }

    pub fn saved(&mut self, show: Arc<Show>, path: PathBuf) {
        self.saved = show;
        self.path = Some(path);
        self.keep_recovery();
        self.send_document();
    }

    fn is_unsaved(&self) -> bool {
        !Arc::ptr_eq(&self.show, &self.saved) && self.show != self.saved
    }

    fn keep_recovery(&mut self) {
        if Arc::ptr_eq(&self.show, &self.recovered) {
            return;
        }
        self.recovered = self.show.clone();
        let (show, path) = (self.show.clone(), self.options.recovery.clone());
        let unsaved = self.is_unsaved();
        self.writer.add(move || {
            if unsaved {
                let folder = path.parent().map(std::fs::create_dir_all);
                let _ = folder.transpose().map(|_| file::save(&show, &path));
            } else {
                let _ = std::fs::remove_file(&path);
            }
        });
    }

    pub fn find_files(&mut self, again: bool) {
        let show = self.show.clone();
        let wanted: HashSet<_> = show.cues().into_iter().filter_map(|c| c.file()).collect();
        for path in &wanted {
            let known = self.files.contains_key(*path);
            if known && !again {
                continue;
            }
            if !known {
                self.files.insert((*path).clone(), File::Waiting);
            }
            self.look_at((*path).clone());
        }
        self.know();
    }

    fn look_at(&self, path: PathBuf) {
        let (engine, jobs) = (self.engine.clone(), self.jobs.clone());
        let cache = self.options.cache.clone();
        self.media.add(move || {
            let file = if !path.exists() {
                File::Fault("File missing".into())
            } else if is_still(&path) {
                File::Still
            } else {
                match engine::prepare(&path, engine.rate(), &cache) {
                    Ok(media) => match engine.load(&path, media.clone()) {
                        Ok(()) => File::Sound(media),
                        Err(why) => File::Fault(why.to_string()),
                    },
                    Err(MediaError::NoAudio) => File::Silent,
                    Err(MediaError::Other(why)) => File::Fault(format!("{why:#}")),
                }
            };
            let _ = jobs.send(Box::new(move |s: &mut Self| {
                // The device may have changed meanwhile, and the rate with it.
                if Arc::ptr_eq(&engine, &s.engine) {
                    s.primed.remove(&path);
                    s.files.insert(path, file);
                    s.know();
                }
            }));
        });
    }

    pub fn measured(&mut self, file: PathBuf, seconds: Option<f64>) {
        self.films.insert(file, seconds);
        self.know();
    }

    pub fn media(&self, file: &Path) -> Option<engine::Media> {
        match self.files.get(file)? {
            File::Sound(media) => Some(media.clone()),
            _ => None,
        }
    }

    /// Works out what the files amount to, and tells the sequencer and everyone else.
    fn know(&mut self) {
        let rate = self.engine.rate();
        let mut library = Library::new();
        for (path, file) in &self.files {
            let film = self.films.get(path).copied().flatten();
            let film = film.map(|s| plan::frames(s, rate));
            let (frames, channels, still) = match file {
                // The picture may outlast the sound.
                File::Sound(m) => (m.frames.max(film.unwrap_or(0)), m.channels, false),
                File::Silent if film.is_some() => (film.unwrap_or(0), 0, false),
                File::Still => (0, 0, true),
                _ => continue,
            };
            let media = plan::Media {
                frames,
                channels,
                still,
            };
            library.insert(path.clone(), media);
        }
        self.library = Arc::new(library);
        let (show, library) = (self.show.clone(), self.library.clone());
        self.act(|q, now| q.edit(show, library, now));
        self.prime();
        self.send_document();
    }

    /// Has the engine keep in memory every place that a cue can start or leave a loop to.
    fn prime(&mut self) {
        let mut places: HashMap<PathBuf, Vec<Frame>> = HashMap::new();
        for cue in self.show.cues() {
            let (Some(file), Some(region)) = (cue.file(), plan::region(cue)) else {
                continue;
            };
            let Some(media) = self.library.get(file).filter(|m| m.channels > 0) else {
                continue;
            };
            let places = places.entry(file.clone()).or_default();
            let plan = plan::plan(region, *media, self.engine.rate());
            places.extend(plan.iter().map(|s| s.from));
        }
        for (file, mut at) in places {
            at.sort();
            at.dedup();
            if self.primed.get(&file) == Some(&at) {
                continue;
            }
            self.primed.insert(file.clone(), at.clone());
            let engine = self.engine.clone();
            self.media.add(move || {
                // Without this the cue still plays, only from the disk.
                let _ = engine.prime(&file, &at);
            });
        }
    }

    /// For a window that has just begun to listen.
    pub fn repeat_status(&mut self) {
        self.status = None;
    }

    pub fn document(&self) -> Document {
        let rate = self.engine.rate();
        let cues = self.show.cues();
        let films: HashSet<_> = cues
            .iter()
            .filter(|c| matches!(c.kind, Kind::Video(_)))
            .filter_map(|c| c.file())
            .collect();
        let mut faults = HashMap::new();
        for (path, file) in &self.files {
            let fault = match file {
                File::Fault(why) => why.clone(),
                File::Silent if !films.contains(path) => "No sound".into(),
                File::Silent | File::Sound(_)
                    if films.contains(path) && self.films.get(path) == Some(&None) =>
                {
                    "Cannot be shown".into()
                }
                _ => continue,
            };
            faults.insert(path.clone(), fault);
        }
        let seen = |p: &&PathBuf| matches!(self.files.get(*p), Some(File::Silent | File::Sound(_)));
        let to_measure = films
            .iter()
            .copied()
            .filter(|p| !self.films.contains_key(*p))
            .filter(seen);
        let media = self.files.keys().map(|path| {
            let known = self.library.get(path);
            let media = Media {
                ready: known.is_some(),
                channels: known.map_or(0, |m| m.channels),
                seconds: known.map_or(0.0, |m| plan::seconds(m.frames, rate)),
            };
            (path.clone(), media)
        });
        Document {
            problems: check::problems(&self.show, &self.library, &faults, rate),
            lengths: cues
                .iter()
                .map(|c| (c.id, cue_length(c, &self.library, rate)))
                .collect(),
            media: media.collect(),
            to_measure: to_measure.cloned().collect(),
            path: self.path.clone(),
            unsaved: self.is_unsaved(),
            locked: self.locked,
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            show: self.show.clone(),
        }
    }

    fn send_document(&self) {
        let document = Box::new(self.document());
        (self.out)(Event::Document { document });
    }

    fn send_status(&mut self) {
        let rate = self.engine.rate();
        let standing_by = self.sequencer.playhead(self.list);
        let next = standing_by
            .and_then(|id| self.show.place(id))
            .map(|p| sequence(p.siblings, p.index, &self.library, rate))
            .unwrap_or_default();
        let next = next
            .into_iter()
            .skip(1)
            .map(|(cue, at)| Follower { cue: cue.id, at });
        let lists = self.show.lists.iter();
        let device = self.engine.status();
        let stats = self.engine.stats();
        let status = Status {
            list: self.list,
            playheads: lists
                .map(|l| (l.id, self.sequencer.playhead(l.id)))
                .collect(),
            runs: self.sequencer.status(self.engine.clock()),
            next: next.collect(),
            arming: self.sequencer.arming().clone(),
            meters: self.engine.meters(),
            device: device.device,
            problem: device.problem,
            dropouts: stats.missed + stats.underruns + stats.xruns,
        };
        if self.status.as_ref() != Some(&status) {
            self.status = Some(status.clone());
            let status = Box::new(status);
            (self.out)(Event::Status { status });
        }
    }
}
