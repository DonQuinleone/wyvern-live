//! What a cue will play and for how long, worked out before it starts.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;

use crate::command::{Frame, Segment};
use crate::model::*;

/// What is known about a file, at the engine's rate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Media {
    pub frames: Frame,
    /// None when there is no sound.
    pub channels: u16,
    /// A picture that does not move, so it lasts until stopped.
    pub still: bool,
}

pub type Library = HashMap<PathBuf, Media>;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Length {
    Unknown,
    Endless,
    Seconds(f64),
}

pub fn frames(seconds: f64, rate: u32) -> Frame {
    (seconds.max(0.0) * f64::from(rate)).round() as Frame
}

pub fn seconds(frames: Frame, rate: u32) -> f64 {
    frames as f64 / f64::from(rate)
}

pub fn plan(region: &Region, media: Media, rate: u32) -> Vec<Segment> {
    if media.still {
        let (to, times) = match region.to {
            Some(to) => (frames(to, rate), Some(1)),
            None => (Frame::from(rate), None),
        };
        return vec![Segment { from: 0, to, times }];
    }
    let end = region
        .to
        .map_or(media.frames, |to| frames(to, rate))
        .min(media.frames);
    let mut at = frames(region.from, rate).min(end);
    let mut plan = Vec::new();
    for l in &region.loops {
        let from = frames(l.from, rate).max(at);
        let to = frames(l.to, rate).min(end);
        if to <= from || l.times == Some(0) {
            continue;
        }
        push_once(&mut plan, at, from);
        plan.push(Segment {
            from,
            to,
            times: l.times,
        });
        at = to;
    }
    push_once(&mut plan, at, end);
    plan
}

fn push_once(plan: &mut Vec<Segment>, from: Frame, to: Frame) {
    if to > from {
        plan.push(Segment {
            from,
            to,
            times: Some(1),
        });
    }
}

/// None when it never ends.
pub fn length(plan: &[Segment]) -> Option<Frame> {
    plan.iter()
        .map(|s| s.times.map(|n| (s.to - s.from) * Frame::from(n)))
        .sum()
}

/// The end of the pass being played after `elapsed` frames, and the plan with everything up to
/// there kept and any further passes dropped. The second list is what follows.
pub fn leave(plan: &[Segment], elapsed: Frame) -> Option<(Frame, Vec<Segment>, Vec<Segment>)> {
    let mut start = 0;
    for (i, s) in plan.iter().enumerate() {
        let pass = s.to - s.from;
        let into = (elapsed - start) / pass;
        if s.times.is_none_or(|n| into < Frame::from(n)) {
            let mut played = plan[..=i].to_vec();
            played[i].times = Some(into as u32 + 1);
            return Some((start + (into + 1) * pass, played, plan[i + 1..].to_vec()));
        }
        start += pass * Frame::from(s.times?);
    }
    None
}

pub fn region(cue: &Cue) -> Option<&Region> {
    match &cue.kind {
        Kind::Audio(a) => Some(&a.region),
        Kind::Video(v) => Some(&v.region),
        _ => None,
    }
}

/// How long a cue lasts once it has started, without its delay.
pub fn cue_length(cue: &Cue, library: &Library, rate: u32) -> Length {
    use Length::*;
    match &cue.kind {
        Kind::Audio(_) | Kind::Video(_) => {
            let Some(media) = cue.file().and_then(|f| library.get(f)) else {
                return Unknown;
            };
            match length(&plan(region(cue).unwrap(), *media, rate)) {
                Some(n) => Seconds(seconds(n, rate)),
                None => Endless,
            }
        }
        Kind::Fade(f) => Seconds(f.over),
        Kind::Stop { over, .. } => Seconds(*over),
        Kind::Wait { seconds } => Seconds(*seconds),
        Kind::Leave { .. } => Unknown,
        Kind::Group(g) => {
            let each = |cue: &Cue| match cue_length(cue, library, rate) {
                Seconds(s) => Seconds(s + cue.delay),
                other => other,
            };
            match g.mode {
                GroupMode::Timeline => g.cues.iter().map(each).fold(Seconds(0.0), longest),
                GroupMode::Playlist if g.repeat && !g.cues.is_empty() => Endless,
                GroupMode::Playlist => {
                    let overlap = g.crossfade * g.cues.len().saturating_sub(1) as f64;
                    match g.cues.iter().map(each).fold(Seconds(0.0), total) {
                        Seconds(s) => Seconds((s - overlap).max(0.0)),
                        other => other,
                    }
                }
                GroupMode::Sequence => sequence(&g.cues, 0, library, rate)
                    .into_iter()
                    .map(|(cue, at)| match (at, cue_length(cue, library, rate)) {
                        (Some(at), Seconds(s)) => Seconds(at + s),
                        (None, _) => Unknown,
                        (_, other) => other,
                    })
                    .fold(Seconds(0.0), longest),
                GroupMode::Random | GroupMode::StepThrough => Unknown,
            }
        }
        _ => Seconds(0.0),
    }
}

