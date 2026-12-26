// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::Command as HardwareCommand;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::Sinks;
use spwk_hal::api::TrackPower;
use spwk_hal::api::Turns;
use spwk_runtime::api::Connection;
use spwk_runtime::api::Request;
use spwk_runtime::api::Runtime;
use spwk_runtime::api::Snapshot;
use spwk_runtime::api::StopKey;
use spwk_shared_kernel::api::Clock;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeBackend;
use spwk_testkit::api::FakeClock;

use super::messages::Messages;
use super::*;
use crate::operation_desk::OperationBusy;
use crate::operation_desk::OperationDesk;

pub(super) const ID: ConnectionId = ConnectionId::new(1);

#[derive(Debug)]
struct Sink(Sender<Event>);

impl EventSink for Sink {
    fn report(&self, event: Event) {
        self.0.send(event).unwrap();
    }
}

#[derive(Debug)]
struct Alarms(Sender<Alarm>);

impl AlarmSink for Alarms {
    fn raise(&self, alarm: Alarm) {
        self.0.send(alarm).unwrap();
    }
}

/// Runs the operation runtime on the thread of the test.
#[derive(Debug)]
pub(super) struct Desk {
    runtime: Runtime,
    turns: Arc<Turns>,
    station: Option<FakeStation>,
    events: Receiver<Event>,
    snapshot: Snapshot,
    clock: FakeClock,
}

impl Desk {
    pub(super) fn new(
        station: Option<(FakeStation, TrackPowerSupport)>,
        messages: &Messages,
    ) -> (Self, stop::Desk) {
        let (sink, events) = mpsc::channel();
        let clock = FakeClock::default();
        let turns = Arc::<Turns>::default();
        let heard = station.as_ref().map(|(station, _)| station.clone());
        let mut lanes = Vec::new();
        let (alarm_sink, alarms) = mpsc::channel();
        let connections = station.into_iter().map(|(station, support)| {
            let sinks = Sinks {
                events: Box::new(Sink(sink.clone())),
                alarms: Box::new(Alarms(alarm_sink.clone())),
                messages: messages.sink(ID),
            };
            let (backend, lane) =
                FakeBackend::connect(station.clone(), support, Box::new(clock.clone()), sinks);
            lanes.push(("Station".to_owned(), station, lane));
            Connection {
                id: ID,
                name: "Station".to_owned(),
                stop_key: StopKey::default(),
                backend: Box::new(backend),
            }
        });
        let connections = connections.collect();
        let stop = stop::Desk::new(lanes, alarms, Arc::clone(&turns), clock.clone());
        let desk = Self {
            runtime: Runtime::new(connections, Arc::clone(&turns), clock.now()),
            turns,
            station: heard,
            events,
            snapshot: Snapshot::default(),
            clock,
        };
        (desk, stop)
    }
}

impl OperationDesk for Desk {
    fn snapshot(&mut self) -> &Snapshot {
        if let Some(station) = &self.station {
            station.settle();
        }
        for event in self.events.try_iter() {
            self.runtime.hear(ID, event, event.at);
        }
        self.snapshot = self.runtime.snapshot();
        &self.snapshot
    }

    fn may_run_on(&self) -> bool {
        self.runtime.snapshot().may_run_on()
    }

    fn ask(&mut self, request: Request) -> Result<(), OperationBusy> {
        let turn = self.turns.now();
        self.runtime.request(request, turn, self.clock.now());
        Ok(())
    }
}

/// A runtime that has not dealt with what came in, takes nothing more and still tells what it knew
/// before.
#[derive(Debug, Default)]
pub(super) struct BusyDesk(pub(super) Snapshot);

impl OperationDesk for BusyDesk {
    fn snapshot(&mut self) -> &Snapshot {
        &self.0
    }

    fn may_run_on(&self) -> bool {
        true
    }

    fn ask(&mut self, _request: Request) -> Result<(), OperationBusy> {
        Err(OperationBusy)
    }
}

pub(super) fn operate(station: &FakeStation, support: TrackPowerSupport, start: Start) -> Window {
    let mut window = Start {
        station: Some((station.clone(), support)),
        ..start
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Num5);
    window
}

fn toggled(window: &Window) -> Option<Toggled> {
    let control = window.harness.get_by_label("Track power");
    control.accesskit_node().toggled()
}

#[test]
fn track_power_is_switched_through_the_runtime_and_shows_what_is_reported() {
    let station = FakeStation::new(TrackPower::On);
    let mut window = operate(&station, TrackPowerSupport::Switched, Start::default());
    window.harness.get_by_value("Track power off");
    assert_eq!(station.track_power(), TrackPower::Off);
    window.harness.get_by_label("Track power").click();
    window.harness.run();
    window.harness.run();
    window.harness.get_by_value("Track power on");
    assert_eq!(toggled(&window), Some(Toggled::True));
    assert_eq!(station.track_power(), TrackPower::On);

    station.set_answers(Answers::Never);
    window.press(Modifiers::NONE, Key::Space);
    window.harness.run();
    window.harness.get_by_value("Switching track power off…");
    assert_eq!(toggled(&window), Some(Toggled::True));
}

