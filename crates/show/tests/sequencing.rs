//! Shows are built from a few lines and played by asking for the time to move on. The rate is
//! 1000, so a frame is a millisecond.

use std::path::PathBuf;
use std::sync::Arc;

use wyvern_live_show::plan::{Library, Media};
use wyvern_live_show::sequencer::Sequencer;
use wyvern_live_show::*;

const RATE: u32 = 1000;
const LIST: Id = 1;

/// An audio cue lasting this many milliseconds. Its id is its number.
fn audio(id: Id, length: Frame) -> Cue {
    let file = Some(PathBuf::from(format!("{length}.wav")));
    let cue = AudioCue {
        file,
        ..AudioCue::default()
    };
    Cue::new(id, Kind::Audio(cue))
}

fn with(delay: f64, cue: Cue) -> Cue {
    Cue {
        start: StartOn::With,
        delay,
        ..cue
    }
}

fn after(delay: f64, cue: Cue) -> Cue {
    Cue {
        start: StartOn::After,
        delay,
        ..cue
    }
}

fn delayed(delay: f64, cue: Cue) -> Cue {
    Cue { delay, ..cue }
}

fn group(id: Id, mode: GroupMode, cues: Vec<Cue>) -> Cue {
    let group = GroupCue {
        mode,
        cues,
        ..GroupCue::default()
    };
    Cue::new(id, Kind::Group(group))
}

fn playlist(id: Id, cues: Vec<Cue>, change: impl Fn(&mut GroupCue)) -> Cue {
    let mut cue = group(id, GroupMode::Playlist, cues);
    if let Kind::Group(g) = &mut cue.kind {
        change(g);
    }
    cue
}

fn fade(id: Id, target: Id, change: impl Fn(&mut FadeCue)) -> Cue {
    let mut fade = FadeCue {
        target: Some(target),
        over: 1.0,
        main: Some(-10.0),
        ..FadeCue::default()
    };
    change(&mut fade);
    Cue::new(id, Kind::Fade(fade))
}

fn vamp(id: Id) -> Cue {
    let mut cue = audio(id, 1000);
    if let Kind::Audio(a) = &mut cue.kind {
        a.region.loops = vec![Loop {
            from: 0.2,
            to: 0.5,
            times: None,
        }];
    }
    cue
}

fn library(show: &Show) -> Library {
    let mut library = Library::new();
    for file in show.cues().iter().filter_map(|c| c.file()) {
        let frames = file.file_stem().unwrap().to_str().unwrap().parse().unwrap();
        let media = Media {
            frames,
            channels: 2,
            still: false,
        };
        library.insert(file.clone(), media);
    }
    library
}

struct Stage {
    show: Show,
    sequencer: Sequencer,
    now: Frame,
    done: Vec<Action>,
}

fn stage(cues: Vec<Cue>) -> Stage {
    let mut show = Show::default();
    show.lists[0].cues = cues;
    let library = Arc::new(library(&show));
    Stage {
        sequencer: Sequencer::new(Arc::new(show.clone()), library, RATE, 7),
        show,
        now: 0,
        done: Vec::new(),
    }
}

impl Stage {
    fn go(&mut self) -> &mut Self {
        let (_, actions) = self.sequencer.go(LIST, self.now);
        self.done.extend(actions);
        self
    }

    fn act(&mut self, act: impl Fn(&mut Sequencer, Frame) -> Vec<Action>) -> &mut Self {
        let actions = act(&mut self.sequencer, self.now);
        self.done.extend(actions);
        self
    }

    /// In uneven steps, as a real clock would give.
    fn until(&mut self, to: Frame) -> &mut Self {
        while self.now < to {
            self.now = (self.now + 7 + self.now % 5).min(to);
            let actions = self.sequencer.advance(self.now);
            self.done.extend(actions);
        }
        self
    }

    /// When each sound started, by the length that names its file.
    fn starts(&self) -> Vec<(Frame, String)> {
        let starts = self.done.iter().filter_map(|a| match a {
            Action::Sound(_, Sound::Start { at, file, .. }) => {
                Some((*at, file.file_stem()?.to_str()?.to_string()))
            }
            _ => None,
        });
        starts.collect()
    }

