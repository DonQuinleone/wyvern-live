//! Decides which cues run and when. It keeps no clock: the caller says what time it is, in the
//! engine's frames, and may run it a little ahead so that what follows a cue is placed exactly.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::Serialize;

use crate::command::*;
use crate::model::*;
use crate::plan::{self, Library, frames, seconds};

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Waiting,
    Playing,
    /// Rests from this moment.
    Paused {
        since: Frame,
    },
    /// Paused before it began, with this long to go.
    Held {
        left: Frame,
    },
}

#[derive(Debug)]
enum Body {
    /// Begins and ends by the clock alone.
    Timed,
    Media {
        plan: Vec<Segment>,
        sound: bool,
        picture: bool,
    },
    Group(Group),
}

#[derive(Debug, Default)]
struct Group {
    trim: Trim,
    /// A playlist's cues in playing order, and which is current.
    order: Vec<Id>,
    current: usize,
    pass_began: Frame,
}

/// A group's own level, which its cues pick up even when they start halfway through a fade.
#[derive(Clone, Debug)]
struct Trim {
    from: f64,
    to: f64,
    ramp: Ramp,
}

impl Default for Trim {
    fn default() -> Self {
        let ramp = Ramp {
            at: 0,
            frames: 0,
            curve: Curve::S,
        };
        Self {
            from: 0.0,
            to: 0.0,
            ramp,
        }
    }
}

impl Trim {
    fn left(&self, now: Frame) -> Frame {
        (self.ramp.at + self.ramp.frames).saturating_sub(now)
    }

    fn level(&self, now: Frame) -> f64 {
        if self.left(now) == 0 {
            return self.to;
        }
        let t = now.saturating_sub(self.ramp.at) as f64 / self.ramp.frames as f64;
        self.ramp.curve.between(self.from, self.to, t)
    }
}

#[derive(Debug)]
struct Run {
    id: Voice,
    cue: Id,
    parent: Option<Voice>,
    /// Whether the cues that follow this one in the list follow it now.
    chain: bool,
    /// When it begins, after its delay. Moves later by the length of every pause.
    at: Frame,
    state: State,
    end: Option<Frame>,
    /// When a playlist moves on from it, or `Frame::MAX` until that is known. None once it has.
    handover: Option<Frame>,
    /// When a stop, already under way, will be complete.
    stopped: Option<Frame>,
    fade_in: bool,
    body: Body,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Begin,
    Handover,
    End,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    pub run: Voice,
    pub cue: Id,
    pub state: &'static str,
    /// Seconds since it began, or until it does.
    pub elapsed: f64,
    /// Seconds left, unless it never ends.
    pub left: Option<f64>,
    pub inside: Option<Voice>,
}

pub struct Sequencer {
    show: Arc<Show>,
    library: Arc<Library>,
    rate: u32,
    playheads: HashMap<Id, Option<Id>>,
    /// Arming done by cues, which is not part of the show.
    arming: HashMap<Id, bool>,
    /// The cues of each random group that have had their turn.
    chosen: HashMap<Id, HashSet<Id>>,
    runs: Vec<Run>,
    next_run: Voice,
    last_go: Option<Frame>,
    /// When the last "Stop all" will have faded out.
    silent_at: Option<Frame>,
    random: u64,
    out: Vec<Action>,
}

impl Sequencer {
    pub fn new(show: Arc<Show>, library: Arc<Library>, rate: u32, seed: u64) -> Self {
        let playheads = show
            .lists
            .iter()
            .map(|l| (l.id, l.cues.first().map(|c| c.id)))
            .collect();
        Self {
            show,
            library,
            rate,
            playheads,
            arming: HashMap::new(),
            chosen: HashMap::new(),
            runs: Vec::new(),
            next_run: 1,
            last_go: None,
            silent_at: None,
            random: seed | 1,
            out: Vec::new(),
        }
    }

    /// Forgets what cues did to the last show, whose cues may share their numbers with the next.
    pub fn forget(&mut self) {
        self.arming.clear();
        self.chosen.clear();
        self.last_go = None;
        self.silent_at = None;
    }

