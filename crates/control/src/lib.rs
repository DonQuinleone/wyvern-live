//! Runs a show: one thread holds the show, its sequencer and the engine, and everything else asks
//! it for things. That thread never touches a file or a network, so nothing holds up a cue.

mod api;
mod midi;
mod osc;
mod outbox;
mod stage;
mod work;

use std::path::{Path, PathBuf};

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use wyvern_live_engine::{DeviceInfo, peaks, probe};
use wyvern_live_show::edit::{Edit, Spot};
use wyvern_live_show::*;

pub use api::Call;
pub use osc::Request;
use stage::Stage;
pub use stage::{Clock, Document, Event, Follower, Media, Options, Status};
pub use wyvern_live_engine::{Driver, Stats};

/// How often the show moves on when nobody asks for anything.
const TICK: Duration = Duration::from_millis(5);

type Job = Box<dyn FnOnce(&mut Stage) + Send>;

#[derive(Clone)]
pub struct Desk {
    jobs: Sender<Job>,
    recovery: PathBuf,
}

#[derive(Clone, Debug, Serialize)]
pub struct Devices {
    pub audio: Vec<Device>,
    pub midi: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub channels: u16,
    pub default: bool,
}

impl Desk {
    pub fn new(options: Options, out: impl Fn(Event) + Send + 'static) -> Result<Self> {
        let (jobs, queue) = mpsc::channel::<Job>();
        let control = Self {
            jobs: jobs.clone(),
            recovery: options.recovery.clone(),
        };
        let mut stage = Stage::new(options, jobs, Box::new(out))?;
        thread::Builder::new().name("show".into()).spawn(move || {
            loop {
                match queue.recv_timeout(TICK) {
                    Ok(job) => {
                        job(&mut stage);
                        // An edit can be followed by many more, and the show still has to move.
                        for job in queue.try_iter().take(16) {
                            job(&mut stage);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => (),
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                stage.tick();
            }
        })?;
        Ok(control)
    }

    fn ask<T: Send + 'static>(&self, what: impl FnOnce(&mut Stage) -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        self.tell(move |stage| {
            let _ = tx.send(what(stage));
        });
        rx.recv().expect("the show thread outlives its handles")
    }

    fn tell(&self, what: impl FnOnce(&mut Stage) + Send + 'static) {
        let _ = self.jobs.send(Box::new(what));
    }

    pub fn request(&self, request: Request) {
        self.tell(|s| s.request(request));
    }

    pub fn start(&self, cue: Id) {
        self.tell(move |s| s.act(|q, now| q.start(cue, now)));
    }

    /// Plays one cue without anything that follows it.
    pub fn preview(&self, cue: Id) {
        self.tell(move |s| s.act(|q, now| q.preview(cue, now)));
    }

    pub fn stop(&self, cue: Id) {
        self.tell(move |s| s.act(|q, now| q.stop(cue, now, 0.0)));
    }

    pub fn pause(&self, cue: Id) {
        self.tell(move |s| s.act(|q, now| q.pause(cue, now)));
    }

    pub fn resume(&self, cue: Id) {
        self.tell(move |s| s.act(|q, now| q.resume(cue, now)));
    }

    pub fn choose_list(&self, list: Id) {
        self.tell(move |s| s.choose_list(list));
    }

    pub fn stand_by(&self, cue: Option<Id>) {
        self.tell(move |s| s.stand_by(cue));
    }

    /// Edits with the same `merge` one after another, such as those of a dragged fader, are
    /// undone as one.
    pub fn edit(&self, edit: Edit, merge: Option<String>) -> Result<Vec<Id>> {
        self.ask(|s| s.edit(edit, merge))
    }

    pub fn undo(&self) -> Result<()> {
        self.ask(Stage::undo)
    }

    pub fn redo(&self) -> Result<()> {
        self.ask(Stage::redo)
    }

    /// While locked a show can be run but not changed.
    pub fn lock(&self, locked: bool) {
        self.tell(move |s| s.lock(locked));
    }

    pub fn add_files(&self, files: Vec<PathBuf>, to: Spot) -> Result<Vec<Id>> {
        let outputs = self.ask(|s| s.outputs());
        let cues = files
            .into_iter()
            .map(|file| new_cue(file, outputs))
            .collect::<Result<Vec<_>>>()?;
        self.edit(Edit::Add { cues, to }, None)
    }