    fn sounds(&self) -> Vec<&Sound> {
        let sounds = self.done.iter().filter_map(|a| match a {
            Action::Sound(_, s) => Some(s),
            _ => None,
        });
        sounds.collect()
    }

    fn standing_by(&self) -> Option<Id> {
        self.sequencer.playhead(LIST)
    }

    fn running(&self) -> Vec<Id> {
        let status = self.sequencer.status(self.now);
        status.iter().map(|s| s.cue).collect()
    }
}

fn at(times: &[(Frame, Frame)]) -> Vec<(Frame, String)> {
    times.iter().map(|&(t, f)| (t, f.to_string())).collect()
}

#[test]
fn go_starts_the_whole_sequence_and_moves_past_it() {
    let mut s = stage(vec![
        audio(2, 1000),
        with(0.25, audio(3, 500)),
        after(0.1, audio(4, 300)),
        audio(5, 200),
    ]);
    s.go().until(5000);
    // 4 follows 3, which starts at 250 and ends at 750.
    assert_eq!(s.starts(), at(&[(0, 1000), (250, 500), (850, 300)]));
    assert_eq!(s.standing_by(), Some(5));
}

#[test]
fn each_with_counts_from_the_one_before() {
    let mut s = stage(vec![
        delayed(0.5, audio(2, 100)),
        with(1.0, audio(3, 200)),
        with(1.0, audio(4, 300)),
    ]);
    s.go().until(5000);
    assert_eq!(s.starts(), at(&[(500, 100), (1500, 200), (2500, 300)]));
}

#[test]
fn waits_shown_separately_add_up() {
    let second = Cue {
        gap: 0.4,
        ..with(0.3, audio(3, 200))
    };
    let mut s = stage(vec![audio(2, 100), second]);
    s.go().until(2000);
    assert_eq!(s.starts(), at(&[(0, 100), (700, 200)]));
}

#[test]
fn stopping_a_cue_does_not_set_off_what_follows_it() {
    let mut s = stage(vec![audio(2, 1000), after(0.0, audio(3, 500))]);
    s.go()
        .until(400)
        .act(|q, now| q.stop(2, now, 0.0))
        .until(3000);
    assert_eq!(s.starts(), at(&[(0, 1000)]));
    assert!(s.sequencer.is_idle());
}

#[test]
fn a_disarmed_or_missing_cue_does_not_break_the_chain() {
    let mut disarmed = audio(2, 1000);
    disarmed.armed = false;
    let missing = Cue::new(3, Kind::Audio(AudioCue::default()));
    let mut s = stage(vec![
        delayed(0.2, disarmed),
        after(0.0, missing),
        after(0.0, audio(4, 300)),
    ]);
    s.go().until(2000);
    assert_eq!(s.starts(), at(&[(200, 300)]));
}

#[test]
fn a_trigger_plays_the_sequence_but_leaves_the_playhead() {
    let mut s = stage(vec![audio(2, 100), audio(3, 200), with(0.0, audio(4, 300))]);
    s.act(|q, now| q.start(3, now)).until(1000);
    assert_eq!(s.starts(), at(&[(0, 200), (0, 300)]));
    assert_eq!(s.standing_by(), Some(2));
}

#[test]
fn a_preview_plays_one_cue_alone() {
    let mut s = stage(vec![audio(2, 100), after(0.0, audio(3, 200))]);
    s.act(|q, now| q.preview(2, now)).until(1000);
    assert_eq!(s.starts(), at(&[(0, 100)]));
}

#[test]
fn a_running_cue_is_started_again_only_as_it_asks() {
    for (again, starts, left) in [
        (Again::Ignore, vec![(0, 1000)], vec![2]),
        (Again::Restart, vec![(0, 1000), (400, 1000)], vec![2]),
        (Again::Stop, vec![(0, 1000)], vec![]),
    ] {
        let mut cue = audio(2, 1000);
        cue.again = again;
        let mut s = stage(vec![cue]);
        s.go().until(400).act(|q, now| q.start(2, now)).until(900);
        assert_eq!(s.starts(), at(&starts), "{again:?}");
        assert_eq!(s.running(), left, "{again:?}");
    }
}

