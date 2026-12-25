use std::ffi::c_void;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_av_foundation::{
    AVMediaTypeAudio, AVPlayer, AVPlayerItem, AVPlayerItemStatus, AVPlayerLayer, AVPlayerStatus,
    AVURLAsset,
};
use objc2_core_media::{CMClock, CMTime};
use objc2_foundation::{
    NSDictionary, NSKeyValueObservingOptions, NSObject, NSObjectNSKeyValueObserverRegistration,
    NSString, NSURL, ns_string,
};
use wyvern_live_control::Clock;

/// A film this far from its sound, in seconds, is put right. Less cannot be seen.
const WORTH: f64 = 0.005;

fn time(seconds: f64) -> CMTime {
    // SAFETY: plain arithmetic.
    unsafe { CMTime::with_seconds(seconds, 1_000_000_000) }
}

/// Seconds of the clock that players are started by.
pub fn host_now() -> f64 {
    // SAFETY: the host's clock always exists and may be read from anywhere.
    unsafe { CMClock::host_time_clock().time().seconds() }
}

/// The engine's clock against the host's.
#[derive(Clone, Copy)]
pub struct Beat {
    frame: f64,
    host: f64,
    pub rate: f64,
}

impl Beat {
    pub fn new(clock: Clock) -> Self {
        let wall = SystemTime::now().duration_since(UNIX_EPOCH);
        let host = host_now();
        let wall = wall.map_or(0.0, |d| d.as_secs_f64() * 1000.0);
        Self {
            frame: clock.frame as f64,
            host: host + (clock.at - wall) / 1000.0,
            rate: clock.rate.into(),
        }
    }

    pub fn frame_at(&self, host: f64) -> f64 {
        self.frame + (host - self.host) * self.rate
    }

    pub fn host_at(&self, frame: f64) -> f64 {
        self.host + (frame - self.frame) / self.rate
    }
}

/// Fills the player's buffers once it can play, as an earlier call would raise an exception.
fn prime(player: &AVPlayer) {
    // SAFETY: called on the main thread, and only once the player is ready.
    unsafe {
        let Some(item) = player.currentItem().filter(|_| is_ready(player)) else {
            return;
        };
        for track in item.tracks() {
            let kind = track.assetTrack().map(|t| t.mediaType());
            if kind.as_deref() == AVMediaTypeAudio {
                track.setEnabled(false);
            }
        }
        player.prerollAtRate_completionHandler(1.0, None);
    }
}

fn is_ready(player: &AVPlayer) -> bool {
    // SAFETY: plain properties.
    unsafe {
        player.status() == AVPlayerStatus::ReadyToPlay
            && player
                .currentItem()
                .is_some_and(|i| i.status() == AVPlayerItemStatus::ReadyToPlay)
    }
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and there is no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Retained<AVPlayer>]
    struct Watch;

    impl Watch {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn changed(
            &self,
            _path: Option<&NSString>,
            _object: Option<&AnyObject>,
            _change: Option<&NSDictionary>,
            _context: *mut c_void,
        ) {
            prime(self.ivars());
        }
    }
);

fn watched() -> [&'static NSString; 2] {
    [ns_string!("status"), ns_string!("currentItem.status")]
}

pub struct Film {
    player: Retained<AVPlayer>,
    item: Retained<AVPlayerItem>,
    pub layer: Retained<AVPlayerLayer>,
    watch: Retained<Watch>,
    /// Where it waits, or ran from last.
    from: f64,
    /// The film's time less the host's, as wanted and as last asked of the player.
    wanted: Option<f64>,
    running: Option<f64>,
}

impl Film {
    pub fn open(file: &Path, from: f64, mtm: MainThreadMarker) -> Option<Self> {
        let url = NSURL::from_file_path(file)?;
        // SAFETY: all on the main thread, and the watch is removed before the player goes.
        unsafe {
            let asset = AVURLAsset::URLAssetWithURL_options(&url, None);
            let item = AVPlayerItem::playerItemWithAsset(&asset, mtm);
            let player = AVPlayer::new(mtm);
            player.setMuted(true);
            player.setAllowsExternalPlayback(false);
            player.setAutomaticallyWaitsToMinimizeStalling(false);
            player.setSourceClock(Some(&CMClock::host_time_clock()));
            let layer = AVPlayerLayer::playerLayerWithPlayer(Some(&player));
            let watch = Watch::alloc(mtm).set_ivars(player.clone());
            let watch: Retained<Watch> = msg_send![super(watch), init];
            for path in watched() {
                player.addObserver_forKeyPath_options_context(
                    &watch,
                    path,
                    NSKeyValueObservingOptions::empty(),
                    std::ptr::null_mut(),
                );
            }
            player.replaceCurrentItemWithPlayerItem(Some(&item));
            let mut film = Self {
                player,
                item,
                layer,
                watch,
                from,
                wanted: None,
                running: None,
            };
            film.cue(from);
            Some(film)
        }
    }

    fn cue(&mut self, at: f64) {
        self.from = at;
        self.wanted = None;
        self.running = None;
        // SAFETY: a seek may come before the player is ready.
        unsafe {
            self.player.pause();
            self.item
                .seekToTime_toleranceBefore_toleranceAfter_completionHandler(
                    time(at),
                    time(0.0),
                    time(0.0),
                    None,
                );
        }
        prime(&self.player);
    }

    /// Waits at a place, ready to start.
    pub fn rest(&mut self, at: f64) {
        if self.running.is_some() || self.from != at {
            self.cue(at);
        }
    }

    /// Plays so that `at` is shown at the moment `host`, waiting there if that is still to come.
    pub fn play(&mut self, at: f64, host: f64) {
        let wanted = at - host;
        self.wanted = Some(wanted);
        let right = self.running.is_some_and(|r| (r - wanted).abs() <= WORTH);
        if right || !is_ready(&self.player) {
            return;
        }
        self.from = at;
        self.running = Some(wanted);
        // SAFETY: the player is ready and does not wait for itself, as this requires.
        unsafe {
            self.player
                .setRate_time_atHostTime(1.0, time(at), time(host));
        }
    }

    /// Seconds behind its sound, unless it rests.
    pub fn late(&self) -> Option<f64> {
        // SAFETY: plain properties.
        let (is, end) = unsafe {
            let is = self.player.currentTime().seconds();
            (is, self.item.duration().seconds())
        };
        // Its end is not a number until it has loaded.
        let should = (host_now() + self.wanted?).max(self.from).min(end);
        Some(should - is)
    }

    /// Starts afresh if it has stalled or strayed.
    pub fn check(&mut self) {
        if self.late().is_some_and(|late| late.abs() > WORTH) {
            self.running = None;
        }
    }

    pub fn is_shown(&self) -> bool {
        // SAFETY: a plain property.
        unsafe { self.layer.isReadyForDisplay() }
    }
}

impl Drop for Film {
    fn drop(&mut self) {
        // SAFETY: each was added once in `open`.
        unsafe {
            for path in watched() {
                self.player.removeObserver_forKeyPath(&self.watch, path);
            }
            self.player.pause();
            self.player.replaceCurrentItemWithPlayerItem(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engines_clock_is_carried_over_to_the_hosts() {
        let wall = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let beat = Beat::new(Clock {
            frame: 48000,
            at: wall.as_secs_f64() * 1000.0 + 500.0,
            rate: 48000,
        });
        // Half a second before the frame is heard. A busy computer may take a while to get here.
        let now = beat.frame_at(host_now());
        assert!((24000.0..25000.0).contains(&now), "{now}");
        assert!((beat.host_at(now + 480.0) - host_now() - 0.01).abs() < 0.02);
    }
}
