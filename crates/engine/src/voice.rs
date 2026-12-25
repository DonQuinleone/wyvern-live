use rtrb::Consumer;
use wyvern_live_show::{Change, Curve, DECLICK, Frame, Param, Voice as Id};

use crate::ramp::{Ramp, amplitude, decibels};
use crate::render::{Bin, CHUNK, Garbage, MAX_OUTPUTS};

const NEVER: Frame = Frame::MAX;
/// Moving gains are worked out this often, with straight lines between.
const STEP: Frame = 32;

/// Sound to play from a point in the voice's own time, until the next.
pub struct Source {
    pub at: Frame,
    /// `Frame::MAX` for ever.
    pub length: Frame,
    /// The first of it, already in memory.
    pub head: Vec<f32>,
    /// The rest of it, as it comes from the disk.
    pub ring: Option<Consumer<f32>>,
    /// Frames that came too late to play, to be dropped when they do come.
    pub owed: usize,
    pub next: Option<Box<Source>>,
}

impl Source {
    /// Hands over up to `frames` frames from `at` as slices and where each goes. Returns how
    /// many had not come from the disk in time.
    fn read(
        &mut self,
        at: Frame,
        frames: usize,
        channels: usize,
        mut to: impl FnMut(usize, &[f32]),
    ) -> usize {
        let head = self.head.len() / channels;
        let mut done = 0;
        if at < head as Frame {
            let at = at as usize;
            done = frames.min(head - at);
            to(0, &self.head[at * channels..][..done * channels]);
        }
        if done == frames {
            return 0;
        }
        let Some(ring) = &mut self.ring else {
            return frames - done;
        };
        let late = self.owed.min(ring.slots() / channels);
        if let Ok(chunk) = ring.read_chunk(late * channels) {
            chunk.commit_all();
            self.owed -= late;
        }
        let ready = match self.owed {
            0 => (frames - done).min(ring.slots() / channels),
            _ => 0,
        };
        if let Ok(chunk) = ring.read_chunk(ready * channels) {
            let (first, second) = chunk.as_slices();
            to(done, first);
            to(done + first.len() / channels, second);
            chunk.commit_all();
        }
        let missing = frames - done - ready;
        self.owed += missing;
        missing
    }
}

struct Route {
    input: usize,
    output: usize,
    level: Ramp,
    gain: f32,
    slope: f32,
}

pub struct Voice {
    pub id: Id,
    pub started: bool,
    channels: usize,
    /// The voice's own time, in frames. It stands still while the voice is paused.
    played: Frame,
    source: Box<Source>,
    end: Frame,
    stop_at: Frame,
    rest_at: Frame,
    fade_out_at: Frame,
    fade_out_over: Frame,
    main: Ramp,
    trim: Ramp,
    blend: Ramp,
    fade_in: Ramp,
    fade_out: Ramp,
    stop: Ramp,
    pause: Ramp,
    routes: Vec<Route>,
    /// The stretch of the voice's time for which the routes' gains and slopes hold.
    line: std::ops::Range<Frame>,
}

impl Voice {
    pub fn new(
        id: Id,
        channels: usize,
        source: Box<Source>,
        levels: &wyvern_live_show::Levels,
        fade_in: Frame,
        fade_out: Frame,
    ) -> Self {
        let one = Ramp::still(1.0);
        let mut voice = Self {
            id,
            started: false,
            channels,
            played: 0,
            source,
            end: NEVER,
            stop_at: NEVER,
            rest_at: NEVER,
            fade_out_at: NEVER,
            fade_out_over: fade_out,
            main: Ramp::still(amplitude(levels.main)),
            trim: one,
            blend: one,
            fade_in: Ramp::over(0.0, 1.0, fade_in),
            fade_out: one,
            stop: one,
            pause: one,
            routes: Vec::with_capacity(channels * MAX_OUTPUTS),
            line: 0..0,
        };
        for route in &levels.routes {
            if let Some(level) = voice.level(Param::Route {
                input: route.input,
                output: route.output,
            }) {
                *level = Ramp::still(amplitude(route.db));
            }
        }
        voice.plan_end();
        voice
    }

    fn level(&mut self, param: Param) -> Option<&mut Ramp> {
        let (input, output) = match param {
            Param::Main => return Some(&mut self.main),
            Param::Trim => return Some(&mut self.trim),
            Param::Blend => return Some(&mut self.blend),
            Param::Route { input, output } => (input.into(), output.into()),
        };
        if input >= self.channels || output >= MAX_OUTPUTS {
            return None;
        }
        let found = self
            .routes
            .iter()
            .position(|r| (r.input, r.output) == (input, output));
        let index = found.unwrap_or_else(|| {
            self.routes.push(Route {
                input,
                output,
                level: Ramp::still(0.0),
                gain: 0.0,
                slope: 0.0,
            });
            self.routes.len() - 1
        });
        Some(&mut self.routes[index].level)
    }

    pub fn fade(&mut self, frames: Frame, curve: Curve, to: &[(Param, Change)]) {
        let now = self.played;
        // Nothing has been heard yet, so nothing can click.
        let frames = if now == 0 {
            frames
        } else {
            frames.max(DECLICK)
        };
        for &(param, change) in to {
            if let Some(level) = self.level(param) {
                let db = match change {
                    Change::To(db) => db,
                    Change::By(db) => decibels(level.at(now)) + db,
                };
                level.go(now, amplitude(db), frames, curve);
            }
        }
        self.redraw();
    }

