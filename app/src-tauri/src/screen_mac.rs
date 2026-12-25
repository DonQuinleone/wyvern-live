//! Hands the desk's pictures to the native screen, which lives on the main thread.

use std::cell::RefCell;
use std::sync::Arc;

use objc2::MainThreadMarker;
use tauri::AppHandle;
use wyvern_live_control::Event;
use wyvern_live_screen::Screen;
use wyvern_live_show::{Kind, Show};

struct Output {
    screen: Screen,
    show: Arc<Show>,
}

thread_local! {
    static OUTPUT: RefCell<Option<Output>> = const { RefCell::new(None) };
}

#[tauri::command]
pub fn displays() -> Vec<String> {
    OUTPUT.with_borrow(|o| o.as_ref().map(|o| o.screen.displays()).unwrap_or_default())
}

/// The page can read films by itself here.
#[tauri::command]
pub fn films() -> Option<String> {
    None
}

pub fn start(_: &AppHandle) {
    let main_thread = MainThreadMarker::new().expect("setup runs on the main thread");
    OUTPUT.set(Some(Output {
        screen: Screen::new(main_thread),
        show: Arc::default(),
    }));
}

pub fn tell(app: &AppHandle, event: Event) {
    let _ = app.run_on_main_thread(move || {
        OUTPUT.with_borrow_mut(|output| output.as_mut().map(|o| o.follow(event)));
    });
}

impl Output {
    fn follow(&mut self, event: Event) {
        match event {
            Event::Document { document } => {
                self.show = document.show;
                let cues = self.show.cues();
                if cues.iter().any(|c| matches!(c.kind, Kind::Video(_))) {
                    self.screen.place(self.show.video.display.as_deref());
                } else {
                    self.screen.close();
                }
            }
            Event::Status { status } => {
                let standing_by = status.playheads.get(&status.list).copied().flatten();
                let next = status.next.iter().map(|n| n.cue);
                let films = standing_by.into_iter().chain(next).filter_map(|id| {
                    match &self.show.cue(id)?.kind {
                        Kind::Video(v) => Some((v.file.clone()?, v.region.from)),
                        _ => None,
                    }
                });
                self.screen.prepare(&films.collect::<Vec<_>>());
            }
            Event::Picture {
                voice,
                picture,
                clock,
            } => {
                self.screen.set_clock(clock);
                self.screen.picture(voice, picture);
            }
            Event::Clock { clock } => self.screen.set_clock(clock),
            Event::Notice { .. } => (),
        }
    }
}
