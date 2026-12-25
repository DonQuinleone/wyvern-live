use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplicationDidChangeScreenParametersNotification, NSView};
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSRunLoop, NSRunLoopCommonModes, NSTimer,
};
use objc2_quartz_core::{CALayer, CATransaction};
use wyvern_live_control::Clock;
use wyvern_live_show::{Picture, Voice};

use crate::film::{Beat, host_now};
use crate::layer::{Layer, Surface};
use crate::playing::Playing;
use crate::window::{self, Window};

/// Between one drawing and the next, in seconds.
const TICK: f64 = 1.0 / 60.0;

struct Ready {
    file: PathBuf,
    from: f64,
    surface: Surface,
}

impl Ready {
    /// A cue's own seconds have been rounded to frames by the time it starts.
    fn is(&self, file: &PathBuf, from: f64) -> bool {
        self.file == *file && (self.from - from).abs() < 0.001
    }
}

struct Stage {
    mtm: MainThreadMarker,
    view: Retained<NSView>,
    root: Retained<CALayer>,
    window: Option<Window>,
    display: Option<String>,
    beat: Option<Beat>,
    ready: Vec<Ready>,
    layers: BTreeMap<Voice, Layer>,
    started: u32,
    timer: Option<Retained<NSTimer>>,
}

pub struct Screen {
    stage: Rc<RefCell<Stage>>,
    displays_changed: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl Screen {
    /// Nothing is seen until it is placed.
    pub fn new(mtm: MainThreadMarker) -> Self {
        let view = NSView::initWithFrame(NSView::alloc(mtm), window::SMALL);
        let root = CALayer::new();
        // The layer comes first, so that the view leaves it to us.
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        root.setMasksToBounds(true);
        let stage = Rc::new(RefCell::new(Stage {
            mtm,
            view,
            root,
            window: None,
            display: None,
            beat: None,
            ready: Vec::new(),
            layers: BTreeMap::new(),
            started: 0,
            timer: None,
        }));
        let weak = Rc::downgrade(&stage);
        let changed = RcBlock::new(move |_: NonNull<NSNotification>| {
            let Some(stage) = weak.upgrade() else { return };
            at_once(|| {
                let mut stage = stage.borrow_mut();
                if stage.window.is_some() {
                    stage.place();
                }
            });
        });
        // SAFETY: AppKit posts this on the main thread, where the stage lives.
        let displays_changed = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSApplicationDidChangeScreenParametersNotification),
                None,
                None,
                &changed,
            )
        };
        Self {
            stage,
            displays_changed,
        }
    }

    pub fn displays(&self) -> Vec<String> {
        window::displays(self.stage.borrow().mtm)
    }

    /// Opens the window, covering the display of this name. Without one, or while that display
    /// is away, it is an ordinary window.
    pub fn place(&self, display: Option<&str>) {
        at_once(|| {
            let mut stage = self.stage.borrow_mut();
            stage.display = display.map(Into::into);
            stage.place();
        });
    }

    /// Closes the window and lets go of every picture.
    pub fn close(&self) {
        at_once(|| {
            let mut stage = self.stage.borrow_mut();
            stage.layers.clear();
            stage.ready.clear();
            stage.window = None;
            stage.rest();
        });
    }

    pub fn set_clock(&self, clock: Clock) {
        at_once(|| {
            let mut stage = self.stage.borrow_mut();
            stage.beat = Some(Beat::new(clock));
            stage.draw();
            stage.layers.values_mut().for_each(Layer::check);
        });
    }

    /// A picture needs the clock, so that comes first.
    pub fn picture(&self, voice: Voice, picture: Picture) {
        at_once(|| {
            let mut stage = self.stage.borrow_mut();
            stage.change(voice, picture);
            stage.draw();
            if !stage.layers.is_empty() && stage.timer.is_none() {
                stage.timer = Some(start_timer(Rc::downgrade(&self.stage)));
            }
        });
    }

    /// Loads what may be started next, each from a place in seconds, and lets go of the rest.
    pub fn prepare(&self, next: &[(PathBuf, f64)]) {
        at_once(|| self.stage.borrow_mut().prepare(next));
    }

    /// Seconds each playing film is behind its sound.
    pub fn late(&self) -> Vec<(Voice, f64)> {
        let stage = self.stage.borrow();
        let layers = stage.layers.iter();
        layers.filter_map(|(v, l)| Some((*v, l.late()?))).collect()
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        self.close();
        // SAFETY: it is what the centre gave us.
        unsafe {
            NSNotificationCenter::defaultCenter().removeObserver((*self.displays_changed).as_ref());
        }
    }
}

/// Without the quarter of a second over which layers otherwise change.
fn at_once(change: impl FnOnce()) {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    change();
    CATransaction::commit();
}

fn start_timer(stage: Weak<RefCell<Stage>>) -> Retained<NSTimer> {
    let tick = RcBlock::new(move |_: NonNull<NSTimer>| {
        if let Some(stage) = stage.upgrade() {
            at_once(|| stage.borrow_mut().draw());
        }
    });
    // SAFETY: the timer fires on the main thread, where it was made. The common modes keep it
    // going while a menu is open or a window dragged.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(TICK, true, &tick);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        timer
    }
}

impl Stage {
    fn place(&mut self) {
        let window = self.window.take();
        self.window = Some(Window::place(window, self.display.as_deref(), &self.view));
    }

    fn change(&mut self, voice: Voice, picture: Picture) {
        let Picture::Start {
            at,
            file,
            plan,
            opacity,
            fit,
            fade_in,
            fade_out,
        } = picture
        else {
            if let Some(layer) = self.layers.get_mut(&voice) {
                layer.playing.change(picture);
            }
            return;
        };
        let Some(beat) = &self.beat else { return };
        let from = plan.first().map_or(0.0, |s| s.from as f64 / beat.rate);
        let ready = self.ready.iter().position(|r| r.is(&file, from));
        let surface = match ready {
            Some(i) => Some(self.ready.swap_remove(i).surface),
            None => Surface::open(&file, from, &self.root, self.mtm),
        };
        let Some(surface) = surface else { return };
        self.started += 1;
        let playing = Playing::new(at, plan, opacity, fade_in, fade_out);
        let layer = Layer::new(playing, file, fit, self.started.into(), surface);
        self.layers.insert(voice, layer);
    }

    fn prepare(&mut self, next: &[(PathBuf, f64)]) {
        self.ready
            .retain(|r| next.iter().any(|(file, from)| r.is(file, *from)));
        for (file, from) in next {
            if self.ready.iter().any(|r| r.is(file, *from)) {
                continue;
            }
            if let Some(surface) = Surface::open(file, *from, &self.root, self.mtm) {
                self.ready.push(Ready {
                    file: file.clone(),
                    from: *from,
                    surface,
                });
            }
        }
    }

    fn draw(&mut self) {
        let Some(beat) = &self.beat else { return };
        // What is drawn now is seen at the next refresh of the display.
        let host = host_now() + TICK;
        self.layers
            .retain(|_, layer| layer.draw(host, beat, &self.root, self.mtm));
        if self.layers.is_empty() {
            self.rest();
        }
    }

    fn rest(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.invalidate();
        }
    }
}