    /// Takes an edited show. Running cues follow changes to their levels, and stop when they have
    /// been deleted.
    pub fn edit(&mut self, show: Arc<Show>, library: Arc<Library>, now: Frame) -> Vec<Action> {
        let old = std::mem::replace(&mut self.show, show.clone());
        self.library = library;
        for list in &show.lists {
            let playhead = self.playheads.get(&list.id).copied().flatten();
            let kept = playhead.filter(|&id| show.place(id).is_some_and(|p| p.list == list.id));
            let next = || {
                // Where the deleted cue was, or the top of a list that had nothing standing by.
                let index = playhead.and_then(|id| old.place(id)).map_or(0, |p| p.index);
                let end = list.cues.len().checked_sub(1)?;
                Some(list.cues[index.min(end)].id)
            };
            let ended = playhead.is_none()
                && self.playheads.contains_key(&list.id)
                && old.list(list.id).is_some_and(|l| !l.cues.is_empty());
            let new = if ended { None } else { kept.or_else(next) };
            self.playheads.insert(list.id, new);
        }
        for id in self.ids() {
            let Some(run) = self.run(id) else { continue };
            match (old.cue(run.cue), show.cue(run.cue)) {
                (_, None) => self.stop_run(id, now, 0),
                (Some(before), Some(after)) => self.follow_levels(id, before, after, now),
                _ => (),
            }
        }
        std::mem::take(&mut self.out)
    }

    pub fn playhead(&self, list: Id) -> Option<Id> {
        self.playheads.get(&list).copied().flatten()
    }

    pub fn set_playhead(&mut self, list: Id, cue: Option<Id>) {
        self.playheads.insert(list, cue);
    }

    pub fn is_armed(&self, cue: &Cue) -> bool {
        self.arming.get(&cue.id).copied().unwrap_or(cue.armed)
    }

    pub fn arming(&self) -> &HashMap<Id, bool> {
        &self.arming
    }

    pub fn is_idle(&self) -> bool {
        self.runs.is_empty()
    }

    /// Starts the cue standing by and moves on. False when there was none, or too soon after the
    /// last.
    pub fn go(&mut self, list: Id, now: Frame) -> (bool, Vec<Action>) {
        let show = self.show.clone();
        let guard = frames(show.go_guard, self.rate);
        let too_soon = self.last_go.is_some_and(|at| guard > 0 && now < at + guard);
        let standing_by = self.playhead(list).and_then(|id| show.cue(id));
        let Some(cue) = standing_by.filter(|_| !too_soon) else {
            return (false, Vec::new());
        };
        self.last_go = Some(now);
        let Some(cue) = entered(cue) else {
            self.playheads.insert(list, show.next_go(cue.id));
            return (false, Vec::new());
        };
        self.playheads.insert(list, show.next_go(cue.id));
        (true, self.start(cue.id, now))
    }

    /// Starts a cue and whatever follows it, leaving the playhead alone.
    pub fn start(&mut self, cue: Id, now: Frame) -> Vec<Action> {
        self.begin_from_outside(cue, now, true);
        self.settle(now)
    }

    /// Starts a cue by itself.
    pub fn preview(&mut self, cue: Id, now: Frame) -> Vec<Action> {
        self.begin_from_outside(cue, now, false);
        self.settle(now)
    }

    pub fn stop(&mut self, cue: Id, now: Frame, fade: f64) -> Vec<Action> {
        self.stop_cue(cue, now, frames(fade, self.rate));
        self.settle(now)
    }

    /// Fades everything out, or silences it at once if that is already under way.
    pub fn stop_all(&mut self, now: Frame) -> Vec<Action> {
        let again = self.silent_at.is_some_and(|at| now < at);
        let fade = if again {
            0
        } else {
            frames(self.show.stop_time, self.rate)
        };
        self.silent_at = Some(now + fade);
        for id in self.ids() {
            self.stop_run(id, now, fade);
        }
        self.settle(now)
    }

    pub fn pause(&mut self, cue: Id, now: Frame) -> Vec<Action> {
        for id in self.runs_of(cue) {
            self.pause_run(id, now);
        }
        self.release_fades();
        self.settle(now)
    }

    pub fn resume(&mut self, cue: Id, now: Frame) -> Vec<Action> {
        for id in self.runs_of(cue) {
            self.resume_run(id, now);
        }
        self.settle(now)
    }

    pub fn pause_all(&mut self, now: Frame) -> Vec<Action> {
        for id in self.ids() {
            self.pause_run(id, now);
        }
        self.release_fades();
        self.settle(now)
    }

    pub fn resume_all(&mut self, now: Frame) -> Vec<Action> {
        for id in self.ids() {
            self.resume_run(id, now);
        }
        self.settle(now)
    }

    /// Carries out everything due up to and including `to`.
    pub fn advance(&mut self, to: Frame) -> Vec<Action> {
        self.settle(to)
    }

    pub fn status(&self, now: Frame) -> Vec<Status> {
        self.runs
            .iter()
            .map(|r| {
                let at = match r.state {
                    State::Paused { since } => since,
                    State::Held { left } => r.at.saturating_sub(left),
                    _ => now,
                };
                Status {
                    run: r.id,
                    cue: r.cue,
                    state: match r.state {
                        _ if r.stopped.is_some() => "stopping",
                        State::Waiting => "waiting",
                        State::Playing => "playing",
                        State::Paused { .. } | State::Held { .. } => "paused",
                    },
                    elapsed: if at < r.at {
                        -seconds(r.at - at, self.rate)
                    } else {
                        seconds(at - r.at, self.rate)
                    },
                    left: r.end.map(|e| seconds(e.saturating_sub(at), self.rate)),
                    inside: r.parent,
                }
            })
            .collect()
    }

