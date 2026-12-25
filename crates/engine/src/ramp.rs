use wyvern_live_show::{Curve, Frame, LOUDEST, SILENCE};

pub fn amplitude(db: f64) -> f64 {
    if db > SILENCE {
        10f64.powf(db.min(LOUDEST) / 20.0)
    } else {
        0.0
    }
}

pub fn decibels(amplitude: f64) -> f64 {
    if amplitude > 0.0 {
        (20.0 * amplitude.log10()).max(SILENCE)
    } else {
        SILENCE
    }
}

/// A gain that is either still or on its way somewhere, in a voice's own time.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    from: f64,
    to: f64,
    start: Frame,
    end: Frame,
    curve: Curve,
}

impl Ramp {
    pub fn still(gain: f64) -> Self {
        Self {
            from: gain,
            to: gain,
            start: 0,
            end: 0,
            curve: Curve::Linear,
        }
    }

    pub fn over(from: f64, to: f64, frames: Frame) -> Self {
        let mut ramp = Self::still(from);
        ramp.go(0, to, frames, Curve::default());
        ramp
    }

    pub fn go(&mut self, now: Frame, to: f64, frames: Frame, curve: Curve) {
        *self = Self {
            from: self.at(now),
            to,
            start: now,
            end: now.saturating_add(frames),
            curve,
        };
    }

    pub fn moving(&self, now: Frame) -> bool {
        now < self.end
    }

    pub fn end(&self) -> Frame {
        self.end
    }

    pub fn at(&self, now: Frame) -> f64 {
        if now >= self.end {
            return self.to;
        }
        let x = (now - self.start) as f64 / (self.end - self.start) as f64;
        let mix = |a: f64, b: f64, x: f64| a + (b - a) * x;
        let x = match self.curve {
            Curve::EqualPower => return mix(self.from.powi(2), self.to.powi(2), x).sqrt(),
            Curve::S => x * x * (3.0 - 2.0 * x),
            Curve::Linear => x,
            Curve::SlowStart => x * x,
            Curve::FastStart => 1.0 - (1.0 - x) * (1.0 - x),
        };
        mix(self.from.cbrt(), self.to.cbrt(), x).powi(3)
    }
}
