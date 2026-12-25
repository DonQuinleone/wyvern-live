use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use wyvern_live_show::{MidiKind, MidiMatch};

const NAME: &str = "Wyvern Live";

/// Hears every MIDI input, including those plugged in later, until dropped.
pub struct Listener {
    on: Arc<AtomicBool>,
}

impl Listener {
    pub fn new(heard: impl Fn(MidiKind, u8, u8) + Send + Sync + 'static) -> std::io::Result<Self> {
        let on = Arc::new(AtomicBool::new(true));
        let still_on = on.clone();
        let heard = Arc::new(heard);
        thread::Builder::new().name("midi".into()).spawn(move || {
            let mut connected: HashMap<String, MidiInputConnection<()>> = HashMap::new();
            while still_on.load(Ordering::Relaxed) {
                follow(&mut connected, &heard);
                thread::sleep(Duration::from_secs(1));
            }
        })?;
        Ok(Self { on })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.on.store(false, Ordering::Relaxed);
    }
}

fn follow(
    connected: &mut HashMap<String, MidiInputConnection<()>>,
    heard: &Arc<impl Fn(MidiKind, u8, u8) + Send + Sync + 'static>,
) {
    let Ok(look) = MidiInput::new(NAME) else {
        return;
    };
    let ports = look.ports();
    connected.retain(|id, _| ports.iter().any(|p| p.id() == *id));
    for port in ports {
        let id = port.id();
        if connected.contains_key(&id) {
            continue;
        }
        let Ok(mut input) = MidiInput::new(NAME) else {
            return;
        };
        input.ignore(Ignore::All);
        let heard = heard.clone();
        let listen = move |_, bytes: &[u8], _: &mut ()| {
            if let Some((kind, channel, number)) = read(bytes) {
                heard(kind, channel, number);
            }
        };
        if let Ok(connection) = input.connect(&port, "in", listen, ()) {
            connected.insert(id, connection);
        }
    }
}

/// The kind, channel from 1 and number of a message that means "press" rather than "let go".
fn read(bytes: &[u8]) -> Option<(MidiKind, u8, u8)> {
    let channel = (bytes.first()? & 0x0f) + 1;
    match (bytes[0] & 0xf0, &bytes[1..]) {
        (0x90, &[number, velocity]) if velocity > 0 => Some((MidiKind::Note, channel, number)),
        (0xb0, &[number, value]) if value >= 64 => Some((MidiKind::Control, channel, number)),
        (0xc0, &[number]) => Some((MidiKind::Program, channel, number)),
        _ => None,
    }
}

pub fn matches(on: &MidiMatch, kind: MidiKind, channel: u8, number: u8) -> bool {
    on.message == kind && on.number == number && on.channel.is_none_or(|c| c == channel)
}

pub fn encode(kind: MidiKind, channel: u8, number: u8, value: u8) -> Vec<u8> {
    let channel = channel.clamp(1, 16) - 1;
    let (number, value) = (number.min(127), value.min(127));
    match kind {
        MidiKind::Note => vec![0x90 | channel, number, value],
        MidiKind::Control => vec![0xb0 | channel, number, value],
        MidiKind::Program => vec![0xc0 | channel, number],
    }
}

pub fn outputs() -> Vec<String> {
    let Ok(output) = MidiOutput::new(NAME) else {
        return Vec::new();
    };
    let ports = output.ports();
    ports
        .iter()
        .filter_map(|p| output.port_name(p).ok())
        .collect()
}

/// Connections stay open, because opening one can take longer than a cue can wait.
#[derive(Default)]
pub struct Outputs {
    open: HashMap<Option<String>, MidiOutputConnection>,
}

impl Outputs {
    pub fn send(&mut self, port: &Option<String>, bytes: &[u8]) -> Result<(), String> {
        if let Some(connection) = self.open.get_mut(port) {
            if connection.send(bytes).is_ok() {
                return Ok(());
            }
            self.open.remove(port);
        }
        let mut connection = open(port.as_deref())?;
        connection.send(bytes).map_err(|e| e.to_string())?;
        self.open.insert(port.clone(), connection);
        Ok(())
    }
}

fn open(name: Option<&str>) -> Result<MidiOutputConnection, String> {
    let output = MidiOutput::new(NAME).map_err(|e| e.to_string())?;
    let ports = output.ports();
    let port = match name {
        Some(name) => ports
            .into_iter()
            .find(|p| output.port_name(p).is_ok_and(|n| n == name)),
        None => ports.into_iter().next(),
    };
    let port = port.ok_or_else(|| match name {
        Some(name) => format!("MIDI port missing: {name}"),
        None => "No MIDI ports".into(),
    })?;
    output.connect(&port, "out").map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sent_is_what_is_heard() {
        for kind in [MidiKind::Note, MidiKind::Control, MidiKind::Program] {
            assert_eq!(read(&encode(kind, 10, 14, 100)), Some((kind, 10, 14)));
        }
        assert_eq!(read(&[0x90, 60, 0]), None, "a note off");
        assert_eq!(read(&[0xb0, 60, 0]), None, "a pedal let go");
        assert_eq!(read(&[]), None);
    }
}
