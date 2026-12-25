// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station in memory, with the backend and the priority lane that drive it.

use std::collections::VecDeque;
use std::fmt::Arguments;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::FrameGate;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Message;
use spwk_hal::api::MessageDirection;
use spwk_hal::api::MessageSink;
use spwk_hal::api::NotWritten;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::fake_locomotives::Locomotives;
use crate::fake_backend::fake_station::FakeStation;
use crate::fake_backend::fake_track::Track;

mod fake_locomotives;
pub(crate) mod fake_station;
mod fake_track;

/// How many commands wait in the queue of a [`FakeBackend`].
const QUEUE_SIZE: usize = 64;

/// Whether the command station does and confirms what it is told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Answers {
    /// At once.
    #[default]
    AtOnce,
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

#[derive(Debug)]
struct Station {
    track_power: TrackPower,
    answers: Answers,
    queue: QueueFlow,
    frames: Vec<PeerFrame>,
    /// When the last command went out.
    taken_at: Option<Timestamp>,
    /// When the stop of every locomotive arrived.
    stops: Vec<Timestamp>,
    watchdog: Watchdog,
    locomotives: Locomotives,
    track: Track,
    link: LinkState,
    ways: Option<Ways>,
}

/// The watchdog over the connection.
#[derive(Clone, Copy, Debug)]
struct Watchdog {
    offer: ConnectionWatchdog,
    state: WatchdogState,
    heard_at: Timestamp,
}

/// The ways of a command station back to the program.
#[derive(Debug)]
struct Ways {
    support: TrackPowerSupport,
    clock: Box<dyn Clock>,
    events: Box<dyn EventSink>,
    alarms: Box<dyn AlarmSink>,
    messages: Box<dyn MessageSink>,
}

impl Station {
    /// Stops the layout when the heartbeats have ended.
    fn watch(&mut self) {
        let Watchdog {
            offer,
            state,
            heard_at,
        } = self.watchdog;
        let is_waiting = offer == ConnectionWatchdog::WithHeartbeat && state == WatchdogState::On;
        let silence = |ways: &Ways| ways.clock.now().since(heard_at);
        let is_silent = self.ways.as_ref().map(silence) >= Some(HEARTBEAT_LIMIT);
        if is_waiting && is_silent {
            self.track_power = TrackPower::Off;
        }
    }

    fn hear_heartbeat(&mut self) {
        if let Some(ways) = &self.ways {
            self.watchdog.heard_at = ways.clock.now();
        }
    }

    fn now(&self) -> Option<Timestamp> {
        self.ways.as_ref().map(|ways| ways.clock.now())
    }

    /// Whether the queue in front of it lets a command through.
    fn is_ready(&self) -> bool {
        match self.queue {
            QueueFlow::Free => true,
            QueueFlow::Blocked => false,
            QueueFlow::OnePer(pause) => match (self.now(), self.taken_at) {
                (Some(now), Some(taken_at)) => now.since(taken_at) >= pause,
                _ => true,
            },
        }
    }

    fn take(&mut self, command: Command) {
        if self.link == LinkState::Lost {
            return;
        }
        self.taken_at = self.now();
        self.frames.push(PeerFrame::Command(command));
        self.note(MessageDirection::Sent, format_args!("{command:?}"));
        if self.answers == Answers::Never {
            return;
        }
        match command {
            Command::SwitchTrackPower(power) => self.track_power = power,
            Command::SwitchOnConnectionWatchdog => {
                self.hear_heartbeat();
                self.watchdog.state = WatchdogState::On;
            }
            Command::Locomotive(address, command) => {
                self.locomotives.take(address, command);
                self.report_locomotive(address);
                return;
            }
            Command::Accessory(address, command) => {
                let heard = self.track.take(address, command);
                self.report_all(heard);
                return;
            }
            Command::ReportState => self.report_all(self.track.known()),
            _ => {}
        }
        self.report_power();
        if self.watchdog.offer != ConnectionWatchdog::None {
            self.report(Report::ConnectionWatchdog(self.watchdog.state));
        }
    }

    /// Returns whether it confirms the stop.
    fn stop(&mut self) -> bool {
        if self.link == LinkState::Lost {
            return false;
        }
        let stop = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        self.frames.extend(stop);
        self.stops.extend(self.now());
        if self.answers == Answers::Never {
            return false;
        }
        self.locomotives.stop();
        self.track_power = TrackPower::Off;
        self.report(Report::Stopped);
        true
    }

    fn report_power(&self) {
        let support = self.ways.as_ref().map(|ways| ways.support);
        if support != Some(TrackPowerSupport::None) {
            self.report(Report::TrackPower(self.track_power));
        }
    }

    fn report_locomotive(&mut self, address: LocomotiveAddress) {
        let reports = self.locomotives.reports(address);
        self.report_all(reports);
    }

    fn report_all(&self, reports: impl IntoIterator<Item = Report>) {
        for report in reports {
            self.report(report);
        }
    }

    fn raise(&self, kind: AlarmKind) {
        if let Some(ways) = &self.ways {
            let at = ways.clock.now();
            ways.alarms.raise(Alarm { at, kind });
        }
    }

    fn report(&self, report: Report) {
        if self.link == LinkState::Lost {
            return;
        }
        if let Some(ways) = &self.ways {
            let at = ways.clock.now();
            self.note(MessageDirection::Received, format_args!("{report:?}"));
            ways.events.report(Event { at, report });
        }
    }

    /// Tells the protocol monitor what is sent or received.
    fn note(&self, direction: MessageDirection, text: Arguments<'_>) {
        if let Some(ways) = &self.ways {
            let at = ways.clock.now();
            ways.messages.note(Message {
                at,
                direction,
                text,
            });
        }
    }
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
        Sinks {
            events,
            alarms,
            messages,
        }: Sinks,
    ) -> (Self, FakeLane) {
        let mut state = station.lock();
        state.ways = Some(Ways {
            support,
            clock,
            events,
            alarms,
            messages,
        });
        let capabilities = Capabilities::default()
            .with_track_power(support)
            .with_connection_watchdog(state.watchdog.offer)
            .with_driving(state.locomotives.support)
            .with_accessories(state.track.accessories)
            .with_feedback(state.track.feedback);
        drop(state);
        let gate = Arc::new(FrameGate::default());
        let lane = FakeLane {
            station: station.clone(),
            gate: Arc::clone(&gate),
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

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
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
        let ticket = self.gate.ticket().ok_or(Refusal::Stopped)?;
        // What a stop voided takes no room.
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

    fn is_confirmed(&self) -> bool {
        self.is_confirmed.load(Ordering::SeqCst)
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        let mut station = self.station.lock();
        if station.link == LinkState::Lost {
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
