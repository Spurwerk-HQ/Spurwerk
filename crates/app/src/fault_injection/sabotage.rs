// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Mistakes in the path of the stop that the suite has to find.

use std::sync::Arc;
use std::sync::Mutex;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::NotWritten;
use spwk_hal::api::Refusal;
use spwk_hal::api::StopLane;

use crate::operation::WiredConnection;

/// A lane that asks for the same lock as the backend, which holds the lock while it hangs.
pub(super) fn share_a_lock((mut connection, lane): WiredConnection) -> WiredConnection {
    let lock = Arc::new(Mutex::new(()));
    connection.backend = Box::new(LockedBackend {
        backend: connection.backend,
        lock: Arc::clone(&lock),
    });
    (connection, Box::new(LockedLane { lane, lock }))
}

/// A lane that puts the stop into the queue of the commands, where the next command takes it along.
pub(super) fn share_the_queue((mut connection, lane): WiredConnection) -> WiredConnection {
    let queue = Arc::new(Mutex::new(Queue {
        lane,
        has_stop: false,
    }));
    connection.backend = Box::new(QueueBackend {
        backend: connection.backend,
        queue: Arc::clone(&queue),
    });
    (connection, Box::new(QueuedLane { queue }))
}

#[derive(Debug)]
struct LockedBackend {
    backend: Box<dyn Backend>,
    lock: Arc<Mutex<()>>,
}

impl Backend for LockedBackend {
    fn capabilities(&self) -> Capabilities {
        self.backend.capabilities()
    }

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
        let _held = self.lock.lock().unwrap();
        self.backend.send(command)
    }
}

#[derive(Debug)]
struct LockedLane {
    lane: Box<dyn StopLane>,
    lock: Arc<Mutex<()>>,
}

impl StopLane for LockedLane {
    fn hold(&mut self) {
        self.lane.hold();
    }

    fn is_clear(&self) -> bool {
        self.lane.is_clear()
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        let _held = self.lock.lock().unwrap();
        self.lane.write_stop()
    }

    fn is_confirmed(&self) -> bool {
        self.lane.is_confirmed()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        self.lane.write_heartbeat()
    }

    fn release(&mut self) {
        self.lane.release();
    }
}

#[derive(Debug)]
struct Queue {
    lane: Box<dyn StopLane>,
    has_stop: bool,
}

#[derive(Debug)]
struct QueueBackend {
    backend: Box<dyn Backend>,
    queue: Arc<Mutex<Queue>>,
}

impl Backend for QueueBackend {
    fn capabilities(&self) -> Capabilities {
        self.backend.capabilities()
    }

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
        let mut queue = self.queue.lock().unwrap();
        if queue.has_stop {
            let _written = queue.lane.write_stop();
        }
        // The lane waits for the queue alone, not for a lock.
        drop(queue);
        self.backend.send(command)
    }
}

#[derive(Debug)]
struct QueuedLane {
    queue: Arc<Mutex<Queue>>,
}

impl StopLane for QueuedLane {
    fn hold(&mut self) {
        self.queue.lock().unwrap().lane.hold();
    }

    fn is_clear(&self) -> bool {
        self.queue.lock().unwrap().lane.is_clear()
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        self.queue.lock().unwrap().has_stop = true;
        Ok(())
    }

    fn is_confirmed(&self) -> bool {
        self.queue.lock().unwrap().lane.is_confirmed()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        self.queue.lock().unwrap().lane.write_heartbeat()
    }

    fn release(&mut self) {
        self.queue.lock().unwrap().lane.release();
    }
}
