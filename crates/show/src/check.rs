//! What would stop a cue doing its job, in words short enough for the cue's own row.

use serde::Serialize;

use crate::model::*;
use crate::plan::{Length, Library, cue_length};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    pub cue: Id,
    pub text: String,
}

/// `faults` are files that could not be used and why.
pub fn problems(
    show: &Show,
    library: &Library,
    faults: &std::collections::HashMap<std::path::PathBuf, String>,
    rate: u32,
) -> Vec<Problem> {
    show.cues()
        .into_iter()
        .filter_map(|cue| {
            problem(show, cue, library, faults, rate).map(|text| Problem { cue: cue.id, text })
        })
        .collect()
}

fn problem(
    show: &Show,
    cue: &Cue,
    library: &Library,
    faults: &std::collections::HashMap<std::path::PathBuf, String>,
    rate: u32,
) -> Option<String> {
    if matches!(cue.kind, Kind::Audio(_) | Kind::Video(_)) {
        let Some(file) = cue.file() else {
            return Some("No file".into());
        };
        if let Some(fault) = faults.get(file) {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            return Some(format!("{fault}: {name}"));
        }
        let levels = match &cue.kind {
            Kind::Audio(a) => &a.levels,
            Kind::Video(v) => &v.levels,
            _ => unreachable!(),
        };
        let outputs = show.audio.outputs.len();
        if levels
            .routes
            .iter()
            .any(|r| usize::from(r.output) >= outputs)
        {
            return Some("Sent to an output that no longer exists".into());
        }
    }
    let wants_target = matches!(
        cue.kind,
        Kind::Fade(_)
            | Kind::Start { .. }
            | Kind::Pause { .. }
            | Kind::Leave { .. }
            | Kind::GoTo { .. }
            | Kind::Arm { .. }
            | Kind::Disarm { .. }
    );
    let target = cue.target().and_then(|id| show.cue(id));
    if target.is_none() && (wants_target || cue.target().is_some()) {
        return Some("No target".into());
    }
    match (&cue.kind, target.map(|t| &t.kind)) {
        (Kind::Fade(f), _) if f.main.is_none() && f.opacity.is_none() && f.routes.is_empty() => {
            Some("Nothing to fade".into())
        }
        (Kind::Fade(_), Some(Kind::Audio(_) | Kind::Video(_) | Kind::Group(_))) => None,
        (Kind::Fade(_), Some(_)) => Some("Target cannot fade".into()),
        (Kind::Leave { .. }, Some(Kind::Audio(_) | Kind::Video(_))) => None,
        (Kind::Leave { .. }, Some(_)) => Some("Target cannot loop".into()),
        (Kind::Osc { to, address, .. }, _) if to.is_empty() || !address.starts_with('/') => {
            Some("Nowhere to send".into())
        }
        (Kind::Group(g), _) if g.cues.is_empty() => Some("Empty".into()),
        (Kind::Group(g), _) if g.mode == GroupMode::Playlist && g.crossfade > 0.0 => {
            let short = g.cues.iter().any(
                |c| matches!(cue_length(c, library, rate), Length::Seconds(s) if s < g.crossfade),
            );
            short.then(|| "Crossfade longer than a cue".into())
        }
        _ => None,
    }
}