    fn settle(&mut self, to: Frame) -> Vec<Action> {
        while let Some((at, event, id)) = self.next_event().filter(|&(at, ..)| at <= to) {
            match event {
                Event::Begin => self.begin(id, at),
                Event::Handover => self.hand_over(id, at),
                Event::End => self.finish(id, at, true),
                Event::Stopped => self.finish(id, at, false),
            }
        }
        std::mem::take(&mut self.out)
    }

    fn next_event(&self) -> Option<(Frame, Event, Voice)> {
        self.runs
            .iter()
            .filter_map(|r| {
                let next = match r.state {
                    State::Waiting => (r.at, Event::Begin),
                    State::Playing => [
                        r.handover.map(|at| (at, Event::Handover)),
                        r.end.map(|at| (at, Event::End)),
                        r.stopped.map(|at| (at, Event::Stopped)),
                    ]
                    .into_iter()
                    .flatten()
                    .min()?,
                    _ => return None,
                };
                Some((next.0, next.1, r.id))
            })
            .min_by_key(|&(at, _, id)| (at, id))
    }

    fn ids(&self) -> Vec<Voice> {
        self.runs.iter().map(|r| r.id).collect()
    }

    fn run(&self, id: Voice) -> Option<&Run> {
        self.runs.iter().find(|r| r.id == id)
    }

    fn run_mut(&mut self, id: Voice) -> Option<&mut Run> {
        self.runs.iter_mut().find(|r| r.id == id)
    }

    fn runs_of(&self, cue: Id) -> Vec<Voice> {
        let of = self.runs.iter().filter(|r| r.cue == cue);
        of.map(|r| r.id).collect()
    }

    /// Every run inside a group, at any depth.
    fn inside(&self, group: Voice) -> Vec<Voice> {
        let mut found = vec![group];
        let mut next = 0;
        while next < found.len() {
            let parent = found[next];
            let children = self.runs.iter().filter(|r| r.parent == Some(parent));
            found.extend(children.map(|r| r.id));
            next += 1;
        }
        found.remove(0);
        found
    }

    fn begin_from_outside(&mut self, cue: Id, now: Frame, chain: bool) {
        let show = self.show.clone();
        let Some(cue) = show.cue(cue).and_then(entered) else {
            return;
        };
        let Some(place) = show.place(cue.id) else {
            return;
        };
        let running = self.runs_of(cue.id);
        let paused = |r: &Run| matches!(r.state, State::Paused { .. } | State::Held { .. });
        if running.iter().any(|&id| self.run(id).is_some_and(paused)) {
            for id in running {
                self.resume_run(id, now);
            }
            return;
        }
        self.spawn(place, now + frames(cue.delay, self.rate), None, chain);
    }

    /// Lines up a cue to begin at `at`, and any that start with it.
    fn spawn(&mut self, place: Place, at: Frame, parent: Option<Voice>, chain: bool) -> Voice {
        let cue = place.cue();
        let id = self.next_run;
        self.next_run += 1;
        self.runs.push(Run {
            id,
            cue: cue.id,
            parent,
            chain,
            at,
            state: State::Waiting,
            end: None,
            handover: None,
            stopped: None,
            fade_in: false,
            body: Body::Timed,
        });
        if let Some(next) = place
            .next()
            .filter(|n| chain && n.starts_on() == StartOn::With)
        {
            let wait = frames(next.cue().gap + next.cue().delay, self.rate);
            self.spawn(next, at + wait, parent, chain);
        }
        id
    }

