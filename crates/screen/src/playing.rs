//! What a picture shows at any moment, worked out without touching a player. Moments are in
//! frames of the engine's clock, with fractions, as the display does not keep to whole ones.

use wyvern_live_show::plan::length;
use wyvern_live_show::{Curve, DECLICK, Frame, Picture, Segment};

/// The next place where a film jumps rather than running on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jump {
    /// Counted from the start of the plan.
    pub after: Frame,
    pub to: Frame,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Of the file.
    pub frame: f64,
    pub jump: Option<Jump>,
}

/// Nothing once the plan is over.
pub fn place(plan: &[Segment], played: f64) -> Option<Place> {
    let mut start = 0;
    for (i, s) in plan.iter().enumerate() {
        let pass = s.to - s.from;
        let end = s.times.map(|n| start + pass * Frame::from(n));
        if let Some(end) = end.filter(|&end| played >= end as f64) {
            start = end;
            continue;
        }
        let into = played - start as f64;
        let frame = s.from as f64 + into % pass as f64;
        let next = start + (into / pass as f64) as Frame * pass + pass;
        let jump = if end.is_none_or(|end| next < end) {
            Some(Jump {
                after: next,
                to: s.from,
            })
        } else {
            jump_after(&plan[i..], next)
        };
        return Some(Place { frame, jump });
    }
    None
}

/// The first jump once the last pass of the first segment ends at `after`.
fn jump_after(plan: &[Segment], mut after: Frame) -> Option<Jump> {
    for pair in plan.windows(2) {
        let (last, next) = (pair[0], pair[1]);
        let to = next.from;
        if to != last.to {
            return Some(Jump { after, to });
        }
        after += next.to - next.from;
        if next.times != Some(1) {
            return Some(Jump { after, to });
        }
    }
    None
}

/// The plan with everything after `after` frames replaced.
pub fn splice(plan: &[Segment], after: Frame, rest: Vec<Segment>) -> Vec<Segment> {
    let mut kept = Vec::new();
    let mut left = after;
    for s in plan {
        let pass = s.to - s.from;
        let whole = s.times.map_or(left / pass, |n| (left / pass).min(n.into()));
        if whole > 0 {
            kept.push(Segment {
                times: Some(whole as u32),
                ..*s
            });
        }
        left -= whole * pass;
        if s.times.is_none_or(|n| whole < n.into()) {
            if left > 0 {
                kept.push(Segment {
                    from: s.from,
                    to: s.from + left,
                    times: Some(1),
                });
            }
            break;
        }
    }
    kept.extend(rest);
    kept
}

struct Fade {
    from: f64,
    to: f64,
    at: f64,
    frames: Frame,
    curve: Curve,
}

impl Fade {
    fn level(&self, own: f64) -> f64 {
        let t = match self.frames {
            0 => 1.0,
            n => ((own - self.at) / n as f64).clamp(0.0, 1.0),
        };
        self.from + (self.to - self.from) * self.curve.progress(t)
    }
}

/// One playing of one picture. Its own time stands still while it is paused.
pub struct Playing {
    start: Frame,
    plan: Vec<Segment>,
    fade_in: Frame,
    fade_out: Frame,
    opacity: Fade,
    stop: Option<Fade>,
    rests: Option<Frame>,
    /// How long it has rested in all.
    rested: Frame,
    /// The own time it last rested at, which it waits at until it resumes.
    held: Frame,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub level: f64,
    /// Not below zero, so that a picture waits at its first frame.
    pub played: f64,
    pub place: Place,
    pub resting: bool,
}

impl Playing {
    pub fn new(
        start: Frame,
        plan: Vec<Segment>,
        opacity: f64,
        fade_in: Frame,
        fade_out: Frame,
    ) -> Self {
        Self {
            start,
            plan,
            fade_in,
            fade_out,
            opacity: Fade {
                from: opacity,
                to: opacity,
                at: 0.0,
                frames: 0,
                curve: Curve::Linear,
            },
            stop: None,
            rests: None,
            rested: 0,
            held: start,
        }
    }

    fn own(&self, now: f64) -> f64 {
        self.rests.map_or(now, |rests| now.min(rests as f64)) - self.rested as f64
    }

    pub fn change(&mut self, picture: Picture) {
        match picture {
            // Whoever holds this has begun it already.
            Picture::Start { .. } => (),
            Picture::Fade {
                at,
                frames,
                curve,
                to,
                relative,
            } => {
                let at = self.own(at as f64);
                let from = self.opacity.level(at);
                let to = if relative { from + to } else { to }.clamp(0.0, 1.0);
                self.opacity = Fade {
                    from,
                    to,
                    at,
                    frames,
                    curve,
                };
            }
            Picture::Splice { after, plan } => self.plan = splice(&self.plan, after, plan),
            Picture::Pause { at } => {
                self.rests.get_or_insert(at + DECLICK);
            }
            Picture::Resume { at } => {
                if let Some(rests) = self.rests.take() {
                    self.held = self.held.max(rests.min(at) - self.rested);
                    self.rested += at.saturating_sub(rests);
                }
            }
            Picture::Stop { at, fade } => {
                let at = self.own(at as f64);
                self.stop = Some(Fade {
                    from: self.stop.as_ref().map_or(1.0, |s| s.level(at)),
                    to: 0.0,
                    at,
                    frames: fade,
                    curve: Curve::Linear,
                });
            }
        }
    }

