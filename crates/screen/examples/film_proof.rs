//! Runs a real show and measures how far each film is from its sound:
//!
//!     cargo run --release -p wyvern-live-screen --example film_proof -- SHOW go@3 pause@8 resume@9 end@20
//!
//! `go`, `pause`, `resume`, `stop` and `end` come at seconds from the start. `display=NAME` covers
//! a display, where there is otherwise a small window.

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::RefCell;
    use std::collections::{HashMap, HashSet};
    use std::path::{Path, PathBuf};
    use std::ptr::NonNull;
    use std::sync::Arc;
    use std::time::Instant;

    use anyhow::{Context, bail};
    use block2::RcBlock;
    use dispatch2::DispatchQueue;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, msg_send, sel};
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use objc2_av_foundation::{AVMediaTypeVideo, AVURLAsset};
    use objc2_foundation::{NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes, NSTimer, NSURL};
    use objc2_quartz_core::CALayer;
    use wyvern_live_control::{Desk, Driver, Event, Options, Request};
    use wyvern_live_screen::Screen;
    use wyvern_live_show::{Control, Kind, Show, Voice};

    struct Proof {
        desk: Desk,
        screen: Screen,
        show: Arc<Show>,
        measured: HashSet<PathBuf>,
        plan: Vec<(f64, Option<Control>)>,
        began: Instant,
        second: u64,
        late: HashMap<Voice, Vec<f64>>,
        all: HashMap<Voice, Vec<f64>>,
        /// Frames shown and dropped, by the address of the layer.
        frames: HashMap<usize, (isize, isize)>,
    }

    thread_local! {
        static PROOF: RefCell<Option<Proof>> = const { RefCell::new(None) };
    }

    fn with(what: impl FnOnce(&mut Proof)) {
        PROOF.with_borrow_mut(|p| p.as_mut().map(what));
    }

    #[expect(deprecated, reason = "their successors only answer later")]
    fn film_seconds(file: &Path) -> Option<f64> {
        let url = NSURL::from_file_path(file)?;
        // SAFETY: an asset may be used from any thread.
        unsafe {
            let asset = AVURLAsset::URLAssetWithURL_options(&url, None);
            let shows =
                asset.isPlayable() && !asset.tracksWithMediaType(AVMediaTypeVideo?).is_empty();
            let seconds = asset.duration().seconds();
            (shows && seconds.is_finite()).then_some(seconds)
        }
    }

    pub fn main() -> anyhow::Result<()> {
        let mtm = MainThreadMarker::new().context("not the main thread")?;
        let (mut show, mut display, mut plan) = (None, None, Vec::new());
        for arg in std::env::args().skip(1) {
            if let Some(name) = arg.strip_prefix("display=") {
                display = Some(name.to_owned());
            } else if let Some((what, at)) = arg.split_once('@') {
                let control = match what {
                    "go" => Some(Control::Go),
                    "pause" => Some(Control::PauseAll),
                    "resume" => Some(Control::ResumeAll),
                    "stop" => Some(Control::StopAll),
                    "end" => None,
                    other => bail!("what is {other}?"),
                };
                plan.push((at.parse()?, control));
            } else {
                show = Some(PathBuf::from(arg));
            }
        }
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

        let folder = std::env::temp_dir().join("wyvern-live-proof");
        let options = Options {
            cache: folder.join("sound"),
            recovery: folder.join("recovered.wyvernlive"),
            driver: Driver::Device,
        };
        let desk = Desk::new(options, |event| {
            DispatchQueue::main().exec_async(move || with(|p| p.hear(event)));
        })?;
        let screen = Screen::new(mtm);
        println!("displays: {:?}", screen.displays());
        screen.place(display.as_deref());
        desk.open(show.context("which show?")?)?;
        PROOF.set(Some(Proof {
            desk,
            screen,
            show: Arc::default(),
            measured: HashSet::new(),
            plan,
            began: Instant::now(),
            second: 0,
            late: HashMap::new(),
            all: HashMap::new(),
            frames: HashMap::new(),
        }));
        let sample = RcBlock::new(|_: NonNull<NSTimer>| with(Proof::sample));
        // SAFETY: it fires on this thread, for as long as the application runs.
        unsafe {
            let timer = NSTimer::timerWithTimeInterval_repeats_block(0.02, true, &sample);
            NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        }
        app.run();
        Ok(())
    }

    impl Proof {
        fn hear(&mut self, event: Event) {
            match event {
                Event::Document { document } => {
                    self.show = document.show;
                    for file in document.to_measure {
                        if self.measured.insert(file.clone()) {
                            let desk = self.desk.clone();
                            std::thread::spawn(move || {
                                let seconds = film_seconds(&file);
                                println!("{} lasts {seconds:?}", file.display());
                                desk.measured(file, seconds);
                            });
                        }
                    }
                }
                Event::Status { status } => {
                    let standing_by = status.playheads.get(&status.list).copied().flatten();
                    let next = status.next.iter().map(|n| n.cue);
                    let cues = standing_by.into_iter().chain(next);
                    let films = cues.filter_map(|id| match &self.show.cue(id)?.kind {
                        Kind::Video(v) => Some((v.file.clone()?, v.region.from)),
                        _ => None,
                    });
                    self.screen.prepare(&films.collect::<Vec<_>>());
                }
                Event::Picture {
                    voice,
                    picture,
                    clock,
                } => {
                    println!("{:6.2} voice {voice}: {picture:?}", self.seconds());
                    self.screen.set_clock(clock);
                    self.screen.picture(voice, picture);
                }
                Event::Clock { clock } => self.screen.set_clock(clock),
                Event::Notice { text } => println!("notice: {text}"),
            }
        }

        fn seconds(&self) -> f64 {
            self.began.elapsed().as_secs_f64()
        }

        fn sample(&mut self) {
            let now = self.seconds();
            while let Some(i) = self.plan.iter().position(|(at, _)| now >= *at) {
                match self.plan.remove(i).1 {
                    Some(control) => self.desk.request(Request::Do(control)),
                    None => {
                        self.report(now);
                        self.screen.close();
                        println!("altogether");
                        for (voice, late) in &mut self.all {
                            println!("  voice {voice}: {}", summary(late));
                        }
                        std::process::exit(0);
                    }
                }
            }
            for (voice, late) in self.screen.late() {
                self.late.entry(voice).or_default().push(late * 1000.0);
                self.all.entry(voice).or_default().push(late * 1000.0);
            }
            if now as u64 > self.second {
                self.second = now as u64;
                self.report(now);
            }
        }

        fn report(&mut self, now: f64) {
            let (mut shown, mut dropped) = (0, 0);
            for (layer, is) in performance() {
                let was = self.frames.insert(layer, is).unwrap_or_default();
                shown += (is.0 - was.0).max(0);
                dropped += (is.1 - was.1).max(0);
            }
            for (voice, mut late) in self.late.drain() {
                let late = summary(&mut late);
                println!("{now:6.2} voice {voice}: {late}, {shown} frames, {dropped} dropped");
            }
        }
    }

    fn summary(late: &mut [f64]) -> String {
        late.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        let at = |part: f64| late[((late.len() - 1) as f64 * part).round() as usize];
        let (median, p95, max) = (at(0.5), at(0.95), at(1.0));
        let n = late.len();
        format!("n={n} median={median:.2} p95={p95:.2} max={max:.2} ms")
    }

    /// Frames made and dropped by each film's layer. The system counts them but does not document
    /// it, so this stays out of the crate.
    fn performance() -> Vec<(usize, (isize, isize))> {
        let mtm = MainThreadMarker::new().expect("sampled on the main thread");
        let counts = |layer: Retained<CALayer>| {
            if !layer.respondsToSelector(sel!(videoPerformanceMetrics)) {
                return None;
            }
            // SAFETY: only asked of what answers to it, for the numbers WebKit asks for.
            unsafe {
                let counts: Option<Retained<AnyObject>> =
                    msg_send![&layer, videoPerformanceMetrics];
                let counts = counts?;
                let shown: isize = msg_send![&counts, totalNumberOfVideoFrames];
                let dropped: isize = msg_send![&counts, numberOfDroppedVideoFrames];
                Some((Retained::as_ptr(&layer) as usize, (shown, dropped)))
            }
        };
        let windows = NSApplication::sharedApplication(mtm).windows();
        let roots = windows.iter().filter_map(|w| w.contentView()?.layer());
        // SAFETY: nobody changes the layers meanwhile.
        let layers = roots.filter_map(|root| unsafe { root.sublayers() });
        layers
            .flat_map(|layers| layers.to_vec())
            .filter_map(counts)
            .collect()
    }
}

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    mac::main()
}

#[cfg(not(target_os = "macos"))]
fn main() {}
