use std::path::PathBuf;

use tempfile::TempDir;
use wyvern_live_engine::{Offline, prepare};
use wyvern_live_show::{
    Change, Curve, DECLICK, Feed, Frame, LOUDEST, Levels, Output, Param, Ramp, Route, SILENCE,
    Segment, Sound,
};

const RATE: u32 = 48_000;
const LONG: usize = 200_000;

struct Rig {
    engine: Offline,
    _dir: TempDir,
    file: PathBuf,
}

/// Left counts up exactly, and right is its negative.
fn count(frame: Frame) -> f32 {
    (frame + 1) as f32 / 262_144.0
}

fn rig_with(channels: u16, frames: usize, sample: impl Fn(Frame, u16) -> f32) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sound.wav");
    let spec = hound::WavSpec {
        channels,
        sample_rate: RATE,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut wav = hound::WavWriter::create(&file, spec).unwrap();
    for frame in 0..frames as Frame {
        for channel in 0..channels {
            wav.write_sample(sample(frame, channel)).unwrap();
        }
    }
    wav.finalize().unwrap();
    let mut engine = Offline::new(RATE, 2);
    let media = prepare(&file, RATE, &dir.path().join("cache")).unwrap();
    assert_eq!((media.frames, media.channels), (frames as u64, channels));
    engine.load(&file, media).unwrap();
    engine.set_outputs(&[feed(0, 0.0), feed(1, 0.0)]).unwrap();
    Rig {
        engine,
        _dir: dir,
        file,
    }
}

fn rig() -> Rig {
    rig_with(2, LONG, |frame, channel| match channel {
        0 => count(frame),
        _ => -count(frame),
    })
}

/// A steady 1.0, so that what comes out is the gain.
fn steady() -> Rig {
    rig_with(1, LONG, |_, _| 1.0)
}

fn feed(channel: u16, db: f64) -> Output {
    Output {
        name: String::new(),
        feeds: vec![Feed { channel, db }],
    }
}

fn route(input: u16, output: u16, db: f64) -> Route {
    Route { input, output, db }
}

fn segment(from: Frame, to: Frame, times: Option<u32>) -> Segment {
    Segment { from, to, times }
}

fn gain(db: f64) -> f32 {
    10f64.powf(db / 20.0) as f32
}

impl Rig {
    fn start(&self, at: Frame, plan: &[Segment]) -> Sound {
        Sound::Start {
            at,
            file: self.file.clone(),
            plan: plan.to_vec(),
            levels: Levels {
                main: 0.0,
                routes: vec![route(0, 0, 0.0)],
            },
            fade_in: 0,
            fade_out: 0,
        }
    }

    fn send(&mut self, sounds: Vec<Sound>) {
        let failed = self
            .engine
            .send(sounds.into_iter().map(|s| (1, s)).collect());
        assert!(failed.is_empty(), "{failed:?}");
    }

    fn left(&mut self, frames: usize, block: usize) -> Vec<f32> {
        let out = self.engine.render(frames, block);
        out.into_iter().step_by(2).collect()
    }
}

/// What a plan sounds like, frame by frame, in the file of `rig`.
fn expected(plan: &[Segment], frames: usize) -> Vec<f32> {
    let passes = plan
        .iter()
        .flat_map(|s| std::iter::repeat_n(s, s.times.map_or(frames, |t| t as usize)));
    let mut out: Vec<f32> = passes
        .flat_map(|s| s.from..s.to)
        .map(|f| if f < LONG as Frame { count(f) } else { 0.0 })
        .take(frames)
        .collect();
    out.resize(frames, 0.0);
    out
}

fn fade(at: Frame, frames: Frame, curve: Curve, to: &[(Param, Change)]) -> Sound {
    Sound::Fade {
        ramp: Ramp { at, frames, curve },
        to: to.to_vec(),
    }
}

#[test]
fn starts_on_its_frame_in_blocks_of_any_size() {
    for block in [1, 64, 333, 4096] {
        let mut rig = rig();
        rig.send(vec![rig.start(1000, &[segment(500, 900, Some(1))])]);
        let out = rig.left(2000, block);
        assert!(out[..1000].iter().all(|&s| s == 0.0));
        assert_eq!(
            out[1000..1400],
            expected(&[segment(500, 900, Some(1))], 400)
        );
        assert!(out[1400..].iter().all(|&s| s == 0.0));
    }
}