    /// Gives a cue another file, and somewhere to be heard if it had nowhere.
    pub fn set_file(&self, cue: Id, file: PathBuf) -> Result<Vec<Id>> {
        let sound = probe(&file).map_or(0, |p| p.channels);
        self.ask(move |s| {
            let outputs = s.outputs();
            let mut cue = s.cue(cue).context("the cue has gone")?;
            let (Kind::Audio(AudioCue {
                file: f, levels, ..
            })
            | Kind::Video(VideoCue {
                file: f, levels, ..
            })) = &mut cue.kind
            else {
                bail!("this cue plays no file");
            };
            *f = Some(file);
            if levels.routes.is_empty() {
                levels.routes = straight(sound, outputs);
            }
            s.edit(Edit::Cues { cues: vec![cue] }, None)
        })
    }

    pub fn new_show(&self) -> Result<()> {
        self.ask(|s| s.replace(Show::default(), None, true))
    }

    pub fn open(&self, path: PathBuf) -> Result<()> {
        let show = file::load(&path)?;
        self.ask(|s| s.replace(show, Some(path), true))
    }

    /// Saves to where the show came from unless told otherwise.
    pub fn save(&self, to: Option<PathBuf>) -> Result<()> {
        let (show, path) = self.ask(|s| s.to_save());
        let path = to.or(path).context("the show has no file yet")?;
        file::save(&show, &path)?;
        self.tell(|s| s.saved(show, path));
        Ok(())
    }

    /// Whether a show was left unsaved by a crash.
    pub fn can_recover(&self) -> bool {
        self.recovery.exists()
    }

    pub fn recover(&self) -> Result<()> {
        let show = file::load(&self.recovery)?;
        self.ask(|s| s.replace(show, None, false))
    }

    pub fn forget_recovery(&self) {
        let _ = std::fs::remove_file(&self.recovery);
    }

    /// Looks at every file again, in case one has been mended or lost.
    pub fn recheck(&self) {
        self.tell(|s| s.find_files(true));
    }

    /// How long a film lasts in seconds, from whatever will show it, or that it cannot be shown.
    pub fn measured(&self, file: PathBuf, seconds: Option<f64>) {
        self.tell(move |s| s.measured(file, seconds));
    }

    pub fn wave(&self, file: PathBuf, buckets: usize) -> Result<Vec<(f32, f32)>> {
        let media = self.ask(move |s| s.media(&file)).context("not ready")?;
        Ok(peaks(&media, buckets)?)
    }

    pub fn document(&self) -> Document {
        self.ask(|s| {
            s.repeat_status();
            s.document()
        })
    }

    pub fn stats(&self) -> Stats {
        self.ask(|s| s.stats())
    }

    pub fn devices(&self) -> Devices {
        let audio = wyvern_live_engine::devices().into_iter().map(
            |DeviceInfo {
                 id,
                 name,
                 channels,
                 default,
             }| Device {
                id,
                name,
                channels,
                default,
            },
        );
        Devices {
            audio: audio.collect(),
            midi: midi::outputs(),
        }
    }
}

fn new_cue(file: PathBuf, outputs: u16) -> Result<Kind> {
    let sound = probe(&file).map_or(0, |p| p.channels);
    let levels = Levels {
        main: 0.0,
        routes: straight(sound, outputs),
    };
    let film = is_still(&file) || has_extension(&file, &["mp4", "mov", "m4v", "webm", "mkv"]);
    let file = Some(file);
    if film {
        return Ok(Kind::Video(VideoCue {
            file,
            levels,
            ..VideoCue::default()
        }));
    }
    if sound == 0 {
        bail!("{} cannot be played", name_of(file.as_deref().unwrap()));
    }
    Ok(Kind::Audio(AudioCue {
        file,
        levels,
        ..AudioCue::default()
    }))
}

/// Each channel to the output of the same number, and one channel alone to the first two.
fn straight(channels: u16, outputs: u16) -> Vec<Route> {
    let route = |input, output| Route {
        input,
        output,
        db: 0.0,
    };
    match channels {
        1 => (0..outputs.min(2)).map(|o| route(0, o)).collect(),
        n => (0..n.min(outputs)).map(|c| route(c, c)).collect(),
    }
}

fn is_still(file: &Path) -> bool {
    has_extension(file, &["png", "jpg", "jpeg", "webp", "svg"])
}

fn has_extension(file: &Path, any: &[&str]) -> bool {
    let extension = file.extension().and_then(|e| e.to_str()).unwrap_or("");
    any.iter().any(|e| extension.eq_ignore_ascii_case(e))
}

fn name_of(file: &Path) -> String {
    let name = file.file_name().unwrap_or(file.as_os_str());
    name.to_string_lossy().into_owned()
}
