//! Lets the window's page run in an ordinary browser during development, against the real show:
//!
//!     cargo run -p wyvern-live-control --example bridge -- show.wyvernlive
//!
//! `POST /api/call` takes a `Call`, `GET /api/events` streams events.
//! It listens to this computer only. With `--silent` it runs without a device.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use wyvern_live_control::{Desk, Driver, Options};

type Listeners = Arc<Mutex<Vec<Sender<String>>>>;

fn main() -> anyhow::Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let silent = args.iter().any(|a| a == "--silent");
    args.retain(|a| a != "--silent");
    let folder = std::env::temp_dir().join("wyvern-live-bridge");
    let options = Options {
        cache: folder.join("sound"),
        recovery: folder.join("recovered.wyvernlive"),
        driver: if silent { Driver::Null } else { Driver::Device },
    };
    let listeners = Listeners::default();
    let tell = listeners.clone();
    let desk = Desk::new(options, move |event| {
        let text = serde_json::to_string(&event).expect("events are plain data");
        tell.lock()
            .unwrap()
            .retain(|l| l.send(text.clone()).is_ok());
    })?;
    if let Some(show) = args.first() {
        desk.open(show.into())?;
    }
    println!("bridge ready");
    for stream in TcpListener::bind("127.0.0.1:1441")?.incoming() {
        let (desk, listeners) = (desk.clone(), listeners.clone());
        thread::spawn(move || {
            let _ = answer(stream?, &desk, &listeners);
            anyhow::Ok(())
        });
    }
    Ok(())
}

fn answer(mut stream: TcpStream, desk: &Desk, listeners: &Listeners) -> anyhow::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut size = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
            size = n.trim().parse()?;
        }
        if line.trim().is_empty() {
            break;
        }
    }
    let mut body = vec![0; size];
    reader.read_exact(&mut body)?;
    match first.split(' ').nth(1) {
        Some("/api/events") => {
            let (tx, rx) = channel();
            listeners.lock().unwrap().push(tx);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n: begin\n\n"
            )?;
            for text in rx {
                write!(stream, "data: {text}\n\n")?;
            }
        }
        Some("/api/call") => {
            let answer = serde_json::from_slice(&body)
                .map_err(anyhow::Error::from)
                .and_then(|call| desk.call(call));
            let (status, text) = match answer {
                Ok(value) => ("200 OK", value.to_string()),
                Err(why) => ("400 Bad Request", format!("{why:#}")),
            };
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                text.len()
            )?;
        }
        _ => write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n"
        )?,
    }
    Ok(())
}
