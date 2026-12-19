// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! ADR-0011 rule 4 as written: a lane thread of its own takes the connection from the queue
//! writer at the next frame boundary.
//!
//! The two threads hold separate handles to the connection and hand it over through two flags
//! with sequentially consistent ordering: the queue writer raises `in_frame` and then checks
//! `wanted`, the lane raises `wanted` and then waits for `in_frame` to fall, so at most one of
//! them writes. The lane keeps the connection from the stop until the release.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, Thread};

use super::{LaneParts, Pacer, send_stop, spawn_named, write_drive, write_heartbeat, write_stop};
use crate::clock::{MS, now_ns, park_until};

#[derive(Default)]
struct Gate {
    wanted: AtomicBool,
    in_frame: AtomicBool,
}

impl Gate {
    /// The lane takes the connection once the current frame is written.
    fn take(&self) {
        self.wanted.store(true, Ordering::SeqCst);
        while self.in_frame.load(Ordering::SeqCst) {
            park_until(now_ns() + MS);
        }
    }

    /// The lane gives the connection back to the queue writer.
    fn give(&self, writer: Option<&Thread>) {
        self.wanted.store(false, Ordering::SeqCst);
        if let Some(t) = writer {
            t.unpark();
        }
    }
}

pub fn spawn(p: LaneParts) -> io::Result<()> {
    let LaneParts {
        spec,
        wire,
        feedback,
        slot,
        queue,
        priority,
        repeat,
    } = p;
    let gate = Arc::new(Gate::default());
    let len = spec.frame_len;
    let mut lane_wire = wire.try_clone()?;
    let mut queue_wire = wire;

    let (w_gate, w_slot, w_fb) = (Arc::clone(&gate), Arc::clone(&slot), Arc::clone(&feedback));
    let w_spec = spec.clone();
    spawn_named(format!("queue-writer-{}", spec.name), move || {
        let _ = w_fb.writer.set(thread::current());
        let mut pacer = Pacer::new(&w_spec);
        while let Ok(seq) = queue.recv() {
            if !pacer.wait(len as u64, &w_fb, &w_slot) {
                w_slot.dropped.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            loop {
                w_gate.in_frame.store(true, Ordering::SeqCst);
                if !w_gate.wanted.load(Ordering::SeqCst) {
                    let written = write_drive(&mut queue_wire, seq, len);
                    w_gate.in_frame.store(false, Ordering::SeqCst);
                    if w_gate.wanted.load(Ordering::SeqCst) {
                        w_slot.unpark();
                    }
                    if written.is_err() {
                        return;
                    }
                    pacer.wrote(len as u64);
                    break;
                }
                w_gate.in_frame.store(false, Ordering::SeqCst);
                w_slot.unpark();
                if w_slot.stopped() {
                    w_slot.dropped.fetch_add(1, Ordering::Relaxed);
                    break;
                }
                park_until(now_ns() + MS);
            }
        }
    })?;

    spawn_named(format!("lane-{}", spec.name), move || {
        priority.apply();
        let me = thread::current();
        let _ = slot.thread.set(me.clone());
        let _ = feedback.lane.set(me);
        let mut done = 0;
        loop {
            let trial = slot.stop_trial.load(Ordering::SeqCst);
            let due = slot.heartbeat_due_ns.swap(0, Ordering::SeqCst);
            if due != 0 {
                if done == 0 {
                    gate.take();
                }
                let _ = write_heartbeat(&mut lane_wire, due, len);
                if done == 0 && trial == 0 {
                    gate.give(feedback.writer.get());
                }
            }
            if trial == 0 && done != 0 {
                done = 0;
                gate.give(feedback.writer.get());
            } else if trial != 0 && trial != done {
                if done == 0 {
                    gate.take();
                }
                send_stop(&slot, trial, &feedback, repeat, || {
                    write_stop(&mut lane_wire, trial, len)
                });
                done = trial;
            }
            // `send_stop` and `Gate::take` park too and may consume a heartbeat's wake-up.
            if slot.heartbeat_due_ns.load(Ordering::SeqCst) == 0
                && slot.stop_trial.load(Ordering::SeqCst) == done
            {
                thread::park();
            }
        }
    })
}
