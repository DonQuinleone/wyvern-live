//! The whole of it but the window, against an engine that keeps time without a device.

use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use wyvern_live_control::*;
use wyvern_live_show::edit::{Edit, Spot};
use wyvern_live_show::*;

const END: Spot = Spot {
    list: 1,
    group: None,
    before: None,
};

struct Theatre {
    control: Desk,
    events: Receiver<Event>,
    folder: tempfile::TempDir,
}

fn theatre() -> Theatre {
    let folder = tempfile::tempdir().unwrap();
    let options = Options {
        cache: folder.path().join("cache"),
        recovery: folder.path().join("recovery/show.wyvernlive"),
        driver: Driver::Null,
    };
    let (tx, events) = mpsc::channel();
    let control = Desk::new(options, move |event| {
        let _ = tx.send(event);
    });
    Theatre {
        control: control.unwrap(),
        events,
        folder,
    }
}

impl Theatre {
    fn wait<T>(&self, what: &str, mut found: impl FnMut(Event) -> Option<T>) -> T {
        let until = Instant::now() + Duration::from_secs(10);
        while let Ok(event) = self.events.recv_timeout(until - Instant::now()) {
            if let Some(found) = found(event) {
                return found;
            }
        }
        panic!("never saw {what}");
    }

    fn ready(&self) -> Document {
        self.wait("every file ready", |event| match event {
            Event::Document { document } => document
                .media
                .values()
                .all(|m| m.ready)
                .then_some(*document),
            _ => None,
        })
    }

    fn running(&self, cues: &[Id]) {
        self.wait(&format!("{cues:?} running"), |event| match event {
            Event::Status { status } => {
                let running: Vec<_> = status.runs.iter().map(|r| r.cue).collect();
                (running == cues).then_some(())
            }
            _ => None,
        });
    }

    fn tone(&self, name: &str, seconds: f64) -> PathBuf {
        let path = self.folder.path().join(name);
        write_wav(&path, (seconds * 44_100.0) as u32);
        path
    }
}

fn write_wav(path: &Path, frames: u32) {
    let size = frames * 4;
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    for half in [1u16, 2] {
        wav.extend(half.to_le_bytes());
    }
    wav.extend(44_100u32.to_le_bytes());
    wav.extend((44_100u32 * 4).to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    for i in 0..frames {
        let sample = (f64::from(i) * 0.05).sin() * 8000.0;
        for _ in 0..2 {
            wav.extend((sample as i16).to_le_bytes());
        }
    }
    std::fs::write(path, wav).unwrap();
}

#[test]
fn a_show_is_built_run_saved_and_opened() {
    let t = theatre();
    let files = vec![t.tone("a.wav", 0.4), t.tone("b.wav", 0.4)];
    let cues = t.control.add_files(files, END).unwrap();
    let document = t.ready();
    let mut second = document.show.cue(cues[1]).unwrap().clone();
    second.start = StartOn::After;
    t.control
        .edit(Edit::Cues { cues: vec![second] }, None)
        .unwrap();

    t.control.request(Request::Do(Control::Go));
    t.wait("sound at an output", |event| match event {
        Event::Status { status } => (status.meters.iter().all(|&m| m > 0.1)).then_some(()),
        _ => None,
    });
    t.running(&cues[1..]);
    t.running(&[]);

    let path = t.folder.path().join("show.wyvernlive");
    t.control.save(Some(path.clone())).unwrap();
    let kept = t.control.document();
    assert!(!kept.unsaved);
    t.control.new_show().unwrap();
    assert!(t.control.document().show.cues().is_empty());
    t.control.open(path).unwrap();
    assert_eq!(t.control.document().show, kept.show);
}

#[test]
fn a_dragged_fader_is_undone_as_one() {
    let t = theatre();
    let memo = |notes: &str| {
        let mut cue = Cue::new(2, Kind::Memo);
        cue.notes = notes.into();
        Edit::Cues { cues: vec![cue] }
    };
    let add = Edit::Add {
        cues: vec![Kind::Memo],
        to: END,
    };
    t.control.edit(add, None).unwrap();
    for notes in ["a", "ab", "abc"] {
        t.control.edit(memo(notes), Some("notes".into())).unwrap();
    }
    let notes = || t.control.document().show.cue(2).unwrap().notes.clone();
    assert_eq!(notes(), "abc");
    t.control.undo().unwrap();
    assert_eq!(notes(), "");
    t.control.redo().unwrap();
    assert_eq!(notes(), "abc");
}

#[test]
fn a_locked_show_runs_but_does_not_change() {
    let t = theatre();
    let add = || Edit::Add {
        cues: vec![Kind::Wait { seconds: 60.0 }],
        to: END,
    };
    t.control.edit(add(), None).unwrap();
    t.control.lock(true);
    assert!(t.control.edit(add(), None).is_err());
    assert!(t.control.undo().is_err());
    assert!(t.control.new_show().is_err());
    t.control.request(Request::Start("1".into()));
    t.running(&[2]);
}

#[test]
fn a_new_show_forgets_what_cues_disarmed() {
    let t = theatre();
    let wait = Kind::Wait { seconds: 60.0 };
    let add = |cues| Edit::Add { cues, to: END };
    t.control.edit(add(vec![wait.clone()]), None).unwrap();
    let target = Some(2);
    t.control
        .edit(add(vec![Kind::Disarm { target }]), None)
        .unwrap();
    t.control.request(Request::Start("2".into()));
    t.control.new_show().unwrap();
    t.control.edit(add(vec![wait]), None).unwrap();
    t.control.request(Request::Start("1".into()));
    t.running(&[2]);
}

#[test]
fn a_message_goes_out_when_its_cue_is_due() {
    let t = theatre();
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let osc = Kind::Osc {
        to: socket.local_addr().unwrap().to_string(),
        address: "/desk/scene".into(),
        args: vec![OscArg::Int(14)],
    };
    let add = Edit::Add {
        cues: vec![Kind::Wait { seconds: 0.3 }, osc],
        to: END,
    };
    t.control.edit(add, None).unwrap();
    let mut cue = t.control.document().show.cue(3).unwrap().clone();
    cue.start = StartOn::After;
    t.control
        .edit(Edit::Cues { cues: vec![cue] }, None)
        .unwrap();
    let start = Instant::now();
    t.control.request(Request::Do(Control::Go));
    let mut buffer = [0; 64];
    let size = socket.recv(&mut buffer).unwrap();
    assert!(buffer[..size].starts_with(b"/desk/scene\0"));
    assert!(start.elapsed() >= Duration::from_millis(290));
}

#[test]
fn a_missing_file_is_reported_and_found_again() {
    let t = theatre();
    let file = t.tone("a.wav", 0.1);
    t.control.add_files(vec![file.clone()], END).unwrap();
    t.ready();
    let away = file.with_extension("away");
    std::fs::rename(&file, &away).unwrap();
    t.control.recheck();
    t.wait("the missing file", |event| match event {
        Event::Document { document } => document
            .problems
            .iter()
            .any(|p| p.text == "File missing: a.wav")
            .then_some(()),
        _ => None,
    });
    std::fs::rename(&away, &file).unwrap();
    t.control.recheck();
    assert!(t.ready().problems.is_empty());
}
