//! Sends messages at the moment they are due, away from the thread that runs the show, which must
//! not wait for a network or a port.

use std::collections::HashMap;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::midi;

pub enum Message {
    Osc {
        to: String,
        bytes: Vec<u8>,
    },
    Midi {
        port: Option<String>,
        bytes: Vec<u8>,
    },
}

pub struct Outbox {
    tx: Sender<(Instant, Message)>,
}

impl Outbox {
    pub fn new(failed: impl Fn(String) + Send + 'static) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel::<(Instant, Message)>();
        thread::Builder::new()
            .name("messages".into())
            .spawn(move || {
                let mut post = Post::default();
                let mut waiting: Vec<(Instant, Message)> = Vec::new();
                loop {
                    let next = waiting.first().map(|(due, _)| *due);
                    let wait = next.map_or(Duration::MAX, |due| {
                        due.saturating_duration_since(Instant::now())
                    });
                    match rx.recv_timeout(wait) {
                        Ok(message) => {
                            let at = waiting.partition_point(|(due, _)| *due <= message.0);
                            waiting.insert(at, message);
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            let (_, message) = waiting.remove(0);
                            if let Err(why) = post.send(&message) {
                                failed(why);
                            }
                        }
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            })?;
        Ok(Self { tx })
    }

    pub fn send(&self, due: Instant, message: Message) {
        let _ = self.tx.send((due, message));
    }
}

#[derive(Default)]
struct Post {
    socket: Option<UdpSocket>,
    found: HashMap<String, SocketAddr>,
    midi: midi::Outputs,
}

impl Post {
    fn send(&mut self, message: &Message) -> Result<(), String> {
        match message {
            Message::Midi { port, bytes } => self.midi.send(port, bytes),
            Message::Osc { to, bytes } => {
                let failed = |e: std::io::Error| format!("OSC to {to}: {e}");
                let address = match self.found.get(to) {
                    Some(address) => *address,
                    None => {
                        let mut found = to.to_socket_addrs().map_err(failed)?;
                        let address = found.find(SocketAddr::is_ipv4);
                        let address = address.ok_or_else(|| format!("OSC to {to}: not found"))?;
                        self.found.insert(to.clone(), address);
                        address
                    }
                };
                if self.socket.is_none() {
                    self.socket = Some(UdpSocket::bind("0.0.0.0:0").map_err(failed)?);
                }
                let socket = self.socket.as_ref().unwrap();
                socket.send_to(bytes, address).map(|_| ()).map_err(failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_leave_when_due_whatever_order_they_came_in() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let to = socket.local_addr().unwrap().to_string();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let outbox = Outbox::new(|why| panic!("{why}")).unwrap();
        let start = Instant::now();
        for (wait, name) in [(120, b"b"), (40, b"a")] {
            let bytes = name.to_vec();
            let message = Message::Osc {
                to: to.clone(),
                bytes,
            };
            outbox.send(start + Duration::from_millis(wait), message);
        }
        let mut buffer = [0; 8];
        for (wait, name) in [(40, b'a'), (120, b'b')] {
            socket.recv(&mut buffer).unwrap();
            assert_eq!(buffer[0], name);
            assert!(start.elapsed() >= Duration::from_millis(wait));
        }
    }
}
