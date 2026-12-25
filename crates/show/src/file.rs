//! The show file: readable JSON, with media named relative to it wherever that is possible so
//! that a show folder can be moved whole.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::model::*;

pub const EXTENSION: &str = "wyvernlive";

pub fn load(path: &Path) -> Result<Show> {
    let text = fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
    let mut show: Show =
        serde_json::from_slice(&text).with_context(|| format!("{} is damaged", path.display()))?;
    if show.version > Show::default().version {
        bail!("this show needs a newer version of Wyvern Live");
    }
    let folder = folder(path);
    each_file(&mut show, |file| *file = folder.join(&*file));
    let highest = show.cues().iter().map(|c| c.id).max().unwrap_or(0);
    let lists = show.lists.iter().map(|l| l.id).max().unwrap_or(0);
    show.next_id = show.next_id.max(highest.max(lists) + 1);
    Ok(show)
}

/// Never leaves a half-written show: the old file stays until the new one is safely on disk.
pub fn save(show: &Show, path: &Path) -> Result<()> {
    let folder = folder(path);
    let mut show = show.clone();
    each_file(&mut show, |file| {
        if let Ok(inside) = file.strip_prefix(&folder) {
            *file = inside.to_path_buf();
        }
    });
    let name = path.file_name().context("no file name")?.to_string_lossy();
    let part = folder.join(format!(".{name}.part"));
    let write = || -> Result<()> {
        let mut file = File::create(&part)?;
        file.write_all(&serde_json::to_vec_pretty(&show)?)?;
        file.sync_all()?;
        fs::rename(&part, path)?;
        File::open(&folder)?.sync_all()?;
        Ok(())
    };
    write().with_context(|| format!("could not save {}", path.display()))
}

fn folder(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    path.parent().unwrap_or(Path::new("/")).to_path_buf()
}

fn each_file(show: &mut Show, mut change: impl FnMut(&mut PathBuf)) {
    for cue in show.lists.iter_mut().flat_map(|l| &mut l.cues) {
        cue.walk_mut(&mut |cue| match &mut cue.kind {
            Kind::Audio(AudioCue { file: Some(f), .. })
            | Kind::Video(VideoCue { file: Some(f), .. }) => change(f),
            _ => (),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show_with(files: &[PathBuf]) -> Show {
        let mut show = Show::default();
        for file in files {
            let id = show.new_id();
            show.lists[0].cues.push(Cue::new(
                id,
                Kind::Audio(AudioCue {
                    file: Some(file.clone()),
                    ..AudioCue::default()
                }),
            ));
        }
        show
    }

    #[test]
    fn every_kind_of_cue_survives_saving() {
        let mut show = Show::default();
        let target = Some(9);
        let kinds = [
            Kind::Audio(AudioCue::default()),
            Kind::Video(VideoCue::default()),
            Kind::Fade(FadeCue::default()),
            Kind::Group(GroupCue::default()),
            Kind::Start { target },
            Kind::Stop { target, over: 1.5 },
            Kind::Pause { target },
            Kind::Leave { target, stop: true },
            Kind::GoTo { target },
            Kind::Arm { target },
            Kind::Disarm { target },
            Kind::Wait { seconds: 2.5 },
            Kind::Memo,
            Kind::Osc {
                to: "127.0.0.1:53000".into(),
                address: "/go".into(),
                args: vec![
                    OscArg::Int(1),
                    OscArg::Float(0.5),
                    OscArg::Text("one".into()),
                ],
            },
            Kind::Midi {
                port: Some("Desk".into()),
                message: MidiKind::Program,
                channel: 2,
                number: 14,
                value: 3,
            },
        ];
        let match_ = MidiMatch {
            message: MidiKind::Note,
            channel: None,
            number: 60,
        };
        for kind in kinds {
            let id = show.new_id();
            let mut cue = Cue::new(id, kind);
            cue.number = "12.5".into();
            cue.triggers = vec![Trigger::Key { key: "a".into() }, Trigger::Midi(match_)];
            show.lists[0].cues.push(cue);
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("show.wyvernlive");
        save(&show, &path).unwrap();
        assert_eq!(load(&path).unwrap(), show);
    }

    #[test]
    fn a_moved_show_folder_still_finds_its_media() {
        let dir = tempfile::tempdir().unwrap();
        let (before, after) = (dir.path().join("a"), dir.path().join("b"));
        fs::create_dir(&before).unwrap();
        let elsewhere = PathBuf::from("/elsewhere/rain.wav");
        let show = show_with(&[before.join("audio/wind.wav"), elsewhere.clone()]);
        save(&show, &before.join("show.wyvernlive")).unwrap();
        fs::rename(&before, &after).unwrap();

        let moved = load(&after.join("show.wyvernlive")).unwrap();
        assert_eq!(moved, show_with(&[after.join("audio/wind.wav"), elsewhere]));
    }

    #[test]
    fn a_failed_save_leaves_the_old_show() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("show.wyvernlive");
        save(&show_with(&[]), &path).unwrap();
        // A folder in the way of the temporary file makes the write fail.
        fs::create_dir(dir.path().join(".show.wyvernlive.part")).unwrap();
        assert!(save(&show_with(&[PathBuf::from("/x.wav")]), &path).is_err());
        assert_eq!(load(&path).unwrap(), show_with(&[]));
    }

    #[test]
    fn a_damaged_or_newer_show_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("show.wyvernlive");
        fs::write(&path, "{\"version\": 1, \"lists\": [").unwrap();
        assert!(load(&path).is_err());
        fs::write(&path, "{\"version\": 99}").unwrap();
        assert!(load(&path).unwrap_err().to_string().contains("newer"));
    }
}
