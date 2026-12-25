//! Plays the sounds a show asks for, on time, whatever happens to the device underneath.

mod control;
mod disk;
mod driver;
mod engine;
pub mod media;
mod offline;
mod ramp;
mod render;
mod voice;

pub use driver::{DeviceInfo, Driver, OpenOptions, Status, devices};
pub use engine::Engine;
pub use media::{Media, MediaError, Probe, peaks, prepare, probe};
pub use offline::Offline;
pub use render::{MAX_OUTPUTS, Stats, Tap, TapFn};

#[cfg(debug_assertions)]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;
