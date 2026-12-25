//! Plays 64 voices from disk through the real device, in silence, checking every sample, then
//! measures how soon a GO is heard. `--seconds` for each soak, `--buffer`, and `--null` to use
//! no device.

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use rtrb::{Consumer, RingBuffer};
use wyvern_live_engine::{Driver, Engine, OpenOptions, Tap, TapFn, devices, prepare};
use wyvern_live_show::{
    Change, Curve, Feed, Frame, Levels, Output, Param, Ramp, Route, SILENCE, Segment, Sound,
};

const VOICES: u64 = 64;
const OUTPUTS: usize = 8;
const FILES: u64 = 16;
const FILE_SECONDS: u64 = 20;
const FADE_TO: f64 = -20.0;

struct Args {
    seconds: u64,
    buffer: u32,
    null: bool,
}

impl Args {
    fn read() -> Result<Self> {
        let mut args = Self {
            seconds: 20,
            buffer: 128,
            null: false,
        };
        let mut words = std::env::args().skip(1);
        while let Some(word) = words.next() {
            let mut number = || {
                words
                    .next()
                    .context("a number is missing")?
                    .parse::<u32>()
                    .context("not a number")
            };
            match word.as_str() {
                "--seconds" => args.seconds = number()?.into(),
                "--buffer" => args.buffer = number()?,
                "--null" => args.null = true,
                other => bail!("unknown option {other}"),
            }
        }
        Ok(args)
    }

    fn open(&self, tap: TapFn) -> Result<Engine> {
        let engine = Engine::open(OpenOptions {
            buffer: self.buffer,
            driver: if self.null {
                Driver::Null
            } else {
                Driver::Device
            },
            tap: Some(tap),
            ..Default::default()
        })?;
        if !self.null && engine.status().device.is_none() {
            bail!("no device: {:?}", engine.status().problem);
        }
        // Nothing may reach the speakers.
        let silent = |o| Output {
            name: format!("Out {o}"),
            feeds: vec![Feed {
                channel: o as u16 % 2,
                db: SILENCE,
            }],
        };
        engine.set_outputs(&(0..OUTPUTS).map(silent).collect::<Vec<_>>())?;
        thread::sleep(Duration::from_millis(500));
        Ok(engine)
    }
}

/// Noise that can be worked out again from its place in the file.
fn noise(file: u64, frame: Frame, channel: u64) -> f32 {
    let mut x = (file << 40 | frame << 1 | channel).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((x >> 48) as i16) as f32 / 32_768.0 / 16.0
}

/// One voice of the soak: from a point in a file, then round a loop until the end, with a fade
/// down and up again every two seconds.
#[derive(Clone, Copy)]
struct Player {
    id: u64,
    start: Frame,
    rate: Frame,
}

impl Player {
    fn plan(self) -> [Segment; 2] {
        let from = self.id * 997;
        // From loops far longer than the read-ahead to loops of a few milliseconds.
        let turn = from + self.rate / 3 + self.id * 1234;
        let length = [self.rate * 7, self.rate / 2 + 17, 211][self.id as usize % 3];
        [
            Segment {
                from,
                to: turn,
                times: Some(1),
            },
            Segment {
                from: turn,
                to: turn + length,
                times: None,
            },
        ]
    }

    fn output(self, channel: u64) -> usize {
        (self.id + channel) as usize % OUTPUTS
    }

    fn sounds(self, file: &Path, seconds: u64) -> Vec<(u64, Sound)> {
        let route = |c: u64| Route {
            input: c as u16,
            output: self.output(c) as u16,
            db: 0.0,
        };
        let mut all = vec![Sound::Start {
            at: self.start,
            file: file.into(),
            plan: self.plan().to_vec(),
            levels: Levels {
                main: 0.0,
                routes: vec![route(0), route(1)],
            },
            fade_in: 0,
            fade_out: 0,
        }];
        for second in 1..=seconds {
            let to = if second % 2 == 1 { FADE_TO } else { 0.0 };
            all.push(Sound::Fade {
                ramp: Ramp {
                    at: self.start + second * self.rate,
                    frames: self.rate / 2,
                    curve: Curve::Linear,
                },
                to: vec![(Param::Trim, Change::To(to))],
            });
        }
        all.into_iter().map(|s| (self.id, s)).collect()
    }

