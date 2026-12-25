use std::net::{Ipv4Addr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use rosc::{OscPacket, OscType};
use wyvern_live_show::{Control, Osc, OscArg};

/// What a message from outside can ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Do(Control),
    Start(String),
    Stop(String),
    Pause(String),
    Resume(String),
}

/// Stops listening when dropped.
pub struct Listener {
    on: Arc<AtomicBool>,
}

impl Listener {
    pub fn new(settings: &Osc, ask: impl Fn(Request) + Send + 'static) -> std::io::Result<Self> {
        let address = if settings.network {
            Ipv4Addr::UNSPECIFIED
        } else {
            Ipv4Addr::LOCALHOST
        };
        let socket = UdpSocket::bind((address, settings.port))?;
        socket.set_read_timeout(Some(Duration::from_millis(100)))?;
        let on = Arc::new(AtomicBool::new(true));
        let still_on = on.clone();
        thread::Builder::new().name("osc".into()).spawn(move || {
            let mut buffer = [0; 65_536];
            while still_on.load(Ordering::Relaxed) {
                let Ok((size, _)) = socket.recv_from(&mut buffer) else {
                    continue;
                };
                if let Ok((_, packet)) = rosc::decoder::decode_udp(&buffer[..size]) {
                    each(packet, &ask);
                }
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

fn each(packet: OscPacket, ask: &impl Fn(Request)) {
    match packet {
        OscPacket::Message(message) => {
            // Touch controllers send 1 when a button is pressed and 0 when it is let go.
            let let_go = matches!(
                message.args.first(),
                Some(OscType::Int(0) | OscType::Bool(false))
            ) || matches!(message.args.first(), Some(OscType::Float(f)) if *f == 0.0);
            if let Some(request) = read(&message.addr).filter(|_| !let_go) {
                ask(request);
            }
        }
        OscPacket::Bundle(bundle) => bundle.content.into_iter().for_each(|p| each(p, ask)),
    }
}

fn read(address: &str) -> Option<Request> {
    let parts: Vec<_> = address.strip_prefix('/')?.split('/').collect();
    let control = match parts[..] {
        ["go"] => Control::Go,
        ["stop"] => Control::StopAll,
        ["pause"] => Control::PauseAll,
        ["resume"] => Control::ResumeAll,
        ["next"] => Control::Next,
        ["previous"] => Control::Previous,
        ["cue", number, verb] => {
            let number = number.to_string();
            return match verb {
                "start" => Some(Request::Start(number)),
                "stop" => Some(Request::Stop(number)),
                "pause" => Some(Request::Pause(number)),
                "resume" => Some(Request::Resume(number)),
                _ => None,
            };
        }
        _ => return None,
    };
    Some(Request::Do(control))
}

pub fn encode(address: &str, args: &[OscArg]) -> Option<Vec<u8>> {
    let args = args.iter().map(|arg| match arg {
        OscArg::Int(n) => OscType::Int(*n),
        OscArg::Float(n) => OscType::Float(*n),
        OscArg::Text(text) => OscType::String(text.clone()),
    });
    let message = rosc::OscMessage {
        addr: address.into(),
        args: args.collect(),
    };
    rosc::encoder::encode(&OscPacket::Message(message)).ok()
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn messages_become_requests_and_letting_go_does_not() {
        let port = UdpSocket::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let settings = Osc {
            on: true,
            port: port.port(),
            network: false,
        };
        let (tx, rx) = mpsc::channel();
        let _listener = Listener::new(&settings, move |r| tx.send(r).unwrap()).unwrap();
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let send = |address, args: &[OscArg]| {
            let packet = encode(address, args).unwrap();
            socket.send_to(&packet, port).unwrap();
        };
        send("/go", &[OscArg::Float(1.0)]);
        send("/go", &[OscArg::Float(0.0)]);
        send("/nonsense", &[]);
        send("/cue/2.5/start", &[]);
        let next = || rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(next(), Request::Do(Control::Go));
        assert_eq!(next(), Request::Start("2.5".into()));
    }
}