#[test]
fn go_guard_ignores_a_double_press() {
    let mut s = stage(vec![audio(2, 100), audio(3, 200)]);
    s.show.go_guard = 0.5;
    let show = Arc::new(s.show.clone());
    let library = Arc::new(library(&show));
    s.act(|q, now| q.edit(show.clone(), library.clone(), now));
    s.go().until(499).go().until(500).go().until(1000);
    assert_eq!(s.starts(), at(&[(0, 100), (500, 200)]));
}

#[test]
fn a_timeline_starts_together_and_lasts_as_long_as_its_longest() {
    let children = vec![audio(3, 300), delayed(0.5, audio(4, 600)), audio(5, 100)];
    let mut s = stage(vec![
        delayed(0.1, group(2, GroupMode::Timeline, children)),
        after(0.0, audio(6, 50)),
        audio(7, 70),
    ]);
    s.go().until(4000);
    let expected = [(100, 300), (100, 100), (600, 600), (1200, 50)];
    assert_eq!(s.starts(), at(&expected));
    assert_eq!(s.standing_by(), Some(7));
}

#[test]
fn a_step_through_group_is_walked_by_go() {
    let children = vec![audio(3, 300), with(0.0, audio(4, 400)), audio(5, 500)];
    let mut s = stage(vec![
        group(2, GroupMode::StepThrough, children),
        audio(6, 600),
    ]);
    s.go();
    assert_eq!(s.starts(), at(&[(0, 300), (0, 400)]));
    assert_eq!(s.standing_by(), Some(5));
    s.go();
    assert_eq!(s.standing_by(), Some(6));
    s.go();
    assert_eq!(s.standing_by(), None);
}

#[test]
fn a_sequence_group_runs_by_itself_while_go_moves_on() {
    let children = vec![audio(3, 300), after(0.0, audio(4, 400)), audio(5, 500)];
    let mut s = stage(vec![group(2, GroupMode::Sequence, children), audio(6, 600)]);
    s.go();
    assert_eq!(s.standing_by(), Some(6));
    s.until(100).go().until(3000);
    assert_eq!(s.starts(), at(&[(0, 300), (100, 600), (300, 400)]));
}

#[test]
fn a_random_group_gives_every_cue_a_turn() {
    let children = (3..8).map(|id| audio(id, Frame::from(id) * 10)).collect();
    let mut s = stage(vec![group(2, GroupMode::Random, children)]);
    for _ in 0..10 {
        s.act(|q, now| q.start(2, now));
        s.until(s.now + 200);
    }
    let names: Vec<_> = s.starts().into_iter().map(|(_, n)| n).collect();
    for round in names.chunks(5) {
        let mut round = round.to_vec();
        round.sort();
        assert_eq!(round, ["30", "40", "50", "60", "70"]);
    }
}

#[test]
fn a_playlist_crossfades_and_repeats() {
    let tracks = vec![audio(3, 1000), audio(4, 800)];
    let mut s = stage(vec![playlist(2, tracks, |g| {
        g.repeat = true;
        g.crossfade = 0.2;
    })]);
    s.go().until(2500);
    let expected = [(0, 1000), (800, 800), (1400, 1000), (2200, 800)];
    assert_eq!(s.starts(), at(&expected));
    let blends = s.sounds().into_iter().filter_map(|s| match s {
        Sound::Fade { ramp, to } if to[0].0 == Param::Blend && ramp.frames > 0 => {
            Some((ramp.at, ramp.frames, to[0].1))
        }
        _ => None,
    });
    let blends: Vec<_> = blends.take(2).collect();
    let out = (800, 200, Change::To(SILENCE));
    assert_eq!(blends, [out, (800, 200, Change::To(0.0))]);
}

#[test]
fn a_playlist_of_one_can_crossfade_into_itself() {
    let mut s = stage(vec![playlist(2, vec![audio(3, 1000)], |g| {
        g.repeat = true;
        g.crossfade = 0.1;
    })]);
    s.go().until(2000);
    assert_eq!(s.starts(), at(&[(0, 1000), (900, 1000), (1800, 1000)]));
}

#[test]
fn a_repeating_playlist_that_takes_no_time_ends() {
    let memos = vec![Cue::new(3, Kind::Memo), Cue::new(4, Kind::Memo)];
    let mut s = stage(vec![playlist(2, memos, |g| g.repeat = true)]);
    s.go().until(10);
    assert!(s.sequencer.is_idle());
}