    fn sample(self, clock: Frame, channel: u64) -> f32 {
        let Some(played) = clock.checked_sub(self.start) else {
            return 0.0;
        };
        let [first, looped] = self.plan();
        let once = first.to - first.from;
        let frame = match played.checked_sub(once) {
            None => first.from + played,
            Some(over) => looped.from + over % (looped.to - looped.from),
        };
        let low = 10f64.powf(FADE_TO / 60.0);
        let second = played / self.rate;
        let along = ((played % self.rate) as f64 / (self.rate / 2) as f64).min(1.0);
        let root = match second {
            0 => 1.0,
            s if s % 2 == 1 => 1.0 + (low - 1.0) * along,
            _ => low + (1.0 - low) * along,
        };
        noise(self.id % FILES, frame, channel) * root.powi(3) as f32
    }
}

#[derive(Default)]
struct Checked {
    samples: u64,
    wrong: u64,
    worst: f32,
}

fn check(
    mut blocks: Consumer<(Frame, usize)>,
    mut sound: Consumer<f32>,
    players: Vec<Player>,
    last: Frame,
) -> Checked {
    let mut checked = Checked::default();
    let mut wanted = Vec::new();
    loop {
        let Ok((frame, frames)) = blocks.pop() else {
            thread::sleep(Duration::from_millis(1));
            continue;
        };
        let chunk = sound
            .read_chunk(frames * OUTPUTS)
            .expect("sent before its block");
        if frame >= last {
            return checked;
        }
        wanted.clear();
        wanted.resize(frames * OUTPUTS, 0.0f32);
        for player in &players {
            for channel in 0..2 {
                let output = player.output(channel);
                for (i, s) in wanted[output * frames..][..frames].iter_mut().enumerate() {
                    *s += player.sample(frame + i as Frame, channel);
                }
            }
        }
        for (got, wanted) in chunk.into_iter().zip(&wanted) {
            let off = (got - wanted).abs();
            checked.samples += 1;
            checked.worst = checked.worst.max(off);
            // More than the engine's straight lines between points of a fade can differ by.
            if off > 1e-4 {
                checked.wrong += 1;
            }
        }
    }
}

fn soak(args: &Args, files: &[PathBuf], cache: &Path, loaded: bool) -> Result<()> {
    let (mut to_blocks, blocks) = RingBuffer::new(1 << 14);
    let (mut to_sound, sound) = RingBuffer::new(OUTPUTS << 18);
    let lost = Arc::new(AtomicU64::new(0));
    let lost_too = lost.clone();
    let engine = args.open(Box::new(move |tap: Tap| {
        let frames = tap.frames;
        if to_sound.slots() < frames * OUTPUTS || to_blocks.is_full() {
            lost_too.fetch_add(1, Relaxed);
            return;
        }
        for output in 0..OUTPUTS {
            match tap.output(output) {
                Some(sound) => to_sound.push_entire_slice(sound).is_ok(),
                None => to_sound
                    .write_chunk(frames)
                    .map(|silence| silence.commit_all())
                    .is_ok(),
            };
        }
        let _ = to_blocks.push((tap.frame, frames));
    }))?;
    let rate = Frame::from(engine.rate());
    for file in files {
        engine.load(file, prepare(file, engine.rate(), cache)?)?;
    }

    let done = Arc::new(AtomicBool::new(false));
    let threads = thread::available_parallelism()?.get();
    let load: Vec<_> = (0..if loaded { threads } else { 0 })
        .map(|_| {
            let done = done.clone();
            thread::spawn(move || {
                let mut memory = vec![1u64; 1 << 20];
                while !done.load(Relaxed) {
                    memory.iter_mut().for_each(|m| *m = m.wrapping_mul(31) ^ 7);
                    black_box(&memory);
                }
            })
        })
        .collect();

    let start = engine.clock() + rate;
    let players: Vec<_> = (0..VOICES)
        .map(|id| Player {
            id,
            start: start + id * 101,
            rate,
        })
        .collect();
    let last = start + args.seconds * rate;
    let checker = {
        let players = players.clone();
        thread::spawn(move || check(blocks, sound, players, last))
    };
    let batch = players
        .iter()
        .flat_map(|p| p.sounds(&files[(p.id % FILES) as usize], args.seconds))
        .collect();
    if let Some((voice, e)) = engine.send(batch).first() {
        bail!("voice {voice}: {e:#}");
    }
    while engine.clock() < last {
        thread::sleep(Duration::from_millis(50));
    }
    let stats = engine.stats();
    let checked = checker.join().expect("the checker finishes");
    done.store(true, Relaxed);
    load.into_iter()
        .for_each(|t| t.join().expect("the load finishes"));

    let with = if loaded {
        format!("with {threads} busy threads")
    } else {
        "alone".into()
    };
    println!(
        "\nSoak {with}: {VOICES} stereo voices to {OUTPUTS} outputs for {} s",
        args.seconds
    );
    println!("  blocks             {}", stats.blocks);
    println!("  missed deadlines   {}", stats.missed);
    println!("  underruns          {}", stats.underruns);
    println!("  device xruns       {}", stats.xruns);
    println!(
        "  slowest block      {:.0} us of {:.0} us",
        stats.slowest.as_secs_f64() * 1e6,
        f64::from(args.buffer) / rate as f64 * 1e6
    );
    println!(
        "  samples checked    {} ({} blocks not checked)",
        checked.samples,
        lost.load(Relaxed)
    );
    println!(
        "  samples wrong      {} (furthest off {:.1e})",
        checked.wrong, checked.worst
    );
    Ok(())
}

