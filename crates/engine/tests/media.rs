use std::f64::consts::TAU;
use std::path::Path;
use std::process::Command;

use wyvern_live_engine::{Media, MediaError, Offline, peaks, prepare, probe};
use wyvern_live_show::{Feed, Levels, Output, Route, Segment, Sound};

fn write(path: &Path, rate: u32, channels: u16, frames: u32, sample: impl Fn(u32, u16) -> f64) {
    let spec = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(path, spec).unwrap();
    for frame in 0..frames {
        for channel in 0..channels {
            let s = sample(frame, channel) * f64::from(1 << 23);
            wav.write_sample(s as i32).unwrap();
        }
    }
    wav.finalize().unwrap();
}

/// The first channel, through the renderer.
fn samples(path: &Path, media: &Media) -> Vec<f32> {
    let mut engine = Offline::new(media.rate, 1);
    let out = Output {
        name: String::new(),
        feeds: vec![Feed {
            channel: 0,
            db: 0.0,
        }],
    };
    engine.set_outputs(&[out]).unwrap();
    engine.load(path, media.clone()).unwrap();
    let start = Sound::Start {
        at: 0,
        file: path.into(),
        plan: vec![Segment {
            from: 0,
            to: media.frames,
            times: Some(1),
        }],
        levels: Levels {
            main: 0.0,
            routes: vec![Route {
                input: 0,
                output: 0,
                db: 0.0,
            }],
        },
        fade_in: 0,
        fade_out: 0,
    };
    assert!(engine.send(vec![(1, start)]).is_empty());
    engine.render(media.frames as usize, 512)
}

#[test]
fn another_rate_keeps_its_length_level_and_timing() {
    let dir = tempfile::tempdir().unwrap();
    let (file, cache) = (dir.path().join("a.wav"), dir.path().join("cache"));
    let tone = |t: f64| 0.5 * (TAU * 997.0 * t).sin();
    write(&file, 44_100, 3, 100_001, |f, c| {
        tone(f64::from(f) / 44_100.0) / f64::from(c + 1)
    });
    let media = prepare(&file, 48_000, &cache).unwrap();
    assert_eq!(media.channels, 3);
    assert_eq!(
        media.frames,
        (100_001.0f64 * 48_000.0 / 44_100.0).round() as u64
    );
    let out = samples(&file, &media);
    // Away from the ends, where the filter meets the silence outside the file.
    let worst = (1000..out.len() - 1000)
        .map(|i| (f64::from(out[i]) - tone(i as f64 / 48_000.0)).abs())
        .fold(0.0, f64::max);
    assert!(worst < 1e-4, "{worst}");
    let peaks = peaks(&media, 10).unwrap();
    assert_eq!(peaks.len(), 10);
    for (low, high) in &peaks[1..9] {
        assert!((low + 0.5).abs() < 1e-3 && (high - 0.5).abs() < 1e-3);
    }
    let about = probe(&file).unwrap();
    assert_eq!(about.channels, 3);
    assert!((about.seconds.unwrap() - 100_001.0 / 44_100.0).abs() < 1e-6);
}

#[test]
fn converts_once_until_the_file_changes() {
    let dir = tempfile::tempdir().unwrap();
    let (file, cache) = (dir.path().join("a.wav"), dir.path().join("cache"));
    let kept = || std::fs::read_dir(&cache).unwrap().count();
    write(&file, 48_000, 1, 1000, |_, _| 0.5);
    let first = prepare(&file, 48_000, &cache).unwrap();
    assert_eq!(prepare(&file, 48_000, &cache).unwrap(), first);
    assert_eq!(kept(), 1);
    write(&file, 48_000, 1, 1001, |_, _| 0.5);
    assert_eq!(prepare(&file, 48_000, &cache).unwrap().frames, 1001);
    prepare(&file, 44_100, &cache).unwrap();
    assert_eq!(kept(), 3);
}

/// Every kind of file, from a click 0.5 s in, which must still be there afterwards.
#[test]
#[ignore = "needs ffmpeg"]
fn every_kind_of_file_keeps_its_sound_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache");
    let wav = dir.path().join("click.wav");
    let wide = |f: u32| (f64::from(f) - 24_000.0) / 40.0;
    write(&wav, 48_000, 2, 96_000, |f, _| {
        0.8 * (-wide(f).powi(2)).exp()
    });
    let ffmpeg = |args: &[&str], to: &Path| {
        let done = Command::new("ffmpeg")
            .args(["-v", "error", "-y"])
            .args(args)
            .arg(to)
            .status();
        assert!(done.unwrap().success(), "{args:?}");
    };
    let from = wav.to_str().unwrap();
    let picture = ["-f", "lavfi", "-i", "testsrc=s=64x64:d=2"];
    for (name, codec) in [
        ("pcm.aiff", "pcm_s16be"),
        ("a.flac", "flac"),
        ("a.mp3", "libmp3lame"),
        ("a.m4a", "aac"),
        ("a.aac", "aac"),
        ("alac.m4a", "alac"),
        ("a.ogg", "vorbis"),
        ("a.mp4", "aac"),
        ("a.mov", "pcm_s16le"),
    ] {
        let to = dir.path().join(name);
        let mut args = vec!["-i", from];
        if name.ends_with("mp4") || name.ends_with("mov") {
            args.extend(picture);
            args.extend(["-pix_fmt", "yuv420p"]);
        }
        args.extend(["-c:a", codec, "-strict", "-2"]);
        ffmpeg(&args, &to);
        let media = prepare(&to, 48_000, &cache).unwrap();
        let out = samples(&to, &media);
        let top = (0..out.len())
            .max_by(|&a, &b| out[a].total_cmp(&out[b]))
            .unwrap();
        println!(
            "{name}: {} frames, click at {top}, {:?}",
            media.frames,
            probe(&to).unwrap()
        );
        assert_eq!(media.channels, 2, "{name}");
        // Bare AAC has nowhere to say how long its encoder's delay is.
        if name != "a.aac" {
            assert!(top.abs_diff(24_000) <= 2, "{name}: {top}");
            assert!(
                media.frames.abs_diff(96_000) <= 1024,
                "{name}: {}",
                media.frames
            );
        }
    }
    let silent = dir.path().join("silent.mp4");
    ffmpeg(&[&picture[..], &["-pix_fmt", "yuv420p"]].concat(), &silent);
    assert!(matches!(
        prepare(&silent, 48_000, &cache),
        Err(MediaError::NoAudio)
    ));
    assert!(matches!(probe(&silent), Err(MediaError::NoAudio)));
}