#[test]
fn a_shuffled_playlist_plays_everything_once_a_pass() {
    let tracks = (3..9).map(|id| audio(id, Frame::from(id) * 10)).collect();
    let mut s = stage(vec![playlist(2, tracks, |g| g.shuffle = true)]);
    s.go().until(2000);
    let mut names: Vec<_> = s.starts().into_iter().map(|(_, n)| n).collect();
    assert_ne!(names, ["30", "40", "50", "60", "70", "80"]);
    names.sort();
    assert_eq!(names, ["30", "40", "50", "60", "70", "80"]);
}

#[test]
fn leaving_a_vamp_places_the_next_cue_at_the_end_of_the_pass() {
    let leave = Kind::Leave {
        target: Some(2),
        stop: false,
    };
    let mut s = stage(vec![vamp(2), Cue::new(3, leave), after(0.0, audio(4, 50))]);
    // 200 of lead-in and passes of 300, so the third pass ends at 1100.
    s.go().until(900).go().until(3000);
    assert_eq!(s.starts(), at(&[(0, 1000), (1100, 50)]));
    let rest = Segment {
        from: 500,
        to: 1000,
        times: Some(1),
    };
    let splice = Sound::Splice {
        after: 1100,
        plan: vec![rest],
    };
    assert!(s.sounds().contains(&&splice));
    assert!(s.sequencer.is_idle());
}

#[test]
fn leaving_can_stop_the_vamp_instead() {
    let leave = Kind::Leave {
        target: Some(2),
        stop: true,
    };
    let mut s = stage(vec![vamp(2), Cue::new(3, leave)]);
    s.go().until(900).go().until(1099);
    assert_eq!(s.running(), [2, 3]);
    s.until(1100);
    assert!(s.sequencer.is_idle());
}

#[test]
fn a_pause_holds_everything_still_to_come() {
    let mut s = stage(vec![
        audio(2, 1000),
        with(0.6, audio(3, 500)),
        after(0.0, audio(4, 50)),
    ]);
    s.go().until(300).act(|q, now| q.pause_all(now)).until(5300);
    assert_eq!(s.starts(), at(&[(0, 1000)]));
    s.act(|q, now| q.resume_all(now)).until(9000);
    // 3 had 300 to go when paused, and 4 follows it as usual.
    assert_eq!(s.starts(), at(&[(0, 1000), (5600, 500), (6100, 50)]));
}

#[test]
fn starting_a_paused_cue_resumes_it() {
    let mut s = stage(vec![audio(2, 1000)]);
    s.go().until(500).act(|q, now| q.pause(2, now)).until(2000);
    s.act(|q, now| q.start(2, now));
    assert!(s.sounds().contains(&&Sound::Resume { at: 2000 }));
    // It played on for DECLICK after the pause, so it has 260 left.
    s.until(2259);
    assert_eq!(s.running(), [2]);
    s.until(2260);
    assert!(s.sequencer.is_idle());
}

#[test]
fn stop_all_fades_then_cuts() {
    let mut s = stage(vec![audio(2, 60_000), with(30.0, audio(3, 500))]);
    s.go().until(1000).act(Sequencer::stop_all);
    // What had not started never will.
    assert_eq!(s.running(), [2]);
    s.until(2000).act(Sequencer::stop_all).until(2000 + DECLICK);
    assert!(s.sequencer.is_idle());
    let stops: Vec<_> = s
        .sounds()
        .into_iter()
        .filter(|s| matches!(s, Sound::Stop { .. }))
        .collect();
    let fade = Sound::Stop {
        at: 1000,
        fade: 3000,
    };
    assert_eq!(stops, [&fade, &Sound::Stop { at: 2000, fade: 0 }]);
    s.until(60_000);
    assert_eq!(s.starts().len(), 1);
}

#[test]
fn stop_all_still_fades_when_a_stop_cue_is_already_at_work() {
    let stop = Kind::Stop {
        target: Some(2),
        over: 5.0,
    };
    let mut s = stage(vec![
        audio(2, 60_000),
        with(0.0, audio(3, 50_000)),
        Cue::new(4, stop),
    ]);
    s.go().until(100).go().until(200).act(Sequencer::stop_all);
    let fade = Sound::Stop {
        at: 200,
        fade: 3000,
    };
    assert!(s.sounds().contains(&&fade));
    assert!(!s.sounds().contains(&&Sound::Stop { at: 200, fade: 0 }));
}

