//! Shows a desk's pictures on a display, each frame when its sound is heard. The system's own
//! player keeps the time, as a page's videos cannot be started or corrected closely enough.
//!
//! Everything here belongs to the main thread.

#![cfg(target_os = "macos")]

mod film;
mod layer;
mod playing;
mod screen;
mod window;

pub use screen::Screen;
