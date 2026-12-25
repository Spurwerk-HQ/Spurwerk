// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station in memory, with the backend that drives it.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_shared_kernel::api::Clock;

/// Whether the command station does and confirms what it is told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Answers {
    /// At once.
    #[default]
    AtOnce,
    /// Not at all, as if it hung.
    Never,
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
    received: Vec<Command>,
    events: Option<Box<dyn EventSink>>,
}

impl FakeStation {
    /// A command station whose track power is `track_power`.
    #[must_use]
    pub fn new(track_power: TrackPower) -> Self {
        Self {
            state: Arc::new(Mutex::new(Station {
                track_power,
                answers: Answers::default(),
                received: Vec::new(),
                events: None,
            })),
        }
    }

    /// Sets whether it answers from now on.
    pub fn set_answers(&self, answers: Answers) {
        self.lock().answers = answers;
    }

    /// The power that its track has.
    #[must_use]
    pub fn track_power(&self) -> TrackPower {
        self.lock().track_power
    }

    /// Every command that reached it, in their order.
    #[must_use]
    pub fn received(&self) -> Vec<Command> {
        self.lock().received.clone()
    }

    fn lock(&self) -> MutexGuard<'_, Station> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A backend that drives a [`FakeStation`].
#[derive(Debug)]
pub struct FakeBackend {
    station: FakeStation,
    support: TrackPowerSupport,
    clock: Box<dyn Clock>,
}

impl FakeBackend {
    /// Connects to `station`, tells `events` what it reports and offers `support`.
    #[must_use]
    pub fn new(
        station: FakeStation,
        support: TrackPowerSupport,
        clock: Box<dyn Clock>,
        events: Box<dyn EventSink>,
    ) -> Self {
        station.lock().events = Some(events);
        Self {
            station,
            support,
            clock,
        }
    }

    /// Switches the track power at the command station itself.
    pub fn switch_by_hand(&self, power: TrackPower) {
        self.station.lock().track_power = power;
        self.report();
    }

    fn report(&self) {
        let station = self.station.lock();
        if self.support == TrackPowerSupport::None {
            return;
        }
        if let Some(events) = &station.events {
            events.report(Event {
                at: self.clock.now(),
                report: Report::TrackPower(station.track_power),
            });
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
        let mut station = self.station.lock();
        station.received.push(command);
        if station.answers == Answers::Never {
            return Ok(());
        }
        if let Command::SwitchTrackPower(power) = command {
            station.track_power = power;
        }
        drop(station);
        self.report();
        Ok(())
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

        fn connect(&self, events: Box<dyn EventSink>) -> FakeBackend {
            let clock = Box::new(FakeClock::default());
            FakeBackend::new(self.station.clone(), self.support, clock, events)
        }

        fn track_power(&self) -> TrackPower {
            self.station.track_power()
        }

        fn switch_by_hand(&self, backend: &FakeBackend, power: TrackPower) {
            backend.switch_by_hand(power);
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
