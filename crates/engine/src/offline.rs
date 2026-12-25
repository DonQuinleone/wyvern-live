use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use wyvern_live_show::{Frame, Output, Sound, Voice as Id};

use crate::control::{self, Control};
use crate::disk::Disk;
use crate::media::Media;
use crate::render::{Renderer, Shared, Stats};

/// The whole engine without a device or a clock of its own. It renders to memory when asked.
pub struct Offline {
    control: Control,
    disk: Disk,
    renderer: Renderer,
    shared: Arc<Shared>,
    channels: usize,
}

impl Offline {
    pub fn new(rate: u32, channels: usize) -> Self {
        let shared = Shared::new();
        let (control, disk, renderer) = control::build(rate, None, shared.clone());
        Self {
            control,
            disk,
            renderer,
            shared,
            channels,
        }
    }

    pub fn load(&mut self, path: &Path, media: Media) -> Result<()> {
        self.control.load(path, media)
    }

    pub fn prime(&mut self, path: &Path, positions: &[Frame]) -> Result<()> {
        let (media, old) = self.control.file(path)?;
        let heads = control::read_heads(&media, &old, positions)?;
        self.control.set_heads(path, &media, heads);
        Ok(())
    }

    pub fn send(&mut self, batch: Vec<(Id, Sound)>) -> Vec<(Id, anyhow::Error)> {
        self.control.send(batch)
    }

    pub fn set_outputs(&mut self, outputs: &[Output]) -> Result<()> {
        self.control.set_outputs(outputs)
    }

    /// Renders whole blocks of `block` frames, the last of them shorter if need be.
    pub fn render(&mut self, frames: usize, block: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames * self.channels];
        for part in out.chunks_mut(block * self.channels) {
            self.disk.pump();
            self.renderer.render(part, self.channels, 0);
        }
        out
    }

    pub fn meters(&self, outputs: usize) -> Vec<f32> {
        self.shared.meters(outputs)
    }

    pub fn stats(&self) -> Stats {
        self.shared.stats()
    }
}