    fn begin(&mut self, id: Voice, now: Frame) {
        let show = self.show.clone();
        let Some(run) = self.run_mut(id) else { return };
        run.state = State::Playing;
        run.end = Some(now);
        let (cue_id, parent) = (run.cue, run.parent);
        let Some(cue) = show.cue(cue_id) else { return };

        let earlier: Vec<_> = self.runs_of(cue_id);
        let earlier: Vec<_> = earlier
            .into_iter()
            .filter(|&other| other != id && self.run(other).is_some_and(|r| r.stopped.is_none()))
            .filter(|&other| self.run(other).is_some_and(|r| r.state != State::Waiting))
            // A playlist of one cue crossfades into itself.
            .filter(|&other| {
                parent.is_none() || self.run(other).is_some_and(|r| r.parent != parent)
            })
            .collect();
        if !earlier.is_empty() {
            if cue.again != Again::Ignore {
                for other in earlier {
                    self.stop_run(other, now, 0);
                }
            }
            if cue.again != Again::Restart {
                self.drop_run(id);
                return;
            }
        }
        if !self.is_armed(cue) {
            return;
        }
        match &cue.kind {
            Kind::Audio(_) | Kind::Video(_) => self.begin_media(id, cue, now),
            Kind::Group(group) => self.begin_group(id, cue, group, now),
            Kind::Fade(fade) => self.begin_fade(id, fade, now),
            Kind::Wait { seconds } => {
                let end = now + frames(*seconds, self.rate);
                self.run_mut(id).unwrap().end = Some(end);
            }
            Kind::Start { target } => {
                if let Some(target) = *target {
                    self.begin_from_outside(target, now, true);
                }
            }
            Kind::Stop { target, over } => {
                let fade = frames(*over, self.rate);
                match *target {
                    Some(target) => self.stop_cue(target, now, fade),
                    None => self.stop_others(id, now, fade),
                }
                if let Some(run) = self.run_mut(id) {
                    run.end = Some(now + fade);
                }
            }
            Kind::Pause { target } => {
                for run in target.map(|t| self.runs_of(t)).unwrap_or_default() {
                    self.pause_run(run, now);
                }
                self.release_fades();
            }
            Kind::Leave { target, stop } => {
                let ends = target.map(|t| self.runs_of(t)).unwrap_or_default();
                let ends: Vec<_> = ends
                    .into_iter()
                    .filter_map(|run| self.leave_loop(run, now, *stop))
                    .collect();
                if let Some(end) = ends.into_iter().max() {
                    self.run_mut(id).unwrap().end = Some(end);
                }
            }
            Kind::GoTo { target } => {
                if let Some(place) = target.and_then(|t| show.place(t)) {
                    self.playheads.insert(place.list, *target);
                }
            }
            Kind::Arm { target } => self.arming.extend(target.map(|t| (t, true))),
            Kind::Disarm { target } => self.arming.extend(target.map(|t| (t, false))),
            Kind::Osc { to, address, args } => self.out.push(Action::Osc {
                at: now,
                to: to.clone(),
                address: address.clone(),
                args: args.clone(),
            }),
            Kind::Midi {
                port,
                message,
                channel,
                number,
                value,
            } => self.out.push(Action::Midi {
                at: now,
                port: port.clone(),
                message: *message,
                channel: *channel,
                number: *number,
                value: *value,
            }),
            Kind::Memo => (),
        }
    }

    fn begin_media(&mut self, id: Voice, cue: &Cue, now: Frame) {
        let (Some(file), Some(region)) = (cue.file(), plan::region(cue)) else {
            return;
        };
        let Some(&media) = self.library.get(file) else {
            return;
        };
        let plan = plan::plan(region, media, self.rate);
        let end = plan::length(&plan).map(|n| now + n);
        let sound = media.channels > 0;
        let picture = matches!(cue.kind, Kind::Video(_));
        let rate = self.rate;
        let group = self.run(id).and_then(|r| r.parent);
        let overlap = self.crossfade_of(group);
        let blend = self.run(id).filter(|r| r.fade_in).and(overlap);

        if sound {
            let levels = match &cue.kind {
                Kind::Audio(a) => a.levels.clone(),
                Kind::Video(v) => v.levels.clone(),
                _ => unreachable!(),
            };
            let start = Sound::Start {
                at: now,
                file: file.clone(),
                plan: plan.clone(),
                levels,
                fade_in: frames(region.fade_in, rate),
                fade_out: frames(region.fade_out, rate),
            };
            self.out.push(Action::Sound(id, start));
            if let Some(over) = blend {
                self.blend(id, now, 0, SILENCE);
                self.blend(id, now, over, 0.0);
            }
        }
        if let Kind::Video(video) = &cue.kind {
            let start = Picture::Start {
                at: now,
                file: file.clone(),
                plan: plan.clone(),
                opacity: video.opacity,
                fit: video.fit,
                fade_in: blend.unwrap_or(0).max(frames(region.fade_in, rate)),
                fade_out: frames(region.fade_out, rate),
            };
            self.out.push(Action::Picture(id, start));
        }
        let run = self.run_mut(id).unwrap();
        run.end = end;
        run.body = Body::Media {
            plan,
            sound,
            picture,
        };
        self.set_handover(id);

        let trims = self.trims(id);
        let left = trims.iter().map(|t| t.left(now)).max().unwrap_or(0);
        let level: f64 = trims.iter().map(|t| t.level(now)).sum();
        if sound && (level != 0.0 || left > 0) {
            self.trim(id, now, 0, Curve::Linear, level);
        }
        if sound && left > 0 {
            let to = trims.iter().map(|t| t.to).sum();
            self.trim(id, now, left, Curve::Linear, to);
        }
    }