    /// Nothing once it is over.
    pub fn at(&self, now: f64) -> Option<Moment> {
        let own = self.own(now);
        let start = self.start as f64;
        if let Some(stop) = &self.stop
            && (own >= stop.at + stop.frames as f64 || stop.at < start)
        {
            return None;
        }
        let played = own.max(self.held as f64) - start;
        let place = place(&self.plan, played)?;
        let mut level = 0.0;
        if own >= start {
            level = self.opacity.level(own);
            if self.fade_in > 0 {
                level *= (played / self.fade_in as f64).min(1.0);
            }
            if self.fade_out > 0
                && let Some(length) = length(&self.plan)
            {
                level *= ((length as f64 - played) / self.fade_out as f64).min(1.0);
            }
            level *= self.stop.as_ref().map_or(1.0, |s| s.level(own));
        }
        Some(Moment {
            level,
            played,
            place,
            resting: self.rests.is_some_and(|rests| now >= rests as f64),
        })
    }

    /// When it will have played this much, unless it pauses.
    pub fn when(&self, played: f64) -> f64 {
        (self.start + self.rested) as f64 + played
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(from: Frame, to: Frame, times: Option<u32>) -> Segment {
        Segment { from, to, times }
    }

    fn vamp() -> Vec<Segment> {
        vec![
            pass(0, 200, Some(1)),
            pass(200, 500, None),
            pass(500, 1000, Some(1)),
        ]
    }

    fn at(frame: f64, jump: Option<(Frame, Frame)>) -> Option<Place> {
        let jump = jump.map(|(after, to)| Jump { after, to });
        Some(Place { frame, jump })
    }

    #[test]
    fn a_film_runs_on_into_its_loop_and_jumps_back_at_the_end_of_each_pass() {
        assert_eq!(place(&vamp(), 0.0), at(0.0, Some((500, 200))));
        assert_eq!(place(&vamp(), 499.5), at(499.5, Some((500, 200))));
        assert_eq!(place(&vamp(), 500.0), at(200.0, Some((800, 200))));
        assert_eq!(length(&vamp()), None);
    }

    #[test]
    fn leaving_the_loop_runs_on_without_a_jump() {
        let left = splice(&vamp(), 1100, vec![vamp()[2]]);
        assert_eq!(place(&left, 850.0), at(250.0, None));
        assert_eq!(place(&left, 1100.0), at(500.0, None));
        assert_eq!(length(&left), Some(1600));
        assert_eq!(place(&left, 1600.0), None);
    }

    #[test]
    fn a_plan_can_be_cut_short() {
        let cut = splice(&vamp(), 350, Vec::new());
        assert_eq!(length(&cut), Some(350));
        assert_eq!(place(&cut, 350.0), None);
    }

    #[test]
    fn a_gap_in_the_file_is_a_jump() {
        let plan = [pass(100, 300, Some(2)), pass(700, 900, Some(1))];
        assert_eq!(place(&plan, 100.0), at(200.0, Some((200, 100))));
        assert_eq!(place(&plan, 250.0), at(150.0, Some((400, 700))));
        assert_eq!(place(&plan, 400.0), at(700.0, None));
    }

    fn film(fade_in: Frame, fade_out: Frame) -> Playing {
        let plan = vec![pass(5000, 15000, Some(1))];
        Playing::new(1000, plan, 0.8, fade_in, fade_out)
    }

    fn level(film: &Playing, now: f64) -> f64 {
        (film.at(now).unwrap().level * 1e6).round() / 1e6
    }

    #[test]
    fn it_waits_unseen_at_its_first_frame() {
        let moment = film(0, 0).at(900.0).unwrap();
        assert_eq!((moment.level, moment.place.frame), (0.0, 5000.0));
        assert_eq!(film(0, 0).when(moment.played), 1000.0);
        assert_eq!(level(&film(0, 0), 1000.0), 0.8);
        assert_eq!(film(0, 0).at(11000.0), None);
    }

    #[test]
    fn a_pause_holds_the_film_and_its_fades() {
        let mut film = film(0, 0);
        film.change(Picture::Fade {
            at: 2000,
            frames: 1000,
            curve: Curve::Linear,
            to: 0.0,
            relative: false,
        });
        film.change(Picture::Pause { at: 2500 - DECLICK });
        assert!(!film.at(2499.0).unwrap().resting);
        let moment = film.at(9000.0).unwrap();
        assert!(moment.resting);
        assert_eq!(moment.place.frame, 6500.0);
        assert_eq!(level(&film, 9000.0), 0.4);

        // It waits where it rested until it is heard again.
        film.change(Picture::Resume { at: 10000 });
        let moment = film.at(9900.0).unwrap();
        assert_eq!((moment.resting, moment.place.frame), (false, 6500.0));
        assert_eq!(film.when(moment.played), 10000.0);
        assert_eq!(film.at(10250.0).unwrap().place.frame, 6750.0);
        assert_eq!(level(&film, 10250.0), 0.2);
    }

    #[test]
    fn fades_at_the_ends_multiply_the_opacity() {
        let film = film(1000, 2000);
        assert_eq!(level(&film, 1500.0), 0.4);
        assert_eq!(level(&film, 5000.0), 0.8);
        assert_eq!(level(&film, 10000.0), 0.4);
    }

    #[test]
    fn a_second_stop_carries_on_from_the_first() {
        let mut film = film(0, 0);
        let stop = |at, fade| Picture::Stop { at, fade };
        film.change(stop(2000, 4000));
        assert_eq!(level(&film, 4000.0), 0.4);
        film.change(stop(4000, 1000));
        assert_eq!(level(&film, 4500.0), 0.2);
        assert_eq!(film.at(5000.0), None);
    }

    #[test]
    fn a_stop_before_the_start_cancels_it() {
        let mut film = film(0, 0);
        film.change(Picture::Stop { at: 500, fade: 100 });
        assert_eq!(film.at(500.0), None);
    }
}
