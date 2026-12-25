// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The priority lane of a command station in memory.
//!
//! What it writes arrives at once, whoever holds the command station meanwhile, and waits there
//! until the command station takes it in.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::thread::Thread;

use spwk_hal::api::Confirmation;
use spwk_hal::api::FrameGate;
use spwk_hal::api::NotWritten;
use spwk_hal::api::StopLane;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

/// What the lane wrote, with the time of its arrival.
#[derive(Clone, Copy, Debug)]
pub(super) struct LaneFrame {
    pub(super) at: Timestamp,
    pub(super) kind: LaneFrameKind,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum LaneFrameKind {
    /// The stop, after the lane has taken the connection so many times.
    Stop(u64),
    Heartbeat,
}

/// Which stop the command station has confirmed.
#[derive(Debug, Default)]
pub(super) struct ConfirmedStop(
    /// How many times the lane had taken the connection, or 0 when no confirmation holds.
    AtomicU64,
);

impl ConfirmedStop {
    pub(super) fn confirm(&self, hold: u64) {
        self.0.store(hold, Ordering::SeqCst);
    }

    /// Takes the confirmation back; returns whether there was one.
    pub(super) fn withdraw(&self) -> bool {
        self.0.swap(0, Ordering::SeqCst) != 0
    }
}

/// The priority lane of a [`FakeBackend`](crate::fake_backend::FakeBackend).
#[derive(Debug)]
pub struct FakeLane {
    pub(super) gate: Arc<FrameGate>,
    pub(super) clock: Arc<dyn Clock>,
    pub(super) heard_at: Arc<TimeSlot>,
    pub(super) frames: Sender<LaneFrame>,
    /// Those who let the command station take in what arrives.
    pub(super) couriers: Vec<Thread>,
    pub(super) confirmed: Arc<ConfirmedStop>,
    /// How many times it has taken the connection.
    pub(super) holds: u64,
}

impl FakeLane {
    fn write(&self, kind: LaneFrameKind) -> Result<(), NotWritten> {
        let at = self.clock.now();
        let sent = self.frames.send(LaneFrame { at, kind });
        self.couriers.iter().for_each(Thread::unpark);
        sent.map_err(|_unsent| NotWritten)
    }
}

impl StopLane for FakeLane {
    fn hold(&mut self) {
        self.gate.hold();
        self.holds += 1;
    }

    fn is_clear(&self) -> bool {
        self.gate.is_clear()
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        self.write(LaneFrameKind::Stop(self.holds))
    }

    fn confirmation(&self) -> Confirmation {
        let confirmed = self.confirmed.0.load(Ordering::SeqCst);
        if confirmed != 0 && confirmed == self.holds {
            Confirmation::Received
        } else {
            Confirmation::Missing
        }
    }

    fn heard_at(&self) -> Timestamp {
        self.heard_at.get().unwrap_or_default()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        self.write(LaneFrameKind::Heartbeat)
    }

    fn release(&mut self) {
        self.gate.release();
    }
}