#[test]
fn a_stop_cue_for_everything_spares_what_comes_after_it() {
    let stop = Kind::Stop {
        target: None,
        over: 0.5,
    };
    let mut s = stage(vec![
        audio(2, 9000),
        Cue::new(3, stop),
        after(0.0, audio(4, 100)),
    ]);
    s.go().until(1000).go().until(3000);
    assert_eq!(s.starts(), at(&[(0, 9000), (1500, 100)]));
}

#[test]
fn a_fade_can_stop_its_target_and_carry_on() {
    let mut s = stage(vec![
        audio(2, 9000),
        fade(3, 2, |f| f.stop = true),
        after(0.0, audio(4, 100)),
    ]);
    s.go().until(500).go().until(1500 + DECLICK);
    assert_eq!(s.starts(), at(&[(0, 9000), (1500, 100)]));
    assert_eq!(s.running(), Vec::<Id>::new());
}

#[test]
fn a_fade_that_is_stopped_holds_the_level_it_reached() {
    let mut s = stage(vec![audio(2, 9000), fade(3, 2, |_| ())]);
    s.go()
        .until(100)
        .go()
        .until(600)
        .act(|q, now| q.stop(3, now, 0.0));
    let hold = Sound::Fade {
        ramp: Ramp {
            at: 600,
            frames: 0,
            curve: Curve::S,
        },
        to: vec![(Param::Main, Change::By(0.0))],
    };
    assert_eq!(s.sounds().last(), Some(&&hold));
}

#[test]
fn cues_joining_a_faded_group_take_its_level() {
    let tracks = vec![audio(3, 1000), audio(4, 1000)];
    let mut s = stage(vec![
        playlist(2, tracks, |_| ()),
        fade(5, 2, |f| {
            f.over = 0.4;
            f.main = Some(-20.0);
        }),
    ]);
    s.go().until(100).go().until(1500);
    let trims: Vec<_> = s
        .sounds()
        .into_iter()
        .filter_map(|s| match s {
            Sound::Fade { ramp, to } if to[0].0 == Param::Trim => {
                Some((ramp.at, ramp.frames, to[0].1))
            }
            _ => None,
        })
        .collect();
    let level = Change::To(-20.0);
    assert_eq!(trims, [(100, 400, level), (1000, 0, level)]);
}

#[test]
fn a_cue_joining_halfway_through_a_group_fade_joins_the_fade() {
    let tracks = vec![audio(3, 300), audio(4, 1000)];
    let mut s = stage(vec![
        playlist(2, tracks, |_| ()),
        fade(5, 2, |f| {
            f.over = 0.4;
            f.main = Some(SILENCE);
            f.curve = Curve::Linear;
        }),
    ]);
    s.go().until(100).go().until(400);
    let joined: Vec<_> = s
        .sounds()
        .into_iter()
        .filter_map(|s| match s {
            Sound::Fade { ramp, to } if ramp.at == 300 => Some((ramp.frames, to[0].1)),
            _ => None,
        })
        .collect();
    // Halfway along the cube root of the amplitude is an eighth of the amplitude: -18.06 dB.
    let Change::To(level) = joined[0].1 else {
        panic!("{joined:?}")
    };
    assert_eq!(joined[0].0, 0);
    assert!((level + 18.06).abs() < 0.01, "{level}");
    assert_eq!(joined[1], (200, Change::To(SILENCE)));
}

#[test]
fn goto_arm_and_disarm_act_on_their_target() {
    let target = Some(2);
    let mut s = stage(vec![
        audio(2, 100),
        Cue::new(3, Kind::Disarm { target }),
        Cue::new(4, Kind::GoTo { target }),
        Cue::new(5, Kind::Arm { target }),
    ]);
    s.act(|q, now| q.start(3, now))
        .act(|q, now| q.start(4, now));
    assert_eq!(s.standing_by(), Some(2));
    s.go().until(100);
    assert!(s.starts().is_empty());
    s.act(|q, now| q.start(5, now))
        .act(|q, now| q.start(2, now));
    assert_eq!(s.starts().len(), 1);
}