#[test]
fn loops_and_joins_to_the_sample_long_after_the_start() {
    let plans = [
        vec![
            segment(0, 700, Some(1)),
            segment(700, 1107, Some(9)),
            segment(1107, 9000, Some(1)),
        ],
        vec![segment(10, 30_000, Some(1)), segment(90, 100, None)],
        vec![
            segment(100, 90_000, Some(2)),
            segment(5, 6, Some(1)),
            segment(40, 50_000, None),
        ],
    ];
    for plan in plans {
        let mut rig = rig();
        rig.send(vec![rig.start(0, &plan)]);
        assert_eq!(rig.left(400_000, 512), expected(&plan, 400_000));
        assert_eq!(rig.engine.stats().underruns, 0);
    }
}

#[test]
fn past_the_end_of_the_file_is_silence_in_time() {
    let end = LONG as Frame;
    let plan = [
        segment(end - 1000, end + 150_000, Some(1)),
        segment(0, 500, Some(1)),
    ];
    let mut rig = rig();
    rig.send(vec![rig.start(0, &plan)]);
    assert_eq!(rig.left(152_000, 256), expected(&plan, 152_000));
    assert_eq!(rig.engine.stats().underruns, 0);
}

#[test]
fn splices_exactly_with_a_millisecond_to_go() {
    let mut rig = rig();
    let looped = [segment(0, 5000, None)];
    rig.send(vec![rig.start(0, &looped)]);
    let mut out = rig.left(64 * 780, 64);
    // 49 920 frames in, 80 before the end of the tenth pass.
    rig.send(vec![Sound::Splice {
        after: 50_000,
        plan: vec![segment(70_000, 170_000, Some(1))],
    }]);
    out.extend(rig.left(101_000, 64));
    let mut wanted = expected(&looped, 50_000);
    wanted.extend(expected(&[segment(70_000, 170_000, Some(1))], 100_920));
    assert_eq!(out, wanted);
    assert_eq!(rig.engine.stats().underruns, 0);
}

#[test]
fn splices_follow_one_another_and_later_ones_replace() {
    let mut rig = rig();
    let splice = |after, plan| Sound::Splice { after, plan };
    rig.send(vec![
        rig.start(0, &[segment(0, 100, None)]),
        splice(1000, vec![segment(9000, 9010, None)]),
        splice(2000, vec![segment(8000, 8010, None)]),
        splice(1500, vec![segment(7000, 7010, None)]),
        splice(1800, vec![]),
    ]);
    let mut wanted = expected(&[segment(0, 100, None)], 1000);
    wanted.extend(expected(&[segment(9000, 9010, None)], 500));
    wanted.extend(expected(&[segment(7000, 7010, None)], 300));
    wanted.resize(3000, 0.0);
    assert_eq!(rig.left(3000, 128), wanted);
}

#[test]
fn a_pause_holds_the_place_and_the_fades() {
    let mut rig = rig();
    let whole = segment(0, LONG as Frame, Some(1));
    rig.send(vec![
        rig.start(0, &[whole]),
        fade(
            5000,
            10_000,
            Curve::Linear,
            &[(Param::Trim, Change::To(-20.0))],
        ),
        Sound::Pause { at: 7000 },
        Sound::Resume { at: 9000 },
    ]);
    let paused = rig.left(30_000, 100);
    let mut same = self::rig();
    same.send(vec![
        same.start(0, &[whole]),
        fade(
            5000,
            10_000,
            Curve::Linear,
            &[(Param::Trim, Change::To(-20.0))],
        ),
    ]);
    let straight = same.left(30_000, 100);

    let d = DECLICK as usize;
    let rest = 7000 + d;
    assert_eq!(paused[..7000], straight[..7000]);
    assert!(paused[rest..9001].iter().all(|&s| s == 0.0));
    let shift = 9000 - rest;
    for i in 0..d {
        assert!(paused[7000 + i] <= straight[7000 + i]);
        assert!(paused[9000 + i] <= straight[rest + i]);
    }
    for i in 9000 + d..30_000 {
        assert!((paused[i] - straight[i - shift]).abs() < 1e-6, "{i}");
    }
}

#[test]
fn fades_end_on_the_target_at_the_frame_and_have_their_shapes() {
    let halfway = |low: f64, x: f64| (1.0 + (low - 1.0) * x).powi(3);
    let shapes = [
        (Curve::S, 0.5),
        (Curve::Linear, 0.5),
        (Curve::SlowStart, 0.25),
        (Curve::FastStart, 0.75),
    ];
    for to in [SILENCE, -20.0] {
        let target = if to == SILENCE { 0.0 } else { gain(to) };
        let check = |curve, middle: f64| {
            let mut rig = steady();
            rig.send(vec![
                rig.start(0, &[segment(0, 40_000, Some(1))]),
                fade(1000, 9600, curve, &[(Param::Main, Change::To(to))]),
            ]);
            let out = rig.left(20_000, 128);
            assert!(out[..=1000].iter().all(|&s| s == 1.0));
            assert!(
                out[1000..10_601]
                    .windows(2)
                    .all(|w| w[1] <= w[0] + 1e-6 && w[0] - w[1] < 2.5e-3)
            );
            assert!(out[10_599] > target);
            assert!(out[10_600..].iter().all(|&s| s == target), "{curve:?}");
            assert!((f64::from(out[5800]) - middle).abs() < 1e-4, "{curve:?}");
        };
        let low = f64::from(target);
        for (curve, x) in shapes {
            check(curve, halfway(low.cbrt(), x));
        }
        check(Curve::EqualPower, ((1.0 + low * low) / 2.0).sqrt());
    }
}