#[test]
fn only_what_the_backend_offers_is_shown() {
    let station = FakeStation::new(TrackPower::On);
    let window = operate(&station, TrackPowerSupport::None, Start::default());
    assert!(window.harness.query_by_label("Track power").is_none());

    let mut window = operate(&station, TrackPowerSupport::Reported, Start::default());
    window.harness.get_by_value("Track power on");
    let control = window.harness.get_by_label("Track power");
    assert!(control.accesskit_node().is_disabled());
    control.click();
    window.harness.run();
    let switched = |command: &HardwareCommand| *command != HardwareCommand::ReportState;
    assert!(!station.received().iter().any(switched));

    let window = Start::default().open();
    assert!(window.harness.query_by_label("Track power").is_none());
}

#[test]
fn a_command_that_the_runtime_refuses_is_told() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = operate(&station, TrackPowerSupport::Switched, Start::default());
    let (mut desk, stop) = Desk::new(
        Some((station, TrackPowerSupport::Switched)),
        &Messages::default(),
    );
    let busy = BusyDesk(desk.snapshot().clone());
    let trigger = stop.trigger();
    let safety = Safety::new(Box::new(busy), Box::new(stop), trigger);
    window.harness.state_mut().safety = safety;
    window.harness.run();
    window.harness.get_by_label("Track power").click();
    window.harness.run();
    let is_told = |node: &AccessKitNode<'_>| {
        let text = node.value().or_else(|| node.label());
        text.is_some_and(|text| text.starts_with("The command was not carried out"))
    };
    assert!(window.harness.query_by(is_told).is_some());
}

#[test]
fn the_control_fits_into_the_smallest_window_at_every_scale_and_language() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let station = FakeStation::new(TrackPower::Off);
            let start = Start {
                preferences: in_language(language),
                size: smallest(scale.factor()),
                ..Start::default()
            };
            let window = operate(&station, TrackPowerSupport::Switched, start);
            let is_control = |node: &AccessKitNode<'_>| {
                node.toggled() == Some(Toggled::False) && node.role() == Role::Button
            };
            let control = window.harness.get_by(is_control).rect();
            let inside = window.harness.ctx.content_rect();
            assert!(
                inside.contains_rect(control),
                "{language} {scale:?} {control:?}"
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn track_power_look() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = operate(&station, TrackPowerSupport::Switched, Start::default());
    draw_alone(|| window.harness.snapshot("track_power"));
}

#[test]
fn the_status_bar_tells_whether_the_command_station_watches_over_the_connection() {
    let support = TrackPowerSupport::Switched;
    for (offer, answers, expected) in [
        (
            ConnectionWatchdog::None,
            Answers::AtOnce,
            "Station: no connection watchdog",
        ),
        (
            ConnectionWatchdog::WithHeartbeat,
            Answers::AtOnce,
            "Station: connection watchdog on",
        ),
        (
            ConnectionWatchdog::OfTheStation,
            Answers::Never,
            "Station: connection watchdog not on",
        ),
    ] {
        let station = FakeStation::new(TrackPower::Off).with_watchdog(offer);
        station.set_answers(answers);
        let window = operate(&station, support, Start::default());
        let bar = window.harness.get_by_role_and_label(Role::Status, "Status");
        let text = plain(expected);
        let state = window
            .harness
            .get_by(|node| plain_value(node) == Some(text.clone()));
        assert!(bar.rect().contains_rect(state.rect()), "{expected}");
    }
    let window = Start::default().open();
    assert!(window.harness.query_by_role(Role::Status).is_none());
}

#[test]
fn the_status_bar_warns_while_nothing_but_the_program_can_stop_a_layout_with_power() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = operate(&station, TrackPowerSupport::Switched, Start::default());
    let warning = "No emergency-stop input outside the app is enabled";
    assert!(window.harness.query_by_value(warning).is_none());
    for is_shown in [true, false] {
        window.harness.get_by_label("Track power").click();
        window.harness.run();
        window.harness.run();
        let shown = window.harness.query_by_value(warning);
        assert_eq!(shown.is_some(), is_shown);
    }
}

/// The text without the marks around a name that Fluent adds.
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

fn plain_value(node: &AccessKitNode<'_>) -> Option<String> {
    node.value().map(|value| plain(&value))
}

#[test]
fn a_window_gives_a_sign_of_life_also_without_a_frame() {
    let mut window = Start::default().open();
    let before = window.beats.get();
    let context = window.harness.ctx.clone();
    window
        .harness
        .state_mut()
        .logic(&context, &mut Frame::_new_kittest());
    assert_eq!(window.beats.get(), before + 1);
}