#[test]
fn deleting_cues_stops_them_and_keeps_a_place_to_go_from() {
    let mut s = stage(vec![audio(2, 9000), audio(3, 200), audio(4, 300)]);
    s.go().until(100);
    assert_eq!(s.standing_by(), Some(3));
    s.show.lists[0].cues.drain(..2);
    let show = Arc::new(s.show.clone());
    let library = Arc::new(library(&show));
    s.act(|q, now| q.edit(show.clone(), library.clone(), now));
    assert_eq!(s.standing_by(), Some(4));
    s.until(100 + DECLICK);
    assert!(s.sequencer.is_idle());
}

#[test]
fn changing_a_level_changes_it_in_a_cue_that_is_playing() {
    let mut s = stage(vec![audio(2, 9000)]);
    s.go().until(100);
    if let Kind::Audio(a) = &mut s.show.lists[0].cues[0].kind {
        a.levels.main = -6.0;
    }
    let show = Arc::new(s.show.clone());
    let library = Arc::new(library(&show));
    s.act(|q, now| q.edit(show.clone(), library.clone(), now));
    let changed = |s: &&Sound| matches!(s, Sound::Fade { to, .. } if *to == [(Param::Main, Change::To(-6.0))]);
    assert!(s.sounds().iter().any(changed));
}

#[test]
fn previous_go_retraces_the_steps_of_go() {
    let children = vec![audio(3, 300), audio(4, 400)];
    let cues = vec![
        audio(2, 100),
        with(0.0, audio(5, 100)),
        group(6, GroupMode::StepThrough, children),
        audio(7, 100),
    ];
    let show = stage(cues).show;
    assert_eq!(show.previous_go(7), Some(4));
    assert_eq!(show.previous_go(4), Some(6));
    assert_eq!(show.previous_go(6), Some(2));
    assert_eq!(show.previous_go(5), Some(2));
    assert_eq!(show.previous_go(2), None);
}

#[test]
fn a_playlist_moves_on_from_any_kind_of_cue() {
    let mut disarmed = audio(4, 900);
    disarmed.armed = false;
    let inner = group(5, GroupMode::Timeline, vec![audio(6, 200), audio(7, 300)]);
    let tracks = vec![
        Cue::new(3, Kind::Wait { seconds: 0.5 }),
        disarmed,
        Cue::new(8, Kind::Audio(AudioCue::default())),
        inner,
        audio(9, 100),
    ];
    let mut s = stage(vec![playlist(2, tracks, |_| ()), after(0.0, audio(10, 50))]);
    s.go().until(3000);
    let expected = [(500, 200), (500, 300), (800, 100), (900, 50)];
    assert_eq!(s.starts(), at(&expected));
}

#[test]
fn a_vamp_that_has_been_paused_still_leaves_at_the_end_of_a_pass() {
    let mut s = stage(vec![vamp(2)]);
    // Paused at 300 it rests from 540, so resuming at 1540 moves everything 1000 later.
    s.go().until(300).act(|q, now| q.pause(2, now)).until(1540);
    s.act(|q, now| q.resume(2, now)).until(1700);
    let leave = Kind::Leave {
        target: Some(2),
        stop: false,
    };
    s.show.lists[0].cues.push(Cue::new(3, leave));
    let show = Arc::new(s.show.clone());
    let library = Arc::new(library(&show));
    s.act(|q, now| q.edit(show.clone(), library.clone(), now));
    s.act(|q, now| q.start(3, now));
    // 700 into the cue, the pass ends at 800 and the last 500 follow.
    let after = s.sounds().into_iter().find_map(|s| match s {
        Sound::Splice { after, .. } => Some(*after),
        _ => None,
    });
    assert_eq!(after, Some(800));
    s.until(2299);
    assert_eq!(s.running(), [2]);
    s.until(2300);
    assert!(s.sequencer.is_idle());
}

#[test]
fn a_group_whose_cues_are_stopped_does_not_set_off_what_follows_it() {
    let inner = group(2, GroupMode::Timeline, vec![audio(3, 1000)]);
    let mut s = stage(vec![inner, after(0.0, audio(4, 100))]);
    s.go()
        .until(200)
        .act(|q, now| q.stop(3, now, 0.0))
        .until(3000);
    assert_eq!(s.starts(), at(&[(0, 1000)]));
}
