// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A fake MJPEG camera: serves a file of concatenated JPEG pictures as
//! `multipart/x-mixed-replace` over HTTP on the loopback interface, looping, paced at 25 fps.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Interval between pictures at 25 fps.
const FRAME_INTERVAL: Duration = Duration::from_millis(40);
const BOUNDARY: &str = "spwkframe";

/// Splits a file of concatenated JPEG pictures at their SOI and EOI markers.
pub fn split(data: &[u8]) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = None;
    let mut i = 0;
    while i + 1 < data.len() {
        match (data[i], data[i + 1]) {
            (0xFF, 0xD8) if start.is_none() => start = Some(i),
            (0xFF, 0xD9) => {
                if let Some(s) = start.take() {
                    out.push(s..i + 2);
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

fn serve(mut s: TcpStream, data: Arc<Vec<u8>>, frames: Arc<Vec<std::ops::Range<usize>>>) {
    let mut req = [0u8; 1024];
    if s.read(&mut req).is_err() {
        return;
    }
    let _ = s.set_nodelay(true);
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary={BOUNDARY}\r\nCache-Control: no-cache\r\n\r\n"
    );
    if s.write_all(head.as_bytes()).is_err() {
        return;
    }
    let start = Instant::now();
    for (n, r) in (0u32..).zip(frames.iter().cycle()) {
        let due = start + FRAME_INTERVAL * n;
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        let jpeg = &data[r.clone()];
        let part = format!(
            "--{BOUNDARY}\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
            jpeg.len()
        );
        if s.write_all(part.as_bytes()).is_err()
            || s.write_all(jpeg).is_err()
            || s.write_all(b"\r\n").is_err()
        {
            return;
        }
    }
}

/// Serves `file` on `127.0.0.1:port` until the process ends.
pub fn run(file: &str, port: u16) -> Result<(), String> {
    let data = Arc::new(std::fs::read(file).map_err(|e| e.to_string())?);
    let frames = Arc::new(split(&data));
    eprintln!(
        "serving {} pictures of {file} on 127.0.0.1:{port}",
        frames.len()
    );
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    for s in listener.incoming().flatten() {
        let (d, f) = (Arc::clone(&data), Arc::clone(&frames));
        std::thread::spawn(move || serve(s, d, f));
    }
    Ok(())
}
