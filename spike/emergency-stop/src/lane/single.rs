// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One writer thread per connection: it owns the write side, checks the stop slot before every
//! frame and writes queued drive frames only within its pacing and window.
//!
//! The latch, the runtime and the reply reader wake it; waits shorter than
//! [`SHORT_WAIT_NS`](super::SHORT_WAIT_NS) sleep on a high-resolution timer, so a stop can wait at
//! most that long behind a pacing wait.

use std::io;
use std::sync::atomic::Ordering;
use std::thread;

use super::{
    LaneParts, Pacer, SHORT_WAIT_NS, send_stop, spawn_named, write_drive, write_heartbeat,
    write_stop,
};
use crate::clock::{MS, now_ns, park_until, sleep_until};

fn wait_until(at: u64) {
    if at.saturating_sub(now_ns()) < SHORT_WAIT_NS {
        sleep_until(at);
    } else {
        park_until(at);
    }
}

pub fn spawn(p: LaneParts) -> io::Result<()> {
    let LaneParts {
        spec,
        mut wire,
        feedback,
        slot,
        queue,
        priority,
        repeat,
    } = p;
    let len = spec.frame_len;
    spawn_named(format!("link-writer-{}", spec.name), move || {
        priority.apply();
        let me = thread::current();
        let _ = slot.thread.set(me.clone());
        let _ = feedback.writer.set(me.clone());
        let _ = feedback.lane.set(me);
        let mut pacer = Pacer::new(&spec);
        let mut pending = None;
        let mut done = 0;
        loop {
            let trial = slot.stop_trial.load(Ordering::SeqCst);
            if trial != 0 && trial != done {
                send_stop(&slot, trial, &feedback, repeat, || {
                    write_stop(&mut wire, trial, len)
                });
                done = trial;
            }
            if trial == 0 {
                done = 0;
            }
            let due = slot.heartbeat_due_ns.swap(0, Ordering::SeqCst);
            if due != 0 {
                let _ = write_heartbeat(&mut wire, due, len);
            }
            if trial != 0 {
                if pending.take().is_some() {
                    slot.dropped.fetch_add(1, Ordering::Relaxed);
                }
                slot.drop_queue(&queue);
                thread::park();
                continue;
            }
            if pending.is_none() {
                pending = queue.try_recv().ok();
            }
            let Some(seq) = pending else {
                park_until(now_ns() + 10 * MS);
                continue;
            };
            match pacer.ready_at(len as u64, &feedback) {
                Some(at) if at <= now_ns() => {
                    if write_drive(&mut wire, seq, len).is_err() {
                        return;
                    }
                    pacer.wrote(len as u64);
                    pending = None;
                }
                Some(at) => wait_until(at),
                None => park_until(now_ns() + 5 * MS),
            }
        }
    })
}
