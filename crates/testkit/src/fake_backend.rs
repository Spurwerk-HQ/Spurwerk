// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station in memory, with the backend and the priority lane that drive it.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::Confirmation;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::FrameGate;
use spwk_hal::api::NotWritten;
use spwk_hal::api::Refusal;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPowerSupport;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::fake_locomotives::Locomotives;
use crate::fake_backend::fake_station::FakeStation;
use crate::fake_backend::station::Post;
use crate::fake_backend::station::Ways;

mod courier;
mod fake_locomotives;
pub(crate) mod fake_station;
mod fake_track;
mod station;
/// How many commands wait in the queue of a [`FakeBackend`].
const QUEUE_SIZE: usize = 64;

/// Whether the command station does and confirms what it is told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Answers {
    /// At once.
    #[default]
    AtOnce,
    /// To everything but the stop, which it neither does nor confirms.
    AllButStops,
    /// Not at all, as if it hung.
    Never,
}

/// Whether the command queue in front of the command station moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueueFlow {
    /// Every command goes out at once.
    #[default]
    Free,
    /// Commands wait, as they do behind a command station that takes in nothing.
    Blocked,
    /// One command goes out in each of these times, as to a slow command station.
    OnePer(Duration),
}

/// What reaches a command station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerFrame {
    /// A command out of the queue.
    Command(Command),
    /// The stop of every locomotive.
    StopLocomotives,
    /// The end of the track power that follows the stop.
    StopTrackPower,
    /// A sign of life for its watchdog.
    Heartbeat,
}

/// A backend that drives a [`FakeStation`].
#[derive(Debug)]
pub struct FakeBackend {
    station: FakeStation,
    capabilities: Capabilities,
    gate: Arc<FrameGate>,
    queue: VecDeque<(Ticket, Command)>,
}

impl FakeBackend {
    /// Connects to `station`, tells the sinks what it reports and offers `support`.
    #[must_use]
    pub fn connect(
        station: FakeStation,
        support: TrackPowerSupport,
        clock: Box<dyn Clock>,
        sinks: Sinks,
    ) -> (Self, FakeLane) {
        let gate = Arc::new(FrameGate::default());
        let heard_at = Arc::new(TimeSlot::default());
        heard_at.fill(clock.now());
        let under_way = Arc::default();
        let threads = courier::start(&station, &under_way, sinks);
        let mut state = station.lock();
        state.post = Post::default();
        state.ways = Some(Ways {
            support,
            clock,
            gate: Arc::clone(&gate),
            heard_at: Arc::clone(&heard_at),
            threads,
            under_way,
        });
        let capabilities = Capabilities::default()
            .with_track_power(support)
            .with_connection_watchdog(state.watchdog.offer)
            .with_driving(state.locomotives.support)
            .with_accessories(state.track.accessories)
            .with_feedback(state.track.feedback);
        drop(state);
        let lane = FakeLane {
            station: station.clone(),
            gate: Arc::clone(&gate),
            heard_at,
            is_confirmed: AtomicBool::new(false),
        };
        let backend = Self {
            station,
            capabilities,
            gate,
            queue: VecDeque::new(),
        };
        (backend, lane)
    }

    /// Writes what waits, as the queue writer of a real backend does on a thread of its own.
    fn write_queue(&mut self) {
        let mut station = self.station.lock();
        while station.is_ready()
            && let Some((ticket, command)) = self.queue.pop_front()
        {
            if let Some(_frame) = self.gate.enter(ticket) {
                station.take(command);
            }
        }
    }
}

impl Backend for FakeBackend {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn ticket(&self) -> Option<Ticket> {
        self.gate.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<(), Refusal> {
        let is_offered = match command {
            Command::SwitchTrackPower(_) => {
                self.capabilities.track_power == TrackPowerSupport::Switched
            }
            Command::SwitchOnConnectionWatchdog => {
                self.capabilities.connection_watchdog != ConnectionWatchdog::None
            }
            Command::Locomotive(_, command) => {
                Locomotives::offers(self.capabilities.driving, command)
            }
            Command::Accessory(..) => self.capabilities.accessories != AccessorySupport::None,
            Command::ReportState | _ => true,
        };
        if !is_offered {
            return Err(Refusal::Unsupported);
        }
        if !self.gate.admits(ticket) {
            return Err(Refusal::Stopped);
        }
        if command == Command::ReportState {
            self.station.lock().report_link();
        }
        // What is void takes no room.
        self.queue.retain(|(old, _)| *old == ticket);
        if self.queue.len() >= QUEUE_SIZE {
            return Err(Refusal::Full);
        }
        self.queue.push_back((ticket, command));
        self.write_queue();
        Ok(())
    }
}

/// The priority lane of a [`FakeBackend`].
#[derive(Debug)]
pub struct FakeLane {
    station: FakeStation,
    gate: Arc<FrameGate>,
    heard_at: Arc<TimeSlot>,
    is_confirmed: AtomicBool,
}

impl StopLane for FakeLane {
    fn hold(&mut self) {
        self.gate.hold();
        self.is_confirmed.store(false, Ordering::SeqCst);
    }

    fn is_clear(&self) -> bool {
        self.gate.is_clear()
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        if self.station.lock().stop() {
            self.is_confirmed.store(true, Ordering::SeqCst);
        }
        Ok(())
    }

    fn confirmation(&self) -> Confirmation {
        if self.is_confirmed.load(Ordering::SeqCst) {
            Confirmation::Received
        } else {
            Confirmation::Missing
        }
    }

    fn heard_at(&self) -> Timestamp {
        self.heard_at.get().unwrap_or_default()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        let mut station = self.station.lock();
        if !station.is_plugged_in() {
            return Err(NotWritten);
        }
        station.frames.push(PeerFrame::Heartbeat);
        station.hear_heartbeat();
        Ok(())
    }

    fn release(&mut self) {
        self.gate.release();
    }
}

#[cfg(test)]
mod tests;