    fn begin_group(&mut self, id: Voice, cue: &Cue, group: &GroupCue, now: Frame) {
        let place = |index| Place {
            list: 0,
            parent: Some(cue),
            siblings: &group.cues,
            index,
        };
        let run = self.run_mut(id).unwrap();
        run.end = None;
        run.body = Body::Group(Group {
            pass_began: now,
            ..Group::default()
        });
        match group.mode {
            GroupMode::Timeline => {
                for (index, child) in group.cues.iter().enumerate() {
                    let at = now + frames(child.delay, self.rate);
                    self.spawn(place(index), at, Some(id), false);
                }
            }
            GroupMode::Sequence | GroupMode::StepThrough => {
                if let Some(first) = group.cues.first() {
                    let at = now + frames(first.delay, self.rate);
                    self.spawn(place(0), at, Some(id), true);
                }
            }
            GroupMode::Playlist => {
                let order = self.playing_order(group);
                if let Some(Body::Group(g)) = self.run_mut(id).map(|r| &mut r.body) {
                    g.order = order;
                }
                self.play_track(id, now, false);
            }
            GroupMode::Random => {
                if let Some(index) = self.choose(cue.id, group) {
                    let at = now + frames(group.cues[index].delay, self.rate);
                    self.spawn(place(index), at, Some(id), false);
                }
            }
        }
        if self.inside(id).is_empty() {
            self.run_mut(id).unwrap().end = Some(now);
        }
    }

    fn playing_order(&mut self, group: &GroupCue) -> Vec<Id> {
        let mut order: Vec<_> = group.cues.iter().map(|c| c.id).collect();
        if group.shuffle {
            for i in (1..order.len()).rev() {
                let other = self.pick(i + 1);
                order.swap(i, other);
            }
        }
        order
    }

    fn choose(&mut self, id: Id, group: &GroupCue) -> Option<usize> {
        let ready: Vec<_> = (0..group.cues.len())
            .filter(|&i| {
                let cue = &group.cues[i];
                self.is_armed(cue) && self.runs_of(cue.id).is_empty()
            })
            .collect();
        let had_turn = self.chosen.entry(id).or_default();
        let mut waiting = ready.clone();
        waiting.retain(|&i| !had_turn.contains(&group.cues[i].id));
        if waiting.is_empty() {
            had_turn.clear();
            waiting = ready;
        }
        if waiting.is_empty() {
            return None;
        }
        let index = waiting[self.pick(waiting.len())];
        let had_turn = self.chosen.entry(id).or_default();
        had_turn.insert(group.cues[index].id);
        Some(index)
    }

