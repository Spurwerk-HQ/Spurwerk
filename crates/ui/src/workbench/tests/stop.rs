// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_emergency_stop::api::LaneDuty;
use spwk_emergency_stop::api::LaneStep;
use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_shared_kernel::api::Clock;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeClock;
use spwk_testkit::api::FakeLane;

use super::operation::operate;
use super::*;
use crate::stop_desk::StopDesk;
use crate::stop_desk::StopTrigger;

/// Runs the latch and the lanes on the thread of the test.
#[derive(Debug)]
pub(super) struct Desk {
    latch: Latch,
    lanes: Vec<(ConnectionId, FakeLane, LaneDuty)>,
    inputs: (Sender<StopInput>, Receiver<StopInput>),
    /// A thread that is silent.
    silent: Option<Watched>,
    clock: FakeClock,
}

#[derive(Debug)]
struct Trigger(Sender<StopInput>);

impl StopTrigger for Trigger {
    fn trigger(&self, input: StopInput) {
        // A test may have replaced the desk.
        let _received = self.0.send(input);
    }
}

impl Desk {
    pub(super) fn new(lanes: Vec<(ConnectionId, String, FakeLane)>, clock: FakeClock) -> Self {
        let names = lanes.iter().map(|(id, name, _)| (*id, name.clone()));
        let latch = Latch::new(names);
        let lane = |(id, _, lane)| (id, lane, LaneDuty::default());
        Self {
            latch,
            lanes: lanes.into_iter().map(lane).collect(),
            inputs: mpsc::channel(),
            silent: None,
            clock,
        }
    }

    pub(super) fn trigger(&self) -> Arc<dyn StopTrigger> {
        Arc::new(Trigger(self.inputs.0.clone()))
    }
}

impl StopDesk for Desk {
    fn state(&mut self) -> &LatchState {
        for input in self.inputs.1.try_iter() {
            self.latch
                .trigger(StopCause::Input(input), self.clock.now());
        }
        if let Some(silent) = self.silent.take() {
            self.latch
                .trigger(StopCause::Silence(silent), self.clock.now());
        }
        for (id, lane, duty) in &mut self.lanes {
            loop {
                match duty.next(self.latch.stop(), lane.is_confirmed(), self.clock.now()) {
                    LaneStep::Hold => lane.hold(),
                    LaneStep::Write => {
                        lane.write_stop().unwrap();
                        duty.note_written();
                    }
                    LaneStep::Release => lane.release(),
                    LaneStep::AwaitUntil(_) | LaneStep::Await | LaneStep::Rest => break,
                }
            }
            if let Some((number, progress)) = duty.progress() {
                self.latch.follow(*id, number, progress);
            }
        }
        self.latch.state()
    }

    fn release(&mut self, number: StopNumber) {
        self.latch.release(number);
    }
}

const BY_CONTROL: &str = "emergency-stop-by-control";
const BY_SHORTCUT: &str = "emergency-stop-by-shortcut";

fn on_linux() -> Start {
    Start {
        platform: Platform::Linux,
        ..Start::default()
    }
}

/// A window of an operation whose track has power.
fn powered() -> (FakeStation, Window) {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = operate(&station, TrackPowerSupport::Switched, on_linux());
    window.harness.get_by_label("Track power").click();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::On);
    (station, window)
}

impl Window {
    /// Runs until what the user did has come back from the operation.
    fn settle(&mut self) {
        for _ in 0..3 {
            self.harness.run();
        }
    }

    fn is_stopped(&self, title: &'static str) -> bool {
        let title = self.text(title);
        self.harness.query_by_value(&title).is_some()
    }
}

#[test]
fn the_control_stops_the_layout_until_the_user_releases_it() {
    let (station, mut window) = powered();
    window.harness.get_by_label("Emergency stop").click();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(window.is_stopped(BY_CONTROL));
    window.harness.get_by_value("Station: confirmed");
    let control = Role::Button;
    window
        .harness
        .get_by_role_and_label(control, "Emergency stop active");

    // Activating the track power switches nothing and leads to the release.
    window.harness.get_by_label("Track power").click();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::Off);
    assert_eq!(window.focused().as_deref(), Some("Release emergency stop"));

    window.press(Modifiers::NONE, Key::Enter);
    window.settle();
    assert!(!window.is_stopped(BY_CONTROL));
    assert_eq!(station.track_power(), TrackPower::Off);
    assert_eq!(window.focused().as_deref(), Some("Emergency stop"));
    let released = "Emergency stop released. Track power is off.";
    window.harness.get_by_role_and_label(Role::Status, released);
    window.harness.get_by_label("Track power").click();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::On);
}

