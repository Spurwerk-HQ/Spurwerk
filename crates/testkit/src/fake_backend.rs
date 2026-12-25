// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station in memory, with the backend and the priority lane that drive it.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::FrameGate;
use spwk_hal::api::NotWritten;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::StopLane;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_shared_kernel::api::Clock;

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
    /// Commands wait, as they do behind a slow command station.
    Blocked,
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
}

/// The command station behind a [`FakeBackend`], as someone standing next to it sees it; its
/// clones are the same one.
#[derive(Clone, Debug)]
pub struct FakeStation {
    state: Arc<Mutex<Station>>,
}

#[derive(Debug)]
struct Station {
    track_power: TrackPower,
    answers: Answers,
    queue: QueueFlow,
    frames: Vec<PeerFrame>,
    ways: Option<Ways>,
}

/// The ways of a command station back to the program.
#[derive(Debug)]
struct Ways {
    support: TrackPowerSupport,
    clock: Box<dyn Clock>,
    events: Box<dyn EventSink>,
}

impl FakeStation {
    /// A command station whose track power is `track_power`.
    #[must_use]
    pub fn new(track_power: TrackPower) -> Self {
        Self {
            state: Arc::new(Mutex::new(Station {
                track_power,
                answers: Answers::default(),
                queue: QueueFlow::default(),
                frames: Vec::new(),
                ways: None,
            })),
        }
    }

    /// Sets whether it answers from now on.
    pub fn set_answers(&self, answers: Answers) {
        self.lock().answers = answers;
    }

    /// Sets whether the queue in front of it moves; what waits goes out with the next command.
    pub fn set_queue(&self, queue: QueueFlow) {
        self.lock().queue = queue;
    }

    /// Switches the track power at the command station itself.
    pub fn switch_by_hand(&self, power: TrackPower) {
        let mut station = self.lock();
        station.track_power = power;
        station.report_power();
    }

    /// The power that its track has.
    #[must_use]
    pub fn track_power(&self) -> TrackPower {
        self.lock().track_power
    }

    /// Everything that reached it, in its order.
    #[must_use]
    pub fn frames(&self) -> Vec<PeerFrame> {
        self.lock().frames.clone()
    }

    /// Every command that reached it, in their order.
    #[must_use]
    pub fn received(&self) -> Vec<Command> {
        let command = |frame: &PeerFrame| match frame {
            PeerFrame::Command(command) => Some(*command),
            PeerFrame::StopLocomotives | PeerFrame::StopTrackPower => None,
        };
        self.lock().frames.iter().filter_map(command).collect()
    }

    fn lock(&self) -> MutexGuard<'_, Station> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Station {
    fn take(&mut self, command: Command) {
        self.frames.push(PeerFrame::Command(command));
        if self.answers == Answers::Never {
            return;
        }
        if let Command::SwitchTrackPower(power) = command {
            self.track_power = power;
        }
        self.report_power();
    }

    /// Returns whether it confirms the stop.
    fn stop(&mut self) -> bool {
        let stop = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        self.frames.extend(stop);
        if self.answers == Answers::Never {
            return false;
        }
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

    fn report(&self, report: Report) {
        if let Some(ways) = &self.ways {
            let at = ways.clock.now();
            ways.events.report(Event { at, report });
        }
    }
}

/// A backend that drives a [`FakeStation`].
#[derive(Debug)]
pub struct FakeBackend {
    station: FakeStation,
    support: TrackPowerSupport,
    gate: Arc<FrameGate>,
    queue: VecDeque<(Ticket, Command)>,
}

impl FakeBackend {
    /// Connects to `station`, tells `events` what it reports and offers `support`.
    #[must_use]
    pub fn connect(
        station: FakeStation,
        support: TrackPowerSupport,
        clock: Box<dyn Clock>,
        events: Box<dyn EventSink>,
    ) -> (Self, FakeLane) {
        station.lock().ways = Some(Ways {
            support,
            clock,
            events,
        });
        let gate = Arc::new(FrameGate::default());
        let lane = FakeLane {
            station: station.clone(),
            gate: Arc::clone(&gate),
            is_confirmed: AtomicBool::new(false),
        };
        let backend = Self {
            station,
            support,
            gate,
            queue: VecDeque::new(),
        };
        (backend, lane)
    }

    /// Writes what waits, as the queue writer of a real backend does on a thread of its own.
    fn write_queue(&mut self) {
        let mut station = self.station.lock();
        while station.queue == QueueFlow::Free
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
        Capabilities::default().with_track_power(self.support)
    }

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
        let is_switch = matches!(command, Command::SwitchTrackPower(_));
        if is_switch && self.support != TrackPowerSupport::Switched {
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

    fn release(&mut self) {
        self.gate.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend_contract::BackendFixture;
    use crate::backend_contract::check_backend;
    use crate::fake_clock::FakeClock;

    struct Fixture {
        station: FakeStation,
        support: TrackPowerSupport,
    }

    impl BackendFixture for Fixture {
        type Backend = FakeBackend;
        type Lane = FakeLane;

        fn connect(&self, events: Box<dyn EventSink>) -> (FakeBackend, FakeLane) {
            let clock = Box::new(FakeClock::default());
            FakeBackend::connect(self.station.clone(), self.support, clock, events)
        }

        fn track_power(&self) -> TrackPower {
            self.station.track_power()
        }

        fn frames(&self) -> Vec<PeerFrame> {
            self.station.frames()
        }

        fn switch_by_hand(&self, power: TrackPower) {
            self.station.switch_by_hand(power);
        }

        fn set_queue(&self, queue: QueueFlow) {
            self.station.set_queue(queue);
        }

        fn hang(&self) {
            self.station.set_answers(Answers::Never);
        }
    }

    #[test]
    fn keeps_the_contract_whatever_it_offers() {
        for support in [
            TrackPowerSupport::None,
            TrackPowerSupport::Reported,
            TrackPowerSupport::Switched,
        ] {
            for power in [TrackPower::Off, TrackPower::On] {
                let create = || Fixture {
                    station: FakeStation::new(power),
                    support,
                };
                assert_eq!(check_backend(create), Ok(()), "{support:?} {power:?}");
            }
        }
    }
}
