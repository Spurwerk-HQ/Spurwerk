// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The other threads of the app around the stop path: a runtime that keeps every command queue
//! full, a UI thread that is blocked, and processor load.

use std::hint::black_box;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::Duration;

use crate::clock::{now_ns, sleep_until};
use crate::latch::Watched;
use crate::link::Feedback;

/// A hang the harness asks a thread for: it neither works nor beats until this time.
#[derive(Default)]
pub struct Hang {
    until_ns: AtomicU64,
}

impl Hang {
    /// Hangs the thread from its next loop until `until_ns`.
    pub fn until(&self, until_ns: u64) {
        self.until_ns.store(until_ns, Ordering::SeqCst);
    }

    /// Sleeps through a requested hang; returns whether there was one.
    fn sleep_through(&self) -> bool {
        let until = self.until_ns.load(Ordering::SeqCst);
        if until > now_ns() {
            sleep_until(until);
            true
        } else {
            false
        }
    }
}

/// One command queue the runtime fills, and the writer to wake when it put something in.
pub struct QueueEnd {
    pub sender: SyncSender<u64>,
    pub feedback: Arc<Feedback>,
}

/// The runtime: puts drive commands into every queue as long as it takes them, and beats every
/// millisecond. A full queue refuses the send, so the runtime never waits on it.
pub fn spawn_runtime(queues: Vec<QueueEnd>, beat: Arc<Watched>, hang: Arc<Hang>) -> io::Result<()> {
    thread::Builder::new()
        .name("runtime".into())
        .spawn(move || {
            let mut seq = 1;
            loop {
                if hang.sleep_through() {
                    continue;
                }
                beat.beat();
                for q in &queues {
                    let mut sent = false;
                    while q.sender.try_send(seq).is_ok() {
                        seq += 1;
                        sent = true;
                    }
                    if sent && let Some(t) = q.feedback.writer.get() {
                        t.unpark();
                    }
                }
                thread::sleep(Duration::from_millis(1));
            }
        })
        .map(drop)
}

/// How the UI thread behaves between trials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiMode {
    /// A frame every 16 ms.
    Free,
    /// Blocked for 2 s at a time, beating in between: never long enough for its watchdog.
    Blocked,
}

/// The UI thread: it takes no part in the stop path and only beats.
pub fn spawn_ui(mode: UiMode, beat: Arc<Watched>, hang: Arc<Hang>) -> io::Result<()> {
    let pause = match mode {
        UiMode::Free => Duration::from_millis(16),
        UiMode::Blocked => Duration::from_secs(2),
    };
    thread::Builder::new()
        .name("ui".into())
        .spawn(move || {
            loop {
                if hang.sleep_through() {
                    continue;
                }
                beat.beat();
                thread::sleep(pause);
            }
        })
        .map(drop)
}

/// Starts `n` threads at normal priority that keep a logical processor busy each.
pub fn spawn_hogs(n: usize) -> io::Result<()> {
    for i in 0..n {
        thread::Builder::new().name(format!("hog-{i}")).spawn(|| {
            let mut x: u64 = 1;
            loop {
                x = black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
            }
        })?;
    }
    Ok(())
}