#[test]
fn the_keys_stop_the_layout_from_a_menu_and_from_a_dialog() {
    for (held, key) in [
        (Modifiers::SHIFT, Key::Escape),
        (Modifiers::NONE, Key::Pause),
    ] {
        let (station, mut window) = powered();
        window.press(Modifiers::COMMAND, Key::Comma);
        assert!(window.has_dialog());
        window.press(held, key);
        window.settle();
        assert_eq!(station.track_power(), TrackPower::Off);
        assert!(window.is_stopped(BY_SHORTCUT));
        assert!(window.has_dialog(), "the dialog stays");
        window
            .harness
            .get_by_label("Release emergency stop")
            .click();
        window.settle();
        assert!(!window.is_stopped(BY_SHORTCUT));

        let (station, mut window) = powered();
        window.press(Modifiers::NONE, Key::F10);
        window.press(Modifiers::NONE, Key::ArrowDown);
        window.press(held, key);
        window.settle();
        assert_eq!(station.track_power(), TrackPower::Off);
        assert!(window.harness.query_by_role(Role::Menu).is_some());
    }
}

#[test]
fn the_keys_stop_the_layout_also_from_a_field_that_waits_for_keys() {
    let mut window = on_linux().open();
    window.open_shortcuts();
    window.tab_to("Build");
    window.press(Modifiers::NONE, Key::Enter);
    window.press(Modifiers::SHIFT, Key::Escape);
    window.settle();
    assert!(window.is_stopped(BY_SHORTCUT));
    assert!(window.saved.borrow().is_empty());
}

#[test]
fn a_silent_station_is_told_and_the_band_is_a_part_of_the_window() {
    let (station, mut window) = powered();
    station.set_answers(Answers::Never);
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    window.harness.get_by_value("Station: sent");
    for _ in 0..4 {
        window.press(Modifiers::NONE, Key::F6);
        window.settle();
        if window.focused().as_deref() == Some("Release emergency stop") {
            return;
        }
    }
    panic!("F6 does not lead to the band");
}

#[test]
fn the_stop_is_there_without_a_command_station() {
    let mut window = Start::default().open();
    window.harness.get_by_label("Emergency stop").click();
    window.settle();
    assert!(window.is_stopped(BY_CONTROL));
    window
        .harness
        .get_by_value("No command station is connected.");
}

#[test]
fn everything_fits_into_the_smallest_window_at_every_scale_and_language() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let station = FakeStation::new(TrackPower::Off);
            let start = Start {
                preferences: in_language(language),
                size: smallest(scale.factor()),
                ..Start::default()
            };
            let mut window = operate(&station, TrackPowerSupport::Switched, start);
            window.press(Modifiers::NONE, Key::Pause);
            window.settle();
            let inside = window.harness.ctx.content_rect();
            let mut before = Rect::NOTHING;
            for label in [
                "emergency-stop-release",
                "emergency-stop-active",
                "track-power",
            ] {
                let label = window.text(label);
                let place = window.harness.get_by_label(&label).rect();
                assert!(
                    inside.contains_rect(place),
                    "{language} {scale:?} {label} {place:?}"
                );
                if label != window.text("emergency-stop-release") {
                    let is_apart = !place.intersects(before);
                    assert!(is_apart, "{language} {scale:?} {label}");
                    before = place;
                }
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn emergency_stop_look() {
    let (_station, mut window) = powered();
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    draw_alone(|| window.harness.snapshot("emergency_stop"));
}

#[test]
fn the_band_says_which_watchdog_stopped_the_layout() {
    for (silent, title) in [
        (Watched::Windows, "emergency-stop-by-window-watchdog"),
        (Watched::Runtime, "emergency-stop-by-runtime-watchdog"),
    ] {
        let (station, mut window) = powered();
        let support = TrackPowerSupport::Switched;
        let (operation, mut stop) = operation::Desk::new(Some((station.clone(), support)));
        stop.silent = Some(silent);
        let trigger = stop.trigger();
        let safety = Safety::new(Box::new(operation), Box::new(stop), trigger);
        window.harness.state_mut().safety = safety;
        window.settle();
        assert!(window.is_stopped(title), "{silent:?}");
        assert_eq!(station.track_power(), TrackPower::Off);
    }
}
