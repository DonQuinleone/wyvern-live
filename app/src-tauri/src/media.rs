//! Serves the show's films to the page over HTTP, as WebKitGTK cannot seek in a film that comes
//! through the application's own scheme.

use std::fs::File;
use std::hash::{BuildHasher, RandomState};
use std::io::{BufRead, BufReader, Read, Result, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;

use tauri::{AppHandle, Manager};

/// The address films are under, which nobody else on this computer can guess.
pub struct Address(pub String);

pub fn serve(app: &AppHandle) -> Result<Address> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let key = [0, 1].map(|n| RandomState::new().hash_one(n));
    let root = format!("/{:016x}{:016x}", key[0], key[1]);
    let address = format!("http://{}{root}", listener.local_addr()?);
    let app = app.clone();
    thread::Builder::new().name("films".into()).spawn(move || {
        for stream in listener.incoming().flatten() {
            let (app, root) = (app.clone(), root.clone());
            thread::spawn(move || answer(stream, &app, &root));
        }
    })?;
    Ok(Address(address))
}

fn answer(mut stream: TcpStream, app: &AppHandle, root: &str) -> Result<()> {
    let mut lines = BufReader::new(stream.try_clone()?).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    let mut from = None;
    for line in lines {
        let line = line?.to_ascii_lowercase();
        if line.is_empty() {
            break;
        }
        if let Some(range) = line.strip_prefix("range: bytes=") {
            from = range
                .split_once('-')
                .and_then(|(from, _)| from.parse().ok());
        }
    }
    let path = request.split(' ').nth(1).and_then(|p| p.strip_prefix(root));
    let path = path.and_then(decode).map(PathBuf::from);
    let Some(path) = path.filter(|p| app.asset_protocol_scope().is_allowed(p)) else {
        return stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
    };
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let start: u64 = from.unwrap_or(0).min(length);
    file.seek(SeekFrom::Start(start))?;
    let status = if from.is_some() {
        format!(
            "206 Partial Content\r\nContent-Range: bytes {start}-{}/{length}",
            length.saturating_sub(1)
        )
    } else {
        "200 OK".into()
    };
    let left = length - start;
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {left}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n"
    )?;
    std::io::copy(&mut file.take(left), &mut stream)?;
    Ok(())
}

fn decode(path: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = path.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(if byte == b'%' {
            let hex = [rest.next()?, rest.next()?];
            u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?
        } else {
            byte
        });
    }
    String::from_utf8(bytes).ok()
}
