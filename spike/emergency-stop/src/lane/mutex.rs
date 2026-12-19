// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The naive design: the lane thread and the queue writer share the connection behind a mutex.
//!
//! The queue writer checks the stop before it waits for its pacing and takes the lock after, so a
//! drive frame can follow the stop; the lane waits for the lock as long as a blocked write holds it.

use std::io;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use super::{LaneParts, Pacer, send_stop, spawn_named, write_drive, write_heartbeat, write_stop};
use crate::link::Wire;

fn lock(m: &Mutex<Wire>) -> MutexGuard<'_, Wire> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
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
    let shared = Arc::new(Mutex::new(wire));
    let len = spec.frame_len;

    let (w_shared, w_slot, w_fb) = (
        Arc::clone(&shared),
        Arc::clone(&slot),
        Arc::clone(&feedback),
    );
    let w_spec = spec.clone();
    spawn_named(format!("queue-writer-{}", spec.name), move || {
        let _ = w_fb.writer.set(thread::current());
        let mut pacer = Pacer::new(&w_spec);
        while let Ok(seq) = queue.recv() {
            if w_slot.stopped() {
                w_slot.dropped.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            if !pacer.wait(len as u64, &w_fb, &w_slot) {
                w_slot.dropped.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            if write_drive(&mut lock(&w_shared), seq, len).is_err() {
                return;
            }
            pacer.wrote(len as u64);
        }
    })?;

    spawn_named(format!("lane-{}", spec.name), move || {
        priority.apply();
        let me = thread::current();
        let _ = slot.thread.set(me.clone());
        let _ = feedback.lane.set(me);
        let mut done = 0;
        loop {
            let due = slot.heartbeat_due_ns.swap(0, Ordering::SeqCst);
            if due != 0 {
                let _ = write_heartbeat(&mut lock(&shared), due, len);
            }
            let trial = slot.stop_trial.load(Ordering::SeqCst);
            if trial == 0 {
                done = 0;
            } else if trial != done {
                send_stop(&slot, trial, &feedback, repeat, || {
                    write_stop(&mut lock(&shared), trial, len)
                });
                done = trial;
            }
            // `send_stop` parks too and may consume a heartbeat's wake-up.
            if slot.heartbeat_due_ns.load(Ordering::SeqCst) == 0
                && slot.stop_trial.load(Ordering::SeqCst) == done
            {
                thread::park();
            }
        }
    })
}