#[test]
fn a_new_fade_carries_on_from_where_the_old_one_was() {
    let mut rig = steady();
    rig.send(vec![
        rig.start(0, &[segment(0, 40_000, Some(1))]),
        fade(
            0,
            10_000,
            Curve::Linear,
            &[(Param::Main, Change::To(SILENCE))],
        ),
        fade(5000, 5000, Curve::Linear, &[(Param::Main, Change::To(0.0))]),
    ]);
    let out = rig.left(12_000, 128);
    assert!((out[5000] - 0.125).abs() < 1e-6);
    assert!(out.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-3));
    assert_eq!(out[10_000], 1.0);
}

#[test]
fn relative_fades_start_from_the_level_of_the_moment_and_clamp() {
    let run = |fades: Vec<Sound>| {
        let mut rig = steady();
        let mut all = vec![rig.start(0, &[segment(0, 40_000, Some(1))])];
        all.extend(fades);
        rig.send(all);
        *rig.left(20_000, 128).last().unwrap()
    };
    let by = |at, db| fade(at, 1000, Curve::S, &[(Param::Main, Change::By(db))]);
    let to = |at, db| fade(at, 1000, Curve::S, &[(Param::Main, Change::To(db))]);
    assert!((run(vec![to(100, -6.0), by(2000, -6.0)]) - gain(-12.0)).abs() < 1e-6);
    assert_eq!(run(vec![by(100, 50.0)]), gain(LOUDEST));
    assert_eq!(run(vec![by(100, 50.0), by(2000, -12.0)]), 1.0);
    assert_eq!(run(vec![by(100, -60.0)]), 0.0);
}

#[test]
fn trim_and_blend_multiply_the_main_level() {
    let mut rig = steady();
    let to = [
        (Param::Main, Change::To(-6.0)),
        (Param::Trim, Change::To(-10.0)),
        (Param::Blend, Change::To(-3.0)),
    ];
    rig.send(vec![
        rig.start(0, &[segment(0, 40_000, Some(1))]),
        fade(100, 1000, Curve::S, &to),
    ]);
    assert!((rig.left(2000, 128)[1500] - gain(-19.0)).abs() < 1e-6);
}

#[test]
fn a_level_set_before_the_first_frame_does_not_slide() {
    let mut rig = steady();
    rig.send(vec![
        rig.start(500, &[segment(0, 40_000, Some(1))]),
        fade(500, 0, Curve::S, &[(Param::Blend, Change::To(-20.0))]),
    ]);
    assert_eq!(rig.left(501, 128)[500], gain(-20.0));
}

#[test]
fn routes_and_feeds() {
    let mut rig = rig_with(2, LONG, |_, channel| [0.5, 0.25][usize::from(channel)]);
    let both = Output {
        name: "Both".into(),
        feeds: vec![
            Feed {
                channel: 0,
                db: -6.0,
            },
            Feed {
                channel: 1,
                db: 0.0,
            },
        ],
    };
    let outputs = [both, feed(1, 0.0), feed(9, 0.0)];
    rig.engine.set_outputs(&outputs).unwrap();
    let mut start = rig.start(1000, &[segment(0, 40_000, Some(1))]);
    if let Sound::Start { levels, .. } = &mut start {
        levels.routes = vec![route(0, 0, 0.0), route(1, 1, -20.0), route(7, 0, 0.0)];
    }
    rig.send(vec![
        start,
        fade(
            5000,
            1000,
            Curve::S,
            &[(
                Param::Route {
                    input: 1,
                    output: 0,
                },
                Change::To(0.0),
            )],
        ),
    ]);
    let out = rig.engine.render(8000, 128);
    let near = |frame: usize, left: f32, right: f32| {
        let (l, r) = (out[frame * 2], out[frame * 2 + 1]);
        assert!(
            (l - left).abs() < 1e-6 && (r - right).abs() < 1e-6,
            "{l} {r}"
        );
    };
    near(4000, 0.5 * gain(-6.0), 0.5 + 0.025);
    near(7000, 0.75 * gain(-6.0), 0.75 + 0.025);
    let meters = rig.engine.meters(3);
    assert!((meters[0] - 0.75).abs() < 1e-6 && (meters[1] - 0.025).abs() < 1e-6);
    assert_eq!(meters[2], 0.0);
    assert_eq!(rig.engine.meters(3), [0.0; 3]);

    // A change of feeds slides over instead of jumping.
    rig.engine
        .set_outputs(&[feed(0, 0.0), feed(1, 0.0)])
        .unwrap();
    let left = rig.left(1000, 128);
    assert!(left.windows(2).all(|w| (w[0] - w[1]).abs() < 0.01));
    assert!((left[999] - 0.75).abs() < 1e-6);
}

