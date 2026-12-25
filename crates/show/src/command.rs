//! What the sequencer asks of the parts that make sound, pictures and messages. Times are in
//! frames of the engine's clock.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{Curve, Fit, Levels, MidiKind, OscArg};

pub type Frame = u64;

/// One playing of one cue.
pub type Voice = u64;

/// How long a pause, resume or immediate stop takes, so that it does not click. A paused voice
/// plays this much on before it rests.
pub const DECLICK: Frame = 240;

/// Part of a file, in frames at the engine's rate, played some number of times.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    pub from: Frame,
    pub to: Frame,
    /// For ever, when there is none.
    pub times: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Param {
    Main,
    Route {
        input: u16,
        output: u16,
    },
    /// A group's fade, on top of the voice's own levels.
    Trim,
    /// A playlist's crossfade, on top of that.
    Blend,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Change {
    To(f64),
    By(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ramp {
    pub at: Frame,
    pub frames: Frame,
    pub curve: Curve,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    Start {
        at: Frame,
        file: PathBuf,
        plan: Vec<Segment>,
        levels: Levels,
        /// Frames of fade at the start and before the end of the plan.
        fade_in: Frame,
        fade_out: Frame,
    },
    /// Levels in decibels. Fades run in the voice's own time, so a paused voice pauses its fades.
    Fade {
        ramp: Ramp,
        to: Vec<(Param, Change)>,
    },
    /// Once the voice has played `after` frames, carry on with this plan instead of the old one.
    /// An empty plan ends the voice there.
    Splice {
        after: Frame,
        plan: Vec<Segment>,
    },
    Pause {
        at: Frame,
    },
    Resume {
        at: Frame,
    },
    /// Cancels the voice if it has not started by `at`.
    Stop {
        at: Frame,
        fade: Frame,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Picture {
    Start {
        at: Frame,
        file: PathBuf,
        plan: Vec<Segment>,
        opacity: f64,
        fit: Fit,
        fade_in: Frame,
        fade_out: Frame,
    },
    /// Opacity from 0 to 1.
    Fade {
        at: Frame,
        frames: Frame,
        curve: Curve,
        to: f64,
        relative: bool,
    },
    Splice {
        after: Frame,
        plan: Vec<Segment>,
    },
    Pause {
        at: Frame,
    },
    Resume {
        at: Frame,
    },
    Stop {
        at: Frame,
        fade: Frame,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Sound(Voice, Sound),
    Picture(Voice, Picture),
    Osc {
        at: Frame,
        to: String,
        address: String,
        args: Vec<OscArg>,
    },
    Midi {
        at: Frame,
        port: Option<String>,
        message: MidiKind,
        channel: u8,
        number: u8,
        value: u8,
    },
}
