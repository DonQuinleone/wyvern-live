#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "macos"))]
mod media;
mod menu;
#[cfg_attr(target_os = "macos", path = "screen_mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "screen_web.rs")]
mod screen;

use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};
use wyvern_live_control::{Call, Desk, Driver, Event, Options};

/// Keeps the computer and its displays awake for as long as it is held.
#[derive(Default)]
struct Awake(Mutex<Option<keepawake::KeepAwake>>);

#[tauri::command]
async fn call(desk: State<'_, Desk>, app: AppHandle, call: Call) -> Result<Value, String> {
    if let Call::Lock { locked } = call {
        stay_awake(&app, locked);
    }
    let desk = desk.inner().clone();
    tauri::async_runtime::spawn_blocking(move || desk.call(call))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
}

fn stay_awake(app: &AppHandle, on: bool) {
    let held = on.then(|| {
        keepawake::Builder::default()
            .display(true)
            .idle(true)
            .reason("A show is running")
            .app_name("Wyvern Live")
            .app_reverse_domain("dev.wyvern.live")
            .create()
    });
    let held = held.and_then(|h| h.inspect_err(|e| eprintln!("cannot stay awake: {e}")).ok());
    *app.state::<Awake>().0.lock().unwrap() = held;
}

/// The show named on the command line, once.
#[tauri::command]
fn named_show(named: State<'_, Mutex<Option<PathBuf>>>) -> Option<PathBuf> {
    named.lock().unwrap().take()
}

/// Leaves without asking, once the window has.
#[tauri::command]
fn leave(app: AppHandle, desk: State<'_, Desk>) {
    desk.forget_recovery();
    app.exit(0);
}

fn main() {
    let named = std::env::args_os().nth(1).map(PathBuf::from);
    let named = named.and_then(|p| std::path::absolute(p).ok());
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(named))
        .manage(Awake::default())
        .menu(menu::build)
        .on_menu_event(|app, event| {
            let _ = app.emit_to("main", "menu", event.id().as_ref());
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let options = Options {
                cache: app.path().app_cache_dir()?.join("sound"),
                recovery: app.path().app_data_dir()?.join("recovered.wyvernlive"),
                driver: Driver::Device,
            };
            screen::start(app.handle());
            let desk = Desk::new(options, move |event| tell(&handle, event))?;
            app.manage(desk);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.emit_to("main", "menu", "quit");
                }
                WindowEvent::Focused(true) => {
                    if let Some(desk) = window.try_state::<Desk>() {
                        desk.recheck();
                    }
                }
                _ => (),
            }
        })
        .invoke_handler(tauri::generate_handler![
            call,
            named_show,
            leave,
            screen::displays,
            screen::films
        ])
        .build(tauri::generate_context!())
        .expect("the app starts")
        .run(|app, event| {
            // Only `leave` gives a code.
            if let RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
                let _ = app.emit_to("main", "menu", "quit");
            }
        });
}

fn tell(app: &AppHandle, event: Event) {
    if let Event::Document { document } = &event {
        // The window reads each film's length.
        let scope = app.asset_protocol_scope();
        let files = document.show.cues().into_iter().filter_map(|c| c.file());
        for file in files {
            let _ = scope.allow_file(file);
        }
    }
    if !matches!(event, Event::Picture { .. } | Event::Clock { .. }) {
        let _ = app.emit_to("main", "show", &event);
    }
    screen::tell(app, event);
}