#[test]
fn a_stop_before_the_start_cancels_and_a_stop_after_it_fades() {
    let mut rig = steady();
    let whole = [segment(0, 40_000, Some(1))];
    rig.send(vec![
        rig.start(1000, &whole),
        Sound::Stop {
            at: 900,
            fade: 5000,
        },
    ]);
    assert!(rig.left(3000, 128).iter().all(|&s| s == 0.0));

    let mut rig = steady();
    rig.send(vec![
        rig.start(0, &whole),
        Sound::Stop {
            at: 900,
            fade: 5000,
        },
    ]);
    let out = rig.left(8000, 128);
    assert_eq!(out[900], 1.0);
    assert!(out[5899] > 0.0 && out[5899] < 1e-3);
    assert!(out[5900..].iter().all(|&s| s == 0.0));
}

#[test]
fn fades_in_from_the_start_and_out_to_the_end_wherever_the_end_moves() {
    let mut rig = steady();
    let mut start = rig.start(0, &[segment(0, 4000, None)]);
    if let Sound::Start {
        fade_in, fade_out, ..
    } = &mut start
    {
        (*fade_in, *fade_out) = (1000, 2000);
    }
    rig.send(vec![start]);
    let mut out = rig.left(9984, 128);
    // The end comes nearer than the fade is long, so the fade is shorter.
    rig.send(vec![Sound::Splice {
        after: 11_000,
        plan: vec![],
    }]);
    out.extend(rig.left(5000, 128));
    assert_eq!(out[0], 0.0);
    assert!(out[1000..=9984].iter().all(|&s| s == 1.0));
    assert!(out[10_999] > 0.0 && out[10_999] < 1e-3);
    assert!(out[11_000..].iter().all(|&s| s == 0.0));
    assert!(out.windows(2).all(|w| (w[0] - w[1]).abs() < 0.01));
}

#[test]
fn a_late_batch_lands_together_at_the_next_block() {
    let mut rig = rig();
    rig.left(1280, 128);
    let one = [segment(0, 5000, Some(1))];
    let (a, b, c) = (
        rig.start(3, &one),
        rig.start(900, &one),
        rig.start(1280, &one),
    );
    assert!(rig.engine.send(vec![(1, a), (2, b), (3, c)]).is_empty());
    let out = rig.left(1000, 128);
    let wanted: Vec<f32> = expected(&one, 1000).iter().map(|s| s * 3.0).collect();
    assert_eq!(out, wanted);
}

#[test]
fn the_size_of_the_blocks_changes_nothing() {
    let run = |block| {
        let mut rig = rig();
        let mut batch = Vec::new();
        for id in 0..12 {
            let at = id * 777;
            let loops = [
                segment(id * 31, 9000 + id, Some(2)),
                segment(50, 1234, None),
            ];
            let mut start = rig.start(at, &loops);
            if let Sound::Start {
                fade_in, levels, ..
            } = &mut start
            {
                *fade_in = 500 * id;
                levels.routes.push(route(1, 1, -3.0));
            }
            let quieter = [
                (Param::Main, Change::By(-7.0)),
                (
                    Param::Route {
                        input: 1,
                        output: 0,
                    },
                    Change::To(-9.0),
                ),
            ];
            batch.extend(
                [
                    start,
                    fade(at + 3001, 4111, Curve::EqualPower, &quieter),
                    Sound::Pause { at: at + 5003 },
                    Sound::Resume { at: at + 7001 },
                    Sound::Splice {
                        after: 15_013,
                        plan: vec![segment(3, 60_000, Some(1))],
                    },
                    Sound::Stop {
                        at: at + 30_011,
                        fade: 9999,
                    },
                ]
                .map(|s| (id, s)),
            );
        }
        assert!(rig.engine.send(batch).is_empty());
        rig.engine.render(60_000, block)
    };
    let usual = run(128);
    assert!(usual.iter().any(|&s| s != 0.0));
    for block in [37, 256, 1000, 60_000] {
        assert!(run(block) == usual, "blocks of {block}");
    }
}
