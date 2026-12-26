// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The priority lane of a command station in memory.
//!
//! What it writes is on its way at once, whoever holds the command station meanwhile. It arrives
//! when the command station takes it in.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::thread::Thread;

use spwk_hal::api::CommandNumber;
use spwk_hal::api::Confirmation;
use spwk_hal::api::FrameGate;
use spwk_hal::api::NotWritten;
use spwk_hal::api::StopLane;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

/// What the lane wrote.
#[derive(Clone, Copy, Debug)]
pub(super) enum LaneFrame {
    Stop {
        /// How many times the lane has taken the connection.
        hold: u64,
        /// The last command that takes no effect any more.
        covers: CommandNumber,
    },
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
    pub(super) heard_at: Arc<TimeSlot>,
    pub(super) frames: Sender<LaneFrame>,
    /// Those who let the command station take in what arrives.
    pub(super) couriers: Vec<Thread>,
    pub(super) confirmed: Arc<ConfirmedStop>,
    /// How many times it has taken the connection.
    pub(super) holds: u64,
}

impl FakeLane {
    fn write(&self, frame: LaneFrame) -> Result<(), NotWritten> {
        let sent = self.frames.send(frame);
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
        self.write(LaneFrame::Stop {
            hold: self.holds,
            covers: self.gate.covered(),
        })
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
        self.write(LaneFrame::Heartbeat)
    }

    fn release(&mut self) {
        self.gate.release();
    }
}