    pub fn splice(&mut self, mut source: Box<Source>, bin: &mut Bin) {
        if source.at < self.played {
            if source.length == 0 {
                self.stop(0);
                return bin.push(Garbage::Source(source));
            }
            source.at = self.played;
        }
        let mut here = &mut self.source;
        while here.next.as_ref().is_some_and(|n| n.at < source.at) {
            here = here.next.as_mut().unwrap();
        }
        if let Some(old) = here.next.replace(source) {
            bin.push(Garbage::Source(old));
        }
        self.plan_end();
    }

    /// Works out when the voice ends, and from that when it starts to fade out.
    fn plan_end(&mut self) {
        let mut source = &self.source;
        let end = loop {
            let end = source.at.saturating_add(source.length);
            match &source.next {
                Some(next) if next.at <= end => source = next,
                _ => break end,
            }
        };
        if end == self.end {
            return;
        }
        self.end = end;
        self.fade_out_at = match self.fade_out_over {
            0 => NEVER,
            _ if end == NEVER => NEVER,
            over => end.saturating_sub(over).max(self.played),
        };
        if self.fade_out_at > self.played && self.fade_out.at(self.played) < 1.0 {
            self.fade_out
                .go(self.played, 1.0, DECLICK, Curve::default());
            self.redraw();
        }
    }

    pub fn pause(&mut self) {
        if self.rest_at != NEVER {
            return;
        }
        let over = if self.started { DECLICK } else { 0 };
        self.pause.go(self.played, 0.0, over, Curve::default());
        self.rest_at = self.played + over;
        self.redraw();
    }

    pub fn resume(&mut self) {
        if self.rest_at == NEVER {
            return;
        }
        let over = if self.started { DECLICK } else { 0 };
        self.pause.go(self.played, 1.0, over, Curve::default());
        self.rest_at = NEVER;
        self.redraw();
    }

    pub fn stop(&mut self, fade: Frame) {
        let fade = fade.max(DECLICK);
        // A paused voice has nothing left to fade.
        let at = self.played.saturating_add(fade).min(self.rest_at);
        if at < self.stop_at {
            self.stop.go(self.played, 0.0, fade, Curve::default());
            self.stop_at = at;
            self.redraw();
        }
    }

    fn redraw(&mut self) {
        self.line.end = self.played;
    }

    fn draw(&mut self) {
        let now = self.played;
        let whole = [
            self.main,
            self.trim,
            self.blend,
            self.fade_in,
            self.fade_out,
            self.stop,
            self.pause,
        ];
        let end = whole
            .iter()
            .chain(self.routes.iter().map(|r| &r.level))
            .filter(|r| r.moving(now))
            .map(|r| r.end().min(now.saturating_add(STEP)))
            .min()
            .unwrap_or(NEVER);
        let at = |frame| whole.iter().map(|r| r.at(frame)).product::<f64>();
        let (first, last) = (at(now), at(end));
        for route in &mut self.routes {
            let (a, b) = (first * route.level.at(now), last * route.level.at(end));
            route.gain = a as f32;
            route.slope = ((b - a) / (end - now) as f64) as f32;
        }
        self.line = now..end;
    }

    /// Adds the next `frames` frames to the buses. Returns whether there is more to come, and
    /// how many frames the disk was too late for.
    pub fn mix(
        &mut self,
        buses: &mut [[f32; CHUNK]],
        frames: usize,
        bin: &mut Bin,
    ) -> (bool, usize) {
        let mut done = 0;
        let mut missing = 0;
        while done < frames {
            let now = self.played;
            while let Some(next) = self.source.next.take_if(|n| n.at <= now) {
                bin.push(Garbage::Source(std::mem::replace(&mut self.source, next)));
            }
            if now >= self.end.min(self.stop_at) {
                return (false, missing);
            }
            if now >= self.rest_at {
                break;
            }
            if now >= self.fade_out_at {
                self.fade_out.go(now, 0.0, self.end - now, Curve::default());
                self.fade_out_at = NEVER;
                self.redraw();
            }
            if now >= self.line.end {
                self.draw();
            }
            let until = [
                self.end,
                self.stop_at,
                self.rest_at,
                self.fade_out_at,
                self.line.end,
                self.source.next.as_ref().map_or(NEVER, |n| n.at),
            ]
            .into_iter()
            .fold(NEVER, Frame::min);
            let n = ((until - now).min((frames - done) as Frame)) as usize;

            let (channels, routes) = (self.channels, &self.routes);
            let into_line = (now - self.line.start) as usize;
            let at = now - self.source.at;
            missing += self.source.read(at, n, channels, |skipped, sound| {
                for route in routes {
                    let Some(bus) = buses.get_mut(route.output) else {
                        continue;
                    };
                    let bus = &mut bus[done + skipped..];
                    let input = sound.chunks_exact(channels).map(|f| f[route.input]);
                    if route.slope != 0.0 {
                        let from = into_line + skipped;
                        for (i, (out, s)) in bus.iter_mut().zip(input).enumerate() {
                            *out += s * (route.gain + route.slope * (from + i) as f32);
                        }
                    } else if route.gain != 0.0 {
                        for (out, s) in bus.iter_mut().zip(input) {
                            *out += s * route.gain;
                        }
                    }
                }
            });
            self.played += n as Frame;
            done += n;
        }
        (true, missing)
    }
}
