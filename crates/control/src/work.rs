use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

pub type Work = Box<dyn FnOnce() + Send>;

/// Threads for whatever is too slow for the one that runs the show.
pub struct Workers {
    tx: Sender<Work>,
}

impl Workers {
    pub fn new(name: &str, threads: usize) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel::<Work>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..threads {
            let rx = rx.clone();
            thread::Builder::new().name(name.into()).spawn(move || {
                loop {
                    let work = rx.lock().map(|rx| rx.recv());
                    let Ok(Ok(work)) = work else { return };
                    work();
                }
            })?;
        }
        Ok(Self { tx })
    }

    pub fn add(&self, work: impl FnOnce() + Send + 'static) {
        let _ = self.tx.send(Box::new(work));
    }
}
