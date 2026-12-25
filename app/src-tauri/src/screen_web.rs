//! The window that pictures are shown in, kept open for as long as the show has any.

use tauri::utils::config::BackgroundThrottlingPolicy;
use tauri::{
    AppHandle, Emitter, Listener, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use wyvern_live_control::{Desk, Document, Event};
use wyvern_live_show::Kind;

use crate::media::{self, Address};

const LABEL: &str = "screen";

#[tauri::command]
pub fn displays(app: AppHandle) -> Vec<String> {
    let monitors = app.available_monitors().unwrap_or_default();
    monitors.iter().filter_map(|m| m.name().cloned()).collect()
}

/// Where the page finds films.
#[tauri::command]
pub fn films(app: AppHandle) -> Option<String> {
    Some(app.try_state::<Address>()?.0.clone())
}

/// The window hears nothing until its page has loaded, so it is told again then.
pub fn start(app: &AppHandle) {
    match media::serve(app) {
        Ok(address) => drop(app.manage(address)),
        Err(why) => eprintln!("no films: {why}"),
    }
    let handle = app.clone();
    app.listen_any("screen_ready", move |_| {
        let app = handle.clone();
        std::thread::spawn(move || {
            let document = app.state::<Desk>().document();
            let _ = app.emit_to(LABEL, "document", document);
        });
    });
    if std::env::var_os("WYVERN_LIVE_PROOF").is_some() {
        app.listen_any("sync", |event| println!("sync {}", event.payload()));
    }
}

pub fn tell(app: &AppHandle, event: Event) {
    match &event {
        Event::Document { document } => follow(app, document),
        Event::Notice { .. } => (),
        _ => {
            let _ = app.emit_to(LABEL, "show", &event);
        }
    }
}

fn follow(app: &AppHandle, document: &Document) {
    let cues = document.show.cues();
    let films = || cues.iter().filter(|c| matches!(c.kind, Kind::Video(_)));
    if films().next().is_none() {
        if let Some(window) = app.get_webview_window(LABEL) {
            let _ = window.destroy();
        }
        return;
    }
    let window = app.get_webview_window(LABEL).map_or_else(|| open(app), Ok);
    match window {
        Ok(window) => place(&window, document.show.video.display.as_deref()),
        Err(why) => eprintln!("no screen: {why}"),
    }
    let _ = app.emit_to(LABEL, "document", document);
}

fn open(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("screen.html".into()))
        .title("Screen")
        .inner_size(640.0, 360.0)
        .focused(false)
        // A covered window is slowed down until its films stutter.
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .background_color(tauri::window::Color(0, 0, 0, 255))
        .background_throttling(BackgroundThrottlingPolicy::Disabled)
        .build()
        .inspect(|window| drop(window.remove_menu()))
}

/// Fills the chosen display, or is an ordinary window when there is none.
fn place(window: &WebviewWindow, display: Option<&str>) {
    let monitors = window.available_monitors().unwrap_or_default();
    let chosen = display.and_then(|name| {
        monitors
            .iter()
            .find(|m| m.name().is_some_and(|n| n == name))
    });
    let filling = window.is_decorated().is_ok_and(|d| !d);
    let here = window.current_monitor().ok().flatten();
    let there = chosen.and_then(|m| m.name()) == here.as_ref().and_then(|m| m.name());
    match chosen {
        Some(_) if filling && there => (),
        Some(monitor) => {
            let _ = window.set_decorations(false);
            let _ = window.set_position(*monitor.position());
            let _ = window.set_size(*monitor.size());
            let _ = window.set_fullscreen(true);
        }
        None if filling => {
            let _ = window.set_fullscreen(false);
            let _ = window.set_decorations(true);
            let _ = window.set_size(tauri::LogicalSize::new(640.0, 360.0));
        }
        None => (),
    }
}