fn go(args: &Args, dir: &Path, cache: &Path) -> Result<()> {
    let epoch = Instant::now();
    // The frame and time of the last sound to begin. The time is written last.
    let began = Arc::new((AtomicU64::new(0), AtomicU64::new(0)));
    let seen = began.clone();
    let mut sounding = false;
    let engine = args.open(Box::new(move |tap: Tap| {
        let first = tap
            .output(0)
            .and_then(|sound| sound.iter().position(|&s| s != 0.0));
        if let Some(first) = first.filter(|_| !sounding) {
            seen.0.store(tap.frame + first as Frame, Relaxed);
            seen.1.store(epoch.elapsed().as_nanos() as u64, Release);
        }
        sounding = first.is_some();
    }))?;
    let rate = f64::from(engine.rate());
    let file = dir.join("go.wav");
    write(&file, engine.rate(), 4800, |_, _| 0.5)?;
    engine.load(&file, prepare(&file, engine.rate(), cache)?)?;
    engine.prime(&file, &[0])?;

    let (mut rendered, mut heard) = (Vec::new(), Vec::new());
    let mut random = 0x2545_F491_4F6C_DD1Du64;
    for id in 0..200 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        thread::sleep(Duration::from_micros(30_000 + random % 30_000));
        began.1.store(0, Release);
        let start = Sound::Start {
            at: engine.clock(),
            file: file.clone(),
            plan: vec![Segment {
                from: 0,
                to: 480,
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
        let sent = Instant::now();
        if let Some((_, e)) = engine.send(vec![(id, start)]).first() {
            bail!("{e:#}");
        }
        let at = loop {
            match began.1.load(Acquire) {
                0 if sent.elapsed() > Duration::from_secs(1) => bail!("a start was not rendered"),
                0 => thread::sleep(Duration::from_micros(200)),
                nanos => break epoch + Duration::from_nanos(nanos),
            }
        };
        let (frame, when) = engine.clock_at();
        let later = (began.0.load(Relaxed) as f64 - frame as f64) / rate;
        let ms = |t: Instant| t.saturating_duration_since(sent).as_secs_f64() * 1e3;
        rendered.push(ms(at));
        heard.push(ms(when) + later * 1e3);
    }
    println!("\nGO, 200 starts at random moments, in ms     median     p99     max");
    for (name, mut times) in [
        ("send to rendered", rendered),
        ("send to heard, as predicted", heard),
    ] {
        times.sort_by(f64::total_cmp);
        println!(
            "  {name:<40} {:>7.2} {:>7.2} {:>7.2}",
            times[100], times[198], times[199]
        );
    }
    println!(
        "  the device reports {:.2} ms from a block's being asked for to its being heard",
        engine.stats().latency.as_secs_f64() * 1e3
    );
    Ok(())
}

fn write(path: &Path, rate: u32, frames: u64, sample: impl Fn(Frame, u64) -> f32) -> Result<()> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut wav = hound::WavWriter::create(path, spec)?;
    for frame in 0..frames {
        for channel in 0..2 {
            wav.write_sample(sample(frame, channel))?;
        }
    }
    Ok(wav.finalize()?)
}

fn main() -> Result<()> {
    let args = Args::read()?;
    let dir = tempfile::tempdir()?;
    let cache = dir.path().join("cache");
    let rate = {
        let engine = args.open(Box::new(|_| ()))?;
        let device = engine.status().device;
        let channels = devices()
            .into_iter()
            .find(|d| d.default)
            .map_or(0, |d| d.channels);
        println!(
            "{}, {channels} channels, {} Hz, {} frames",
            device.unwrap_or("No device, on the timer".into()),
            engine.rate(),
            args.buffer
        );
        engine.rate()
    };
    let files: Vec<_> = (0..FILES)
        .map(|n| dir.path().join(format!("{n}.wav")))
        .collect();
    for (n, file) in files.iter().enumerate() {
        write(file, rate, FILE_SECONDS * u64::from(rate), |f, c| {
            noise(n as u64, f, c)
        })?;
    }
    soak(&args, &files, &cache, false)?;
    soak(&args, &files, &cache, true)?;
    go(&args, dir.path(), &cache)
}
