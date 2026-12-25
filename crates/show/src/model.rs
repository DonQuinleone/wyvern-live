use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub type Id = u32;

/// The quietest level. It and anything below it is silence.
pub const SILENCE: f64 = -60.0;
pub const LOUDEST: f64 = 12.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Show {
    pub version: u32,
    pub next_id: Id,
    pub lists: Vec<CueList>,
    pub audio: Audio,
    pub video: VideoOutput,
    /// Seconds "Stop all" takes to fade everything out.
    pub stop_time: f64,
    /// Seconds after a GO in which another is ignored.
    pub go_guard: f64,
    pub osc: Osc,
    pub midi: Vec<MidiControl>,
}

impl Default for Show {
    fn default() -> Self {
        Self {
            version: 1,
            next_id: 2,
            lists: vec![CueList {
                id: 1,
                name: "Main".into(),
                cues: Vec::new(),
            }],
            audio: Audio::default(),
            video: VideoOutput::default(),
            stop_time: 3.0,
            go_guard: 0.0,
            osc: Osc::default(),
            midi: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CueList {
    pub id: Id,
    pub name: String,
    pub cues: Vec<Cue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    /// The device's stable id, or the system's choice.
    pub device: Option<String>,
    pub buffer: u32,
    pub outputs: Vec<Output>,
}

impl Default for Audio {
    fn default() -> Self {
        let output = |name: &str, channel| Output {
            name: name.into(),
            feeds: vec![Feed { channel, db: 0.0 }],
        };
        Self {
            device: None,
            buffer: 256,
            outputs: vec![output("Main L", 0), output("Main R", 1)],
        }
    }
}

/// A destination the show knows by name. In simple routing it feeds one device channel; the
/// patch grid can send it to several, each at its own level.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Output {
    pub name: String,
    pub feeds: Vec<Feed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feed {
    pub channel: u16,
    pub db: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoOutput {
    pub display: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Osc {
    pub on: bool,
    pub port: u16,
    /// Listen to the network, not just this computer.
    pub network: bool,
}

impl Default for Osc {
    fn default() -> Self {
        Self {
            on: false,
            port: 53010,
            network: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MidiControl {
    pub does: Control,
    pub on: MidiMatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    Go,
    StopAll,
    PauseAll,
    ResumeAll,
    Next,
    Previous,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub id: Id,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default)]
    pub start: StartOn,
    /// Seconds between being started and doing anything.
    #[serde(default)]
    pub delay: f64,
    /// Further seconds before `delay`, shown as the previous cue's post-wait when waits are
    /// shown separately.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gap: f64,
    #[serde(default = "yes")]
    pub armed: bool,
    #[serde(default)]
    pub again: Again,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers: Vec<Trigger>,
    #[serde(flatten)]
    pub kind: Kind,
}

fn yes() -> bool {
    true
}

fn is_zero(n: &f64) -> bool {
    *n == 0.0
}

/// What starts a cue, besides its triggers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartOn {
    #[default]
    Go,
    /// When the previous cue starts.
    With,
    /// When the previous cue finishes by itself.
    After,
}

/// What happens when a running cue is started again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Again {
    #[default]
    Ignore,
    Restart,
    Stop,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Trigger {
    Key { key: String },
    Midi(MidiMatch),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiMatch {
    pub message: MidiKind,
    /// 1 to 16, or any.
    pub channel: Option<u8>,
    pub number: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MidiKind {
    Note,
    Control,
    Program,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Audio(AudioCue),
    Video(VideoCue),
    Fade(FadeCue),
    Group(GroupCue),
    Start {
        target: Option<Id>,
    },
    Stop {
        /// Everything, when there is none.
        target: Option<Id>,
        over: f64,
    },
    Pause {
        target: Option<Id>,
    },
    /// Leaves the target's loop at the end of the current pass. The cue lasts until then.
    Leave {
        target: Option<Id>,
        /// Stop the target there instead of playing on.
        stop: bool,
    },
    #[serde(rename = "goto")]
    GoTo {
        target: Option<Id>,
    },
    Arm {
        target: Option<Id>,
    },
    Disarm {
        target: Option<Id>,
    },
    Wait {
        seconds: f64,
    },
    Memo,
    Osc {
        /// Host and port.
        to: String,
        address: String,
        args: Vec<OscArg>,
    },
    Midi {
        port: Option<String>,
        message: MidiKind,
        channel: u8,
        /// Of the note, controller or program. The cue itself has a `number`.
        #[serde(rename = "message_number")]
        number: u8,
        value: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OscArg {
    Int(i32),
    Float(f32),
    Text(String),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioCue {
    pub file: Option<PathBuf>,
    #[serde(flatten)]
    pub region: Region,
    #[serde(flatten)]
    pub levels: Levels,
}

/// Which part of a file plays, in seconds of the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Region {
    pub from: f64,
    pub to: Option<f64>,
    /// In order, not overlapping.
    pub loops: Vec<Loop>,
    pub fade_in: f64,
    pub fade_out: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loop {
    pub from: f64,
    pub to: f64,
    /// How many times it plays, or for ever.
    pub times: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Levels {
    pub main: f64,
    /// Only the routes in use; the rest are silent.
    pub routes: Vec<Route>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub input: u16,
    pub output: u16,
    pub db: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoCue {
    pub file: Option<PathBuf>,
    #[serde(flatten)]
    pub region: Region,
    #[serde(flatten)]
    pub levels: Levels,
    pub opacity: f64,
    pub fit: Fit,
}

impl Default for VideoCue {
    fn default() -> Self {
        Self {
            file: None,
            region: Region::default(),
            levels: Levels::default(),
            opacity: 1.0,
            fit: Fit::Fit,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// All of the picture, with bars where it does not reach.
    #[default]
    Fit,
    /// All of the screen, cropping the picture.
    Fill,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FadeCue {
    pub target: Option<Id>,
    pub over: f64,
    pub curve: Curve,
    /// Levels are changes to whatever is playing, not destinations.
    pub relative: bool,
    pub main: Option<f64>,
    pub routes: Vec<Route>,
    pub opacity: Option<f64>,
    /// Stop the target at the end.
    pub stop: bool,
}

impl Default for FadeCue {
    fn default() -> Self {
        Self {
            target: None,
            over: 5.0,
            curve: Curve::default(),
            relative: false,
            main: None,
            routes: Vec::new(),
            opacity: None,
            stop: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    #[default]
    S,
    Linear,
    SlowStart,
    FastStart,
    /// Keeps the sum of two crossfaded, unrelated sounds steady.
    EqualPower,
}

impl Curve {
    /// How far along a ramp is, once `t` of its time has gone. Both run from 0 to 1.
    pub fn progress(self, t: f64) -> f64 {
        match self {
            Self::S => t * t * (3.0 - 2.0 * t),
            Self::SlowStart => t * t,
            Self::FastStart => 1.0 - (1.0 - t) * (1.0 - t),
            Self::Linear | Self::EqualPower => t,
        }
    }

    /// The level between two others, all in decibels. Ramps follow the cube root of the
    /// amplitude, which sounds even and reaches silence.
    pub fn between(self, from: f64, to: f64, t: f64) -> f64 {
        let root = if self == Self::EqualPower {
            2.0
        } else {
            1.0 / 3.0
        };
        let (a, b) = (amplitude(from).powf(root), amplitude(to).powf(root));
        let level = a + (b - a) * self.progress(t);
        (20.0 * level.powf(1.0 / root).log10()).max(SILENCE)
    }
}

pub fn amplitude(db: f64) -> f64 {
    if db <= SILENCE {
        0.0
    } else {
        10f64.powf(db / 20.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroupCue {
    pub mode: GroupMode,
    pub cues: Vec<Cue>,
    /// Playlist only.
    pub repeat: bool,
    pub shuffle: bool,
    pub crossfade: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupMode {
    /// Every cue starts with the group, each after its own delay.
    #[default]
    Timeline,
    /// One after another.
    Playlist,
    /// GO steps through the cues as if there were no group.
    StepThrough,
    /// The first cue and whatever follows it; GO moves on past the group.
    Sequence,
    /// One cue, chosen so that all have a turn before any repeats.
    Random,
}

impl Cue {
    pub fn new(id: Id, kind: Kind) -> Self {
        Self {
            id,
            number: String::new(),
            name: String::new(),
            notes: String::new(),
            start: StartOn::Go,
            delay: 0.0,
            gap: 0.0,
            armed: true,
            again: Again::Ignore,
            triggers: Vec::new(),
            kind,
        }
    }

    pub fn children(&self) -> &[Cue] {
        match &self.kind {
            Kind::Group(g) => &g.cues,
            _ => &[],
        }
    }

    pub fn children_mut(&mut self) -> Option<&mut Vec<Cue>> {
        match &mut self.kind {
            Kind::Group(g) => Some(&mut g.cues),
            _ => None,
        }
    }

    pub fn target(&self) -> Option<Id> {
        match &self.kind {
            Kind::Fade(FadeCue { target, .. })
            | Kind::Start { target }
            | Kind::Stop { target, .. }
            | Kind::Pause { target }
            | Kind::Leave { target, .. }
            | Kind::GoTo { target }
            | Kind::Arm { target }
            | Kind::Disarm { target } => *target,
            _ => None,
        }
    }

    pub fn target_mut(&mut self) -> Option<&mut Id> {
        match &mut self.kind {
            Kind::Fade(FadeCue { target, .. })
            | Kind::Start { target }
            | Kind::Stop { target, .. }
            | Kind::Pause { target }
            | Kind::Leave { target, .. }
            | Kind::GoTo { target }
            | Kind::Arm { target }
            | Kind::Disarm { target } => target.as_mut(),
            _ => None,
        }
    }

    pub fn file(&self) -> Option<&PathBuf> {
        match &self.kind {
            Kind::Audio(a) => a.file.as_ref(),
            Kind::Video(v) => v.file.as_ref(),
            _ => None,
        }
    }

    pub fn routes_mut(&mut self) -> Option<&mut Vec<Route>> {
        match &mut self.kind {
            Kind::Audio(a) => Some(&mut a.levels.routes),
            Kind::Video(v) => Some(&mut v.levels.routes),
            Kind::Fade(f) => Some(&mut f.routes),
            _ => None,
        }
    }

    pub fn is_step_through(&self) -> bool {
        matches!(&self.kind, Kind::Group(g) if g.mode == GroupMode::StepThrough)
    }

    /// This cue and everything inside it.
    pub fn walk<'a>(&'a self, visit: &mut impl FnMut(&'a Cue)) {
        visit(self);
        for child in self.children() {
            child.walk(visit);
        }
    }

    pub fn walk_mut(&mut self, visit: &mut impl FnMut(&mut Cue)) {
        visit(self);
        for child in self.children_mut().into_iter().flatten() {
            child.walk_mut(visit);
        }
    }
}

/// Where a cue sits.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    pub list: Id,
    pub parent: Option<&'a Cue>,
    pub siblings: &'a [Cue],
    pub index: usize,
}

impl<'a> Place<'a> {
    pub fn cue(&self) -> &'a Cue {
        &self.siblings[self.index]
    }

    pub fn next(&self) -> Option<Place<'a>> {
        (self.index + 1 < self.siblings.len()).then(|| Place {
            index: self.index + 1,
            ..*self
        })
    }

    /// What actually starts this cue. A cue cannot follow a step-through group, which has no
    /// start or end of its own, nor can the first cue in a list follow anything.
    pub fn starts_on(&self) -> StartOn {
        match self.index.checked_sub(1).map(|i| &self.siblings[i]) {
            Some(previous) if !previous.is_step_through() => self.cue().start,
            _ => StartOn::Go,
        }
    }
}

impl Show {
    pub fn cues(&self) -> Vec<&Cue> {
        let mut all = Vec::new();
        for cue in self.lists.iter().flat_map(|l| &l.cues) {
            cue.walk(&mut |c| all.push(c));
        }
        all
    }

    pub fn cue(&self, id: Id) -> Option<&Cue> {
        self.place(id).map(|p| p.cue())
    }

    pub fn list(&self, id: Id) -> Option<&CueList> {
        self.lists.iter().find(|l| l.id == id)
    }

    pub fn by_number(&self, number: &str) -> Option<&Cue> {
        self.cues()
            .into_iter()
            .find(|c| !number.is_empty() && c.number == number)
    }

    pub fn place(&self, id: Id) -> Option<Place<'_>> {
        fn find<'a>(
            list: Id,
            parent: Option<&'a Cue>,
            in_: &'a [Cue],
            id: Id,
        ) -> Option<Place<'a>> {
            in_.iter().enumerate().find_map(|(index, cue)| {
                if cue.id == id {
                    return Some(Place {
                        list,
                        parent,
                        siblings: in_,
                        index,
                    });
                }
                find(list, Some(cue), cue.children(), id)
            })
        }
        self.lists
            .iter()
            .find_map(|l| find(l.id, None, &l.cues, id))
    }

    /// The cue the playhead goes to once this one has been started by GO.
    pub fn next_go(&self, id: Id) -> Option<Id> {
        let here = self.place(id)?;
        let mut at = here;
        while let Some(next) = at.next() {
            if next.starts_on() == StartOn::Go {
                return Some(next.cue().id);
            }
            at = next;
        }
        self.next_go(here.parent?.id)
    }

    pub fn last_go(&self, list: Id) -> Option<Id> {
        let first = self.list(list)?.cues.first()?.id;
        std::iter::successors(Some(first), |&id| self.next_go(id)).last()
    }

    /// The nearest earlier cue that GO can start.
    pub fn previous_go(&self, id: Id) -> Option<Id> {
        let here = self.place(id)?;
        let mut stops = Vec::new();
        fn collect(siblings: &[Cue], list: Id, stops: &mut Vec<Id>) {
            for index in 0..siblings.len() {
                let place = Place {
                    list,
                    parent: None,
                    siblings,
                    index,
                };
                if place.starts_on() != StartOn::Go {
                    continue;
                }
                stops.push(place.cue().id);
                if place.cue().is_step_through() {
                    let mut inside = Vec::new();
                    collect(place.cue().children(), list, &mut inside);
                    // Starting the group starts its first cue, so they are one stop.
                    stops.extend(inside.into_iter().skip(1));
                }
            }
        }
        collect(&self.list(here.list)?.cues, here.list, &mut stops);
        if let Some(i) = stops.iter().position(|&s| s == id) {
            return i.checked_sub(1).map(|i| stops[i]);
        }
        let mut order = Vec::new();
        for cue in &self.list(here.list)?.cues {
            cue.walk(&mut |c| order.push(c.id));
        }
        let mine = order.iter().position(|&c| c == id)?;
        order[..mine]
            .iter()
            .rev()
            .copied()
            .find(|c| stops.contains(c))
    }

    pub fn new_id(&mut self) -> Id {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}
