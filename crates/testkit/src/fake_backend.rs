// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station in memory, with the backend and the priority lane that drive it.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::FrameGate;
use spwk_hal::api::Refusal;
use spwk_hal::api::Sinks;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPowerSupport;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::TimeSlot;

use crate::fake_backend::fake_lane::FakeLane;
use crate::fake_backend::fake_locomotives::Locomotives;
use crate::fake_backend::fake_station::FakeStation;
use crate::fake_backend::station::Ways;

mod courier;
pub(crate) mod fake_lane;
mod fake_locomotives;
pub(crate) mod fake_station;
mod fake_track;
mod post;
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
    /// The writer stands still in the middle of the next frame, which goes out only once this ends.
    Stalled,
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
    queue: VecDeque<Waiting>,
}

/// A command in the queue.
#[derive(Clone, Copy, Debug)]
struct Waiting {
    ticket: Ticket,
    number: CommandNumber,
    command: Command,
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
        let clock: Arc<dyn Clock> = Arc::from(clock);
        let (frames, written) = mpsc::channel();
        let confirmed = Arc::default();
        let lane = FakeLane {
            gate: Arc::clone(&gate),
            heard_at: Arc::clone(&heard_at),
            frames,
            couriers: threads.clone(),
            confirmed: Arc::clone(&confirmed),
            holds: 0,
        };
        let mut state = station.lock();
        state.connect(Ways {
            support,
            clock,
            gate: Arc::clone(&gate),
            lane: written,
            confirmed,
            heard_at,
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
        while self.station.is_ready()
            && let Some(next) = self.queue.pop_front()
        {
            if let Some(frame) = self.gate.enter(next.ticket, next.number) {
                self.station.await_flow();
                self.station
                    .lock()
                    .end_frame(&frame, next.number, next.command);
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

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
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
        let number = self.gate.number(ticket).ok_or(Refusal::Stopped)?;
        if command == Command::ReportState {
            self.station.lock().report_link();
        }
        // What is void takes no room.
        self.queue.retain(|old| old.ticket == ticket);
        if self.queue.len() >= QUEUE_SIZE {
            return Err(Refusal::Full);
        }
        self.queue.push_back(Waiting {
            ticket,
            number,
            command,
        });
        self.write_queue();
        Ok(number)
    }
}

#[cfg(test)]
mod tests;
