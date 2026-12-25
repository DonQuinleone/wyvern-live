use std::path::{Path, PathBuf};

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::NSImage;
use objc2_av_foundation::{AVLayerVideoGravityResizeAspect, AVLayerVideoGravityResizeAspectFill};
use objc2_foundation::NSString;
use objc2_quartz_core::{
    CAAutoresizingMask, CALayer, kCAGravityResizeAspect, kCAGravityResizeAspectFill,
};
use wyvern_live_show::Fit;

use crate::film::{Beat, Film};
use crate::playing::{Jump, Moment, Playing};

/// A jump is handed to the player this long before it is due, in seconds.
const AHEAD: f64 = 1.0;

/// A picture loaded into the window, unseen until it is wanted.
pub enum Surface {
    Film(Film),
    Still(Retained<CALayer>),
}

fn is_still(file: &Path) -> bool {
    let extension = file.extension().and_then(|e| e.to_str()).unwrap_or("");
    ["png", "jpg", "jpeg", "webp", "svg"]
        .iter()
        .any(|e| extension.eq_ignore_ascii_case(e))
}

impl Surface {
    pub fn open(file: &Path, from: f64, root: &CALayer, mtm: MainThreadMarker) -> Option<Self> {
        let surface = if is_still(file) {
            let path = NSString::from_str(file.to_str()?);
            let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &path)?;
            let layer = CALayer::new();
            // SAFETY: an image is one of the things a layer can show.
            unsafe { layer.setContents(Some(&image)) };
            Self::Still(layer)
        } else {
            Self::Film(Film::open(file, from, mtm)?)
        };
        let layer = surface.layer();
        layer.setOpacity(0.0);
        layer.setFrame(root.bounds());
        layer.setAutoresizingMask(
            CAAutoresizingMask::LayerWidthSizable | CAAutoresizingMask::LayerHeightSizable,
        );
        root.addSublayer(layer);
        Some(surface)
    }

    fn layer(&self) -> &CALayer {
        match self {
            Self::Film(film) => &film.layer,
            Self::Still(layer) => layer,
        }
    }

    fn dress(&self, fit: Fit, order: f64) {
        self.layer().setZPosition(order);
        // SAFETY: the system's own constants.
        unsafe {
            match (self, fit) {
                (Self::Film(film), Fit::Fit) => film
                    .layer
                    .setVideoGravity(AVLayerVideoGravityResizeAspect.unwrap()),
                (Self::Film(film), Fit::Fill) => film
                    .layer
                    .setVideoGravity(AVLayerVideoGravityResizeAspectFill.unwrap()),
                (Self::Still(layer), Fit::Fit) => layer.setContentsGravity(kCAGravityResizeAspect),
                (Self::Still(layer), Fit::Fill) => {
                    layer.setContentsGravity(kCAGravityResizeAspectFill);
                }
            }
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        self.layer().removeFromSuperlayer();
    }
}

/// One playing of one picture, and what shows it.
pub struct Layer {
    pub playing: Playing,
    file: PathBuf,
    fit: Fit,
    order: f64,
    showing: Surface,
    /// Waits at the place the film will jump to next.
    spare: Option<(Jump, Surface)>,
}

impl Layer {
    pub fn new(playing: Playing, file: PathBuf, fit: Fit, order: f64, showing: Surface) -> Self {
        showing.dress(fit, order);
        Self {
            playing,
            file,
            fit,
            order,
            showing,
            spare: None,
        }
    }

    /// False once it is over.
    pub fn draw(&mut self, host: f64, beat: &Beat, root: &CALayer, mtm: MainThreadMarker) -> bool {
        let Some(moment) = self.playing.at(beat.frame_at(host)) else {
            return false;
        };
        if matches!(self.showing, Surface::Film(_)) {
            self.follow(moment, host, beat, root, mtm);
        }
        self.showing.layer().setOpacity(moment.level as f32);
        true
    }

    fn follow(
        &mut self,
        moment: Moment,
        host: f64,
        beat: &Beat,
        root: &CALayer,
        mtm: MainThreadMarker,
    ) {
        if let Some((jump, spare)) = &mut self.spare
            && moment.played >= jump.after as f64
        {
            // The old film stays up until there is another to show.
            if !matches!(spare, Surface::Film(film) if film.is_shown()) {
                return;
            }
            std::mem::swap(&mut self.showing, spare);
            spare.layer().setOpacity(0.0);
        }
        let place = moment.place;
        let steer = |surface: &mut Surface, frame: f64, played: f64| {
            let Surface::Film(film) = surface else { return };
            let due = beat.host_at(self.playing.when(played));
            if moment.resting || due > host + AHEAD {
                film.rest(frame / beat.rate);
            } else {
                film.play(frame / beat.rate, due);
            }
        };
        steer(&mut self.showing, place.frame, moment.played);
        self.spare = place.jump.and_then(|jump| {
            let to = jump.to as f64;
            let (was, mut spare) = match self.spare.take() {
                Some(spare) => spare,
                None => {
                    let spare = Surface::open(&self.file, to / beat.rate, root, mtm)?;
                    spare.dress(self.fit, self.order);
                    (jump, spare)
                }
            };
            if was == jump {
                steer(&mut spare, to, jump.after as f64);
            } else if let Surface::Film(film) = &mut spare {
                film.rest(to / beat.rate);
            }
            Some((jump, spare))
        });
    }

    pub fn check(&mut self) {
        if let Surface::Film(film) = &mut self.showing {
            film.check();
        }
    }

    /// Seconds a film is behind its sound, unless it rests.
    pub fn late(&self) -> Option<f64> {
        match &self.showing {
            Surface::Film(film) => film.late(),
            Surface::Still(_) => None,
        }
    }
}