fn longest(a: Length, b: Length) -> Length {
    use Length::*;
    match (a, b) {
        (Endless, _) | (_, Endless) => Endless,
        (Unknown, _) | (_, Unknown) => Unknown,
        (Seconds(a), Seconds(b)) => Seconds(a.max(b)),
    }
}

fn total(a: Length, b: Length) -> Length {
    match (a, b) {
        (Length::Seconds(a), Length::Seconds(b)) => Length::Seconds(a + b),
        (a, b) => longest(a, b),
    }
}

/// Every cue that starting this one leads to, itself first, and when each starts if that can be
/// known. It stops at the first cue that waits for GO.
pub fn sequence<'a>(
    siblings: &'a [Cue],
    index: usize,
    library: &Library,
    rate: u32,
) -> Vec<(&'a Cue, Option<f64>)> {
    let mut place = Place {
        list: 0,
        parent: None,
        siblings,
        index,
    };
    let mut all = Vec::new();
    let Some(first) = siblings.get(index) else {
        return all;
    };
    let mut at = Some(first.delay);
    all.push((first, at));
    while let Some(next) = place.next() {
        let wait = next.cue().gap + next.cue().delay;
        at = match next.starts_on() {
            StartOn::Go => break,
            StartOn::With => at.map(|at| at + wait),
            StartOn::After => match cue_length(place.cue(), library, rate) {
                // Nothing follows a cue that never ends.
                Length::Endless => break,
                Length::Seconds(s) => at.map(|at| at + s + wait),
                Length::Unknown => None,
            },
        };
        all.push((next.cue(), at));
        place = next;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 1000;

    fn once(from: Frame, to: Frame) -> Segment {
        Segment {
            from,
            to,
            times: Some(1),
        }
    }

    fn vamp() -> Vec<Segment> {
        let region = Region {
            from: 0.1,
            to: Some(0.9),
            loops: vec![Loop {
                from: 0.3,
                to: 0.5,
                times: None,
            }],
            ..Region::default()
        };
        let media = Media {
            frames: 1000,
            channels: 2,
            still: false,
        };
        plan(&region, media, RATE)
    }

    #[test]
    fn loops_split_the_region() {
        let looped = Segment {
            from: 300,
            to: 500,
            times: None,
        };
        assert_eq!(vamp(), [once(100, 300), looped, once(500, 900)]);
        assert_eq!(length(&vamp()), None);
    }

    #[test]
    fn leaving_a_loop_waits_for_the_pass_to_end() {
        // 200 frames of lead-in, then passes of 200: 750 is three quarters into the third pass.
        let (after, played, rest) = leave(&vamp(), 750).unwrap();
        assert_eq!(after, 800);
        assert_eq!(length(&played), Some(800));
        assert_eq!(rest, [once(500, 900)]);
    }

    #[test]
    fn the_first_frame_of_a_pass_belongs_to_that_pass() {
        assert_eq!(leave(&vamp(), 200).unwrap().0, 400);
        assert_eq!(leave(&vamp(), 400).unwrap().0, 600);
    }

    #[test]
    fn a_plan_already_over_cannot_be_left() {
        assert!(leave(&[once(0, 100)], 100).is_none());
    }
}