    /// Xorshift, which is plenty for choosing a cue.
    fn pick(&mut self, from: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random % from as u64) as usize
    }

    fn play_track(&mut self, group: Voice, now: Frame, fade_in: bool) {
        let show = self.show.clone();
        let Some(Body::Group(g)) = self.run(group).map(|r| &r.body) else {
            return;
        };
        let Some(place) = g.order.get(g.current).and_then(|&id| show.place(id)) else {
            return;
        };
        let at = now + frames(place.cue().delay, self.rate);
        let id = self.spawn(place, at, Some(group), false);
        let run = self.run_mut(id).unwrap();
        run.fade_in = fade_in;
        run.handover = Some(Frame::MAX);
    }

    fn crossfade_of(&self, group: Option<Voice>) -> Option<Frame> {
        let run = self.run(group?)?;
        match &self.show.cue(run.cue)?.kind {
            Kind::Group(g) if g.mode == GroupMode::Playlist => Some(frames(g.crossfade, self.rate)),
            _ => None,
        }
    }

    fn set_handover(&mut self, id: Voice) {
        let Some(run) = self.run(id) else { return };
        if run.handover.is_none() {
            return;
        }
        let overlap = self.crossfade_of(run.parent).unwrap_or(0);
        let handover = run
            .end
            .map_or(Frame::MAX, |end| end.saturating_sub(overlap).max(run.at));
        self.run_mut(id).unwrap().handover = Some(handover);
    }

    /// Moves a playlist on to its next cue.
    fn hand_over(&mut self, id: Voice, now: Frame) {
        let show = self.show.clone();
        let Some(run) = self.run_mut(id) else { return };
        run.handover = None;
        let (parent, end) = (run.parent, run.end.unwrap_or(now));
        let Some(parent) = parent else { return };
        let Some(Kind::Group(cue)) = self
            .run(parent)
            .and_then(|r| show.cue(r.cue))
            .map(|c| &c.kind)
        else {
            return;
        };
        let last = match &self.run(parent).unwrap().body {
            Body::Group(g) => g.current + 1 >= g.order.len(),
            _ => return,
        };
        if last && !cue.repeat {
            return;
        }
        let order = last.then(|| self.playing_order(cue));
        let Some(Body::Group(g)) = self.run_mut(parent).map(|r| &mut r.body) else {
            return;
        };
        g.current += 1;
        if let Some(order) = order {
            // A playlist whose cues take no time would otherwise repeat for ever within one frame.
            if now == g.pass_began {
                return;
            }
            g.order = order;
            g.current = 0;
            g.pass_began = now;
        }
        let overlap = end.saturating_sub(now);
        if overlap > 0 {
            self.blend(id, now, overlap, SILENCE);
        }
        self.play_track(parent, now, overlap > 0);
    }

    fn blend(&mut self, id: Voice, at: Frame, over: Frame, to: f64) {
        if matches!(self.run(id).map(|r| &r.body), Some(Body::Group(_))) {
            return;
        }
        let ramp = Ramp {
            at,
            frames: over,
            curve: Curve::EqualPower,
        };
        let to = vec![(Param::Blend, Change::To(to))];
        self.out.push(Action::Sound(id, Sound::Fade { ramp, to }));
    }

    fn begin_fade(&mut self, id: Voice, fade: &FadeCue, now: Frame) {
        let ramp = Ramp {
            at: now,
            frames: frames(fade.over, self.rate),
            curve: fade.curve,
        };
        self.run_mut(id).unwrap().end = Some(now + ramp.frames);
        let change = |db| match fade.relative {
            true => Change::By(db),
            false => Change::To(db),
        };
        for target in fade.target.map(|t| self.runs_of(t)).unwrap_or_default() {
            let Some(run) = self.run_mut(target) else {
                continue;
            };
            match &mut run.body {
                Body::Group(group) => {
                    if let Some(main) = fade.main {
                        let from = group.trim.level(now);
                        let to = if fade.relative { from + main } else { main };
                        group.trim = Trim {
                            from,
                            to: to.clamp(SILENCE, LOUDEST),
                            ramp: ramp.clone(),
                        };
                    }
                    for inner in self.inside(target) {
                        let Some(Body::Media { sound, picture, .. }) =
                            self.run(inner).map(|r| &r.body)
                        else {
                            continue;
                        };
                        let (sound, picture) = (*sound, *picture);
                        if sound && fade.main.is_some() {
                            let to = self.trims(inner).iter().map(|t| t.to).sum();
                            self.trim(inner, now, ramp.frames, ramp.curve, to);
                        }
                        if picture {
                            self.fade_picture(inner, fade, &ramp);
                        }
                    }
                }
                Body::Media { sound, picture, .. } => {
                    let (sound, picture) = (*sound, *picture);
                    let routes = fade.routes.iter().map(|r| {
                        let (input, output) = (r.input, r.output);
                        (Param::Route { input, output }, change(r.db))
                    });
                    let main = fade.main.map(|db| (Param::Main, change(db)));
                    let to: Vec<_> = main.into_iter().chain(routes).collect();
                    if sound && !to.is_empty() {
                        let ramp = ramp.clone();
                        self.out
                            .push(Action::Sound(target, Sound::Fade { ramp, to }));
                    }
                    if picture {
                        self.fade_picture(target, fade, &ramp);
                    }
                }
                Body::Timed => (),
            }
        }
    }

    fn fade_picture(&mut self, id: Voice, fade: &FadeCue, ramp: &Ramp) {
        let Some(to) = fade.opacity else { return };
        let fade = Picture::Fade {
            at: ramp.at,
            frames: ramp.frames,
            curve: ramp.curve,
            to,
            relative: fade.relative,
        };
        self.out.push(Action::Picture(id, fade));
    }

    /// The levels of every group a run is inside.
    fn trims(&self, id: Voice) -> Vec<Trim> {
        let mut trims = Vec::new();
        let mut outer = self.run(id).and_then(|r| r.parent);
        while let Some(run) = outer.and_then(|g| self.run(g)) {
            outer = run.parent;
            if let Body::Group(group) = &run.body {
                trims.push(group.trim.clone());
            }
        }
        trims
    }

    fn trim(&mut self, id: Voice, at: Frame, frames: Frame, curve: Curve, to: f64) {
        let ramp = Ramp { at, frames, curve };
        let to = vec![(Param::Trim, Change::To(to))];
        self.out.push(Action::Sound(id, Sound::Fade { ramp, to }));
    }

    fn follow_levels(&mut self, id: Voice, before: &Cue, after: &Cue, now: Frame) {
        let levels = |cue: &Cue| match &cue.kind {
            Kind::Audio(a) => Some(a.levels.clone()),
            Kind::Video(v) => Some(v.levels.clone()),
            _ => None,
        };
        let (Some(before), Some(after)) = (levels(before), levels(after)) else {
            return;
        };
        let mut to = Vec::new();
        if before.main != after.main {
            to.push((Param::Main, Change::To(after.main)));
        }
        let level = |levels: &Levels, r: &Route| {
            let same = |other: &&Route| (other.input, other.output) == (r.input, r.output);
            levels.routes.iter().find(same).map_or(SILENCE, |r| r.db)
        };
        for r in before.routes.iter().chain(&after.routes) {
            let db = level(&after, r);
            let route = Param::Route {
                input: r.input,
                output: r.output,
            };
            if db != level(&before, r) && !to.contains(&(route, Change::To(db))) {
                to.push((route, Change::To(db)));
            }
        }
        let playing = matches!(
            self.run(id).map(|r| &r.body),
            Some(Body::Media { sound: true, .. })
        );
        if playing && !to.is_empty() {
            let ramp = Ramp {
                at: now,
                frames: DECLICK * 4,
                curve: Curve::S,
            };
            self.out.push(Action::Sound(id, Sound::Fade { ramp, to }));
        }
    }

    /// Returns when the loop will be left.
    fn leave_loop(&mut self, id: Voice, now: Frame, stop: bool) -> Option<Frame> {
        let run = self.run_mut(id)?;
        if run.state != State::Playing || run.stopped.is_some() {
            return None;
        }
        let Body::Media {
            plan,
            sound,
            picture,
        } = &mut run.body
        else {
            return None;
        };
        let (after, mut played, mut rest) = plan::leave(plan, now.saturating_sub(run.at))?;
        if stop {
            rest.clear();
        }
        played.extend(&rest);
        let (sound, picture) = (*sound, *picture);
        *plan = played;
        run.end = plan::length(plan).map(|n| run.at + n);
        let leaves = run.at + after;
        if sound {
            let plan = rest.clone();
            self.out
                .push(Action::Sound(id, Sound::Splice { after, plan }));
        }
        if picture {
            let plan = rest;
            self.out
                .push(Action::Picture(id, Picture::Splice { after, plan }));
        }
        self.set_handover(id);
        Some(leaves)
    }

    fn finish(&mut self, id: Voice, now: Frame, by_itself: bool) {
        let show = self.show.clone();
        let Some(run) = self.run(id) else { return };
        let (cue, chain, parent) = (run.cue, run.chain && by_itself, run.parent);
        let hands_over = by_itself && run.handover.is_some();
        if by_itself
            && let Some(Kind::Fade(fade)) = show.cue(cue).map(|c| &c.kind)
            && fade.stop
            && let Some(target) = fade.target
        {
            self.stop_cue(target, now, 0);
        }
        if hands_over {
            self.hand_over(id, now);
        }
        self.runs.retain(|r| r.id != id);
        let next = show.place(cue).and_then(|p| p.next());
        if let Some(next) = next.filter(|n| chain && n.starts_on() == StartOn::After) {
            let wait = frames(next.cue().gap + next.cue().delay, self.rate);
            self.spawn(next, now + wait, parent, true);
        }
        self.close(parent, now, by_itself);
    }

    /// Ends a run that never got going, without anything following it.
    fn drop_run(&mut self, id: Voice) {
        let Some(run) = self.run(id) else { return };
        let (parent, at) = (run.parent, run.at);
        if run.handover.is_some() {
            self.hand_over(id, at);
        }
        self.runs.retain(|r| r.id != id);
        self.close(parent, at, true);
    }

    /// Finishes a group once nothing is left inside it.
    fn close(&mut self, group: Option<Voice>, now: Frame, by_itself: bool) {
        let Some(group) = group.and_then(|g| self.run(g)) else {
            return;
        };
        let (id, stopping) = (group.id, group.stopped.is_some());
        if self.inside(id).is_empty() {
            self.finish(id, now, by_itself && !stopping);
        }
    }

    fn stop_cue(&mut self, cue: Id, now: Frame, fade: Frame) {
        for id in self.runs_of(cue) {
            self.stop_run(id, now, fade);
        }
    }

    fn stop_others(&mut self, id: Voice, now: Frame, fade: Frame) {
        let mut spared = vec![id];
        while let Some(parent) = self.run(spared[spared.len() - 1]).and_then(|r| r.parent) {
            spared.push(parent);
        }
        for other in self.ids() {
            if !spared.contains(&other) {
                self.stop_run(other, now, fade);
            }
        }
    }

    fn stop_run(&mut self, id: Voice, now: Frame, fade: Frame) {
        let Some(run) = self.run_mut(id) else { return };
        let resting = matches!(run.state, State::Paused { .. });
        let fade = if resting { 0 } else { fade };
        let begun = !matches!(run.state, State::Waiting | State::Held { .. });
        let until = now.max(run.at) + fade.max(DECLICK);
        run.chain = false;
        run.handover = None;
        let sooner = run.stopped.is_none_or(|at| until < at);
        match &run.body {
            Body::Group(_) => {
                run.stopped = Some(Frame::MAX);
                run.state = State::Playing;
                for inner in self.inside(id) {
                    self.stop_run(inner, now, fade);
                }
                self.close(Some(id), now, false);
            }
            Body::Media { .. } if begun && !sooner => (),
            Body::Media { sound, picture, .. } if begun => {
                let (sound, picture) = (*sound, *picture);
                run.stopped = Some(until);
                run.state = State::Playing;
                if sound {
                    let stop = Sound::Stop { at: now, fade };
                    self.out.push(Action::Sound(id, stop));
                }
                if picture {
                    let stop = Picture::Stop { at: now, fade };
                    self.out.push(Action::Picture(id, stop));
                }
            }
            _ => {
                if begun {
                    self.hold_fade(id, now);
                }
                let parent = self.run(id).and_then(|r| r.parent);
                self.runs.retain(|r| r.id != id);
                self.close(parent, now, false);
            }
        }
    }

    /// A fade cue that is stopped leaves its target at the level it had reached.
    fn hold_fade(&mut self, id: Voice, now: Frame) {
        let show = self.show.clone();
        let cue = self.run(id).and_then(|r| show.cue(r.cue));
        if let Some(Kind::Fade(fade)) = cue.map(|c| &c.kind) {
            let mut hold = fade.clone();
            hold.over = 0.0;
            hold.relative = true;
            hold.main = hold.main.map(|_| 0.0);
            hold.opacity = hold.opacity.map(|_| 0.0);
            hold.routes.iter_mut().for_each(|r| r.db = 0.0);
            self.begin_fade(id, &hold, now);
        }
    }

    fn pause_run(&mut self, id: Voice, now: Frame) {
        let Some(run) = self.run_mut(id) else { return };
        match (&run.body, run.state) {
            (_, State::Waiting) => {
                let left = run.at.saturating_sub(now);
                run.state = State::Held { left };
            }
            (Body::Media { sound, picture, .. }, State::Playing) => {
                let (sound, picture, at) = (*sound, *picture, now.max(run.at));
                run.state = State::Paused {
                    since: at + DECLICK,
                };
                if sound {
                    self.out.push(Action::Sound(id, Sound::Pause { at }));
                }
                if picture {
                    self.out.push(Action::Picture(id, Picture::Pause { at }));
                }
            }
            (Body::Timed, State::Playing) => {
                run.state = State::Paused {
                    since: now + DECLICK,
                };
            }
            (Body::Group(_), State::Playing) => {
                run.state = State::Paused {
                    since: now + DECLICK,
                };
                for inner in self.inside(id) {
                    self.pause_run(inner, now);
                }
            }
            _ => (),
        }
    }

    /// A fade cannot rest while what it is fading plays on, so it carries on.
    fn release_fades(&mut self) {
        let show = self.show.clone();
        let playing: HashSet<Id> = self
            .runs
            .iter()
            .filter(|r| r.state == State::Playing)
            .map(|r| r.cue)
            .collect();
        for run in &mut self.runs {
            let target = match show.cue(run.cue).map(|c| &c.kind) {
                Some(Kind::Fade(fade)) => fade.target,
                _ => None,
            };
            if matches!(run.state, State::Paused { .. })
                && target.is_some_and(|t| playing.contains(&t))
            {
                run.state = State::Playing;
            }
        }
    }

    fn resume_run(&mut self, id: Voice, now: Frame) {
        let Some(run) = self.run_mut(id) else { return };
        let since = match run.state {
            State::Held { left } => {
                run.at = now + left;
                run.state = State::Waiting;
                return;
            }
            State::Paused { since } => since,
            _ => return,
        };
        let at = now.max(since);
        let shift = at - since;
        run.state = State::Playing;
        run.at += shift;
        for time in [&mut run.end, &mut run.handover, &mut run.stopped] {
            *time = time.map(|t| t.saturating_add(shift));
        }
        match &run.body {
            Body::Media { sound, picture, .. } => {
                let (sound, picture) = (*sound, *picture);
                if sound {
                    self.out.push(Action::Sound(id, Sound::Resume { at }));
                }
                if picture {
                    self.out.push(Action::Picture(id, Picture::Resume { at }));
                }
            }
            Body::Group(_) => {
                for inner in self.inside(id) {
                    self.resume_run(inner, now);
                }
            }
            Body::Timed => (),
        }
    }
}

/// The cue that starting this one really starts: a step-through group has nothing of its own.
fn entered(cue: &Cue) -> Option<&Cue> {
    let mut cue = cue;
    while cue.is_step_through() {
        cue = cue.children().first()?;
    }
    Some(cue)
}
