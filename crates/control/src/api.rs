//! Everything the window can ask for, as one message each.

use std::path::PathBuf;

use anyhow::Result;
use serde::Deserialize;
use serde_json::{Value, json};
use wyvern_live_show::edit::{Edit, Spot};
use wyvern_live_show::{Control, Id};

use crate::{Desk, Request};

#[derive(Debug, Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
pub enum Call {
    Control { control: Control },
    Start { cue: Id },
    Preview { cue: Id },
    Stop { cue: Id },
    Pause { cue: Id },
    Resume { cue: Id },
    ChooseList { list: Id },
    StandBy { cue: Option<Id> },
    Edit { edit: Edit, merge: Option<String> },
    AddFiles { files: Vec<PathBuf>, to: Spot },
    SetFile { cue: Id, file: PathBuf },
    Undo,
    Redo,
    Lock { locked: bool },
    New,
    Open { path: PathBuf },
    Save { path: Option<PathBuf> },
    CanRecover,
    Recover,
    ForgetRecovery,
    Recheck,
    Measured { file: PathBuf, seconds: Option<f64> },
    Wave { file: PathBuf, buckets: usize },
    Document,
    Devices,
}

impl Desk {
    /// May wait for the disk, so not for a thread that must stay lively.
    pub fn call(&self, call: Call) -> Result<Value> {
        let mut answer = Value::Null;
        match call {
            Call::Control { control } => self.request(Request::Do(control)),
            Call::Start { cue } => self.start(cue),
            Call::Preview { cue } => self.preview(cue),
            Call::Stop { cue } => self.stop(cue),
            Call::Pause { cue } => self.pause(cue),
            Call::Resume { cue } => self.resume(cue),
            Call::ChooseList { list } => self.choose_list(list),
            Call::StandBy { cue } => self.stand_by(cue),
            Call::Edit { edit, merge } => answer = json!(self.edit(edit, merge)?),
            Call::AddFiles { files, to } => answer = json!(self.add_files(files, to)?),
            Call::SetFile { cue, file } => answer = json!(self.set_file(cue, file)?),
            Call::Undo => self.undo()?,
            Call::Redo => self.redo()?,
            Call::Lock { locked } => self.lock(locked),
            Call::New => self.new_show()?,
            Call::Open { path } => self.open(path)?,
            Call::Save { path } => self.save(path)?,
            Call::CanRecover => answer = json!(self.can_recover()),
            Call::Recover => self.recover()?,
            Call::ForgetRecovery => self.forget_recovery(),
            Call::Recheck => self.recheck(),
            Call::Measured { file, seconds } => self.measured(file, seconds),
            Call::Wave { file, buckets } => answer = json!(self.wave(file, buckets)?),
            Call::Document => answer = json!(self.document()),
            Call::Devices => answer = json!(self.devices()),
        }
        Ok(answer)
    }
}
