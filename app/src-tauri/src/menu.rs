use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as Usual, Submenu};
use tauri::{AppHandle, Wry};

/// The window does the work; items only say which was chosen.
pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str, keys: &str| {
        let keys = Some(keys).filter(|k| !k.is_empty());
        MenuItem::with_id(app, id, text, true, keys)
    };
    let line = || Usual::separator(app);
    let file = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &item("new", "New show", "CmdOrCtrl+N")?,
            &item("open", "Open…", "CmdOrCtrl+O")?,
            &line()?,
            &item("save", "Save", "CmdOrCtrl+S")?,
            &item("save_as", "Save as…", "CmdOrCtrl+Shift+S")?,
            #[cfg(not(target_os = "macos"))]
            &line()?,
            #[cfg(not(target_os = "macos"))]
            &item("quit", "Quit", "CmdOrCtrl+Q")?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &item("undo", "Undo", "CmdOrCtrl+Z")?,
            &item("redo", "Redo", "CmdOrCtrl+Shift+Z")?,
            &line()?,
            &Usual::cut(app, None)?,
            &Usual::copy(app, None)?,
            &Usual::paste(app, None)?,
            &Usual::select_all(app, None)?,
            &line()?,
            &item("duplicate", "Duplicate cues", "CmdOrCtrl+D")?,
            &item("group", "Group cues", "CmdOrCtrl+G")?,
            &item("ungroup", "Ungroup", "CmdOrCtrl+Shift+G")?,
            &item("renumber", "Renumber cues…", "CmdOrCtrl+R")?,
            &item("find", "Find", "CmdOrCtrl+F")?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &item("lock", "Show mode", "CmdOrCtrl+Shift+L")?,
            &line()?,
            &item("larger", "Larger text", "CmdOrCtrl+=")?,
            &item("smaller", "Smaller text", "CmdOrCtrl+-")?,
            &item("usual_size", "Usual text size", "CmdOrCtrl+0")?,
            &line()?,
            &item("settings", "Settings", "CmdOrCtrl+,")?,
        ],
    )?;
    #[cfg(target_os = "macos")]
    {
        let wyvern = Submenu::with_items(
            app,
            "Wyvern Live",
            true,
            &[
                &Usual::about(app, None, None)?,
                &line()?,
                &Usual::hide(app, None)?,
                &Usual::hide_others(app, None)?,
                &line()?,
                // The usual item would quit without asking about an unsaved show.
                &item("quit", "Quit Wyvern Live", "CmdOrCtrl+Q")?,
            ],
        )?;
        Menu::with_items(app, &[&wyvern, &file, &edit, &view])
    }
    #[cfg(not(target_os = "macos"))]
    Menu::with_items(app, &[&file, &edit, &view])
}
