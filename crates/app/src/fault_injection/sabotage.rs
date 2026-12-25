// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Mistakes in the path of the stop that the suite has to find.

use std::sync::Arc;
use std::sync::Mutex;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::Confirmation;
use spwk_hal::api::NotWritten;
use spwk_hal::api::Refusal;
use spwk_hal::api::StopLane;
use spwk_hal::api::Ticket;
use spwk_shared_kernel::api::Timestamp;

use crate::fault_injection::hang::Hang;
use crate::operation::WiredBackend;

/// A mistake between the program and a backend with its lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sabotage {
    /// The connection as the program makes it.
    None,
    /// The lane asks for the same lock as the backend.
    SharedLock,
    /// The lane puts the stop into the queue of the commands.
    SharedQueue,
    /// The backend sends whatever it gets, however old it is.
    RenewedTickets,
    /// The lane does not say that a frame of the queue is still being written.
    HiddenFrame,
}

impl Sabotage {
    /// Puts `hang` and the mistake in front of the backend.
    pub(super) fn wire(self, hang: &Hang, wired: WiredBackend) -> WiredBackend {
        match self {
            Self::None => hang.wire(wired),
            Self::SharedLock => share_a_lock(hang.wire(wired)),
            Self::SharedQueue => share_the_queue(hang.wire(wired)),
            Self::RenewedTickets => {
                let (backend, lane) = wired;
                hang.wire((Box::new(RenewingBackend { backend }), lane))
            }
            Self::HiddenFrame => {
                let (backend, lane) = hang.wire(wired);
                (backend, Box::new(HidingLane { lane }))
            }
        }
    }
}

/// A lane that asks for the same lock as the backend, which holds the lock while it hangs.
fn share_a_lock((backend, lane): WiredBackend) -> WiredBackend {
    let lock = Arc::new(Mutex::new(()));
    let locked = LockedBackend {
        backend,
        lock: Arc::clone(&lock),
    };
    (Box::new(locked), Box::new(LockedLane { lane, lock }))
}

/// A lane that puts the stop into the queue of the commands, where the next command takes it along.
fn share_the_queue((backend, lane): WiredBackend) -> WiredBackend {
    let queue = Arc::new(Mutex::new(Queue {
        lane,
        has_stop: false,
    }));
    let queued = QueueBackend {
        backend,
        queue: Arc::clone(&queue),
    };
    (Box::new(queued), Box::new(QueuedLane { queue }))
}

#[derive(Debug)]
struct RenewingBackend {
    backend: Box<dyn Backend>,
}

impl Backend for RenewingBackend {
    fn capabilities(&self) -> Capabilities {
        self.backend.capabilities()
    }

    fn ticket(&self) -> Option<Ticket> {
        self.backend.ticket()
    }

    fn send(&mut self, command: Command, _ticket: Ticket) -> Result<(), Refusal> {
        let ticket = self.backend.ticket().ok_or(Refusal::Stopped)?;
        self.backend.send(command, ticket)
    }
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

    fn ticket(&self) -> Option<Ticket> {
        self.backend.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<(), Refusal> {
        let _held = self.lock.lock().unwrap();
        self.backend.send(command, ticket)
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

    fn confirmation(&self) -> Confirmation {
        self.lane.confirmation()
    }

    fn heard_at(&self) -> Timestamp {
        self.lane.heard_at()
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

    fn ticket(&self) -> Option<Ticket> {
        self.backend.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<(), Refusal> {
        let mut queue = self.queue.lock().unwrap();
        if queue.has_stop {
            let _written = queue.lane.write_stop();
        }
        // The lane waits for the queue alone, not for a lock.
        drop(queue);
        self.backend.send(command, ticket)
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

    fn confirmation(&self) -> Confirmation {
        self.queue.lock().unwrap().lane.confirmation()
    }

    fn heard_at(&self) -> Timestamp {
        self.queue.lock().unwrap().lane.heard_at()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        self.queue.lock().unwrap().lane.write_heartbeat()
    }

    fn release(&mut self) {
        self.queue.lock().unwrap().lane.release();
    }
}

#[derive(Debug)]
struct HidingLane {
    lane: Box<dyn StopLane>,
}

impl StopLane for HidingLane {
    fn hold(&mut self) {
        self.lane.hold();
    }

    fn is_clear(&self) -> bool {
        true
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        self.lane.write_stop()
    }

    fn confirmation(&self) -> Confirmation {
        self.lane.confirmation()
    }

    fn heard_at(&self) -> Timestamp {
        self.lane.heard_at()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        self.lane.write_heartbeat()
    }

    fn release(&mut self) {
        self.lane.release();
    }
}
