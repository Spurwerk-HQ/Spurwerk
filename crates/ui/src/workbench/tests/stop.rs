// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use eframe::egui::Context;
use eframe::egui::ViewportState;
use eframe::egui::accesskit::NodeId;
use spwk_emergency_stop::api::Heard;
use spwk_emergency_stop::api::LaneDuty;
use spwk_emergency_stop::api::LaneStep;
use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::StopOrder;
use spwk_emergency_stop::api::Watched;
use spwk_emergency_stop::api::cause_of_alarm;
use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::LinkState;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_hal::api::Turns;
use spwk_shared_kernel::api::Clock;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeClock;
use spwk_testkit::api::FakeLane;

use super::messages::Messages;
use super::operation::operate;
use super::*;
use crate::operation_desk::OperationDesk;
use crate::project_desk::Changes;
use crate::project_desk::Work;
use crate::stop_desk::LastStop;
use crate::stop_desk::StopDesk;
use crate::stop_desk::StopTrigger;

/// Runs the latch and the lanes on the thread of the test.
#[derive(Debug)]
pub(super) struct Desk {
    latch: Latch,
    turns: Arc<Turns>,
    /// The last stop.
    order: Option<StopOrder>,
    lanes: Vec<Lane>,
    inputs: (Sender<StopInput>, Receiver<StopInput>),
    /// What the one command station raises.
    alarms: Receiver<Alarm>,
    /// A thread that is silent.
    silent: Option<Watched>,
    clock: FakeClock,
}

#[derive(Debug)]
struct Lane {
    id: ConnectionId,
    station: FakeStation,
    writer: FakeLane,
    duty: LaneDuty,
    link: LinkState,
}

impl Lane {
    /// Takes in what `alarm` says about the connection.
    fn hear(&mut self, alarm: AlarmKind) {
        self.link = match alarm {
            AlarmKind::StopHeld => return,
            AlarmKind::ConnectionLost { .. } => LinkState::Lost,
            AlarmKind::ConnectionReturned => LinkState::Up,
            AlarmKind::StopUndone => self.link,
        };
        self.duty.note_change(self.link);
    }

    /// Does what `order` asks for until only the command station can go on.
    fn work(&mut self, order: Option<StopOrder>, clock: &FakeClock) {
        loop {
            let heard = Heard {
                confirmation: self.writer.confirmation(),
                at: self.writer.heard_at(),
                is_clear: self.writer.is_clear(),
            };
            match self.duty.next(order, heard, clock.now()) {
                LaneStep::Hold => self.writer.hold(),
                LaneStep::Write => {
                    if self.writer.write_stop().is_ok() {
                        self.duty.note_written();
                    }
                    self.station.settle();
                }
                LaneStep::Release => {
                    self.writer.release();
                    self.duty.note_released();
                }
                LaneStep::AwaitUntil(_) | LaneStep::Await | LaneStep::Rest => return,
            }
        }
    }
}

#[derive(Debug)]
struct Trigger(Sender<StopInput>);

/// Stops the layout as the program does when its windows go.
#[derive(Debug)]
pub(super) struct FakeLastStop(pub(super) Arc<dyn StopTrigger>);

impl LastStop for FakeLastStop {
    fn stop_layout(&self) {
        self.0.trigger(StopInput::Quit);
    }
}

impl StopTrigger for Trigger {
    fn trigger(&self, input: StopInput) {
        // A test may have replaced the desk.
        let _received = self.0.send(input);
    }
}

impl Desk {
    pub(super) fn new(
        lanes: Vec<(String, FakeStation, FakeLane)>,
        alarms: Receiver<Alarm>,
        turns: Arc<Turns>,
        clock: FakeClock,
    ) -> Self {
        let names = lanes.iter().map(|(name, ..)| (operation::ID, name.clone()));
        let latch = Latch::new(names);
        let lane = |(_, station, writer)| Lane {
            id: operation::ID,
            station,
            writer,
            duty: LaneDuty::default(),
            link: LinkState::Up,
        };
        Self {
            latch,
            turns,
            order: None,
            lanes: lanes.into_iter().map(lane).collect(),
            inputs: mpsc::channel(),
            alarms,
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
        for alarm in self.alarms.try_iter() {
            for lane in &mut self.lanes {
                if let Some(cause) = cause_of_alarm(lane.id, alarm.kind) {
                    self.latch.trigger(cause, alarm.at);
                }
                lane.hear(alarm.kind);
            }
        }
        if let Some(number) = self.latch.stop() {
            self.turns.begin_stop();
            self.order = Some(StopOrder::Active(number));
        } else {
            self.turns.end_stop(self.turns.now());
            let released = |order: StopOrder| StopOrder::Released(order.number());
            self.order = self.order.map(released);
        }
        for lane in &mut self.lanes {
            lane.work(self.order, &self.clock);
            if let Some((number, progress)) = lane.duty.progress() {
                self.latch.follow(lane.id, number, progress);
            }
        }
        self.latch.state()
    }

    fn release(&mut self, number: StopNumber) {
        self.latch.release(number);
    }
}

/// No window of these tests has more parts that F6 goes through.
const PARTS_OF_WINDOW: usize = 8;

const BY_CONTROL: &str = "emergency-stop-cause-control";
const BY_SHORTCUT: &str = "emergency-stop-cause-shortcut";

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
    pub(super) fn settle(&mut self) {
        for _ in 0..3 {
            self.harness.run();
        }
    }

    fn click_text(&mut self, id: &'static str) {
        let label = self.text(id);
        self.harness.get_by_label(&label).click();
        self.settle();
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
    assert!(window.is_stopped("emergency-stop-complete"));
    assert!(!window.is_stopped("emergency-stop-unconfirmed"));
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

/// Whether F6 with `held` leads to the button with the text `id`.
fn leads_to(window: &mut Window, held: Modifiers, id: &'static str) -> bool {
    let label = window.text(id);
    (0..PARTS_OF_WINDOW).any(|_| {
        window.press(held, Key::F6);
        window.settle();
        window.focused().as_ref() == Some(&label)
    })
}

#[test]
fn the_keys_lead_to_the_warning_after_the_release_in_both_directions() {
    let (station, mut window) = powered();
    station.cut();
    window.settle();
    window.click_text("emergency-stop-release");
    for held in [Modifiers::NONE, Modifiers::SHIFT] {
        assert!(leads_to(&mut window, held, "emergency-stop-close-warning"));
    }
    window.press(Modifiers::NONE, Key::Enter);
    window.settle();
    assert!(!window.is_stopped("emergency-stop-released-unconfirmed"));
    assert!(!leads_to(
        &mut window,
        Modifiers::NONE,
        "emergency-stop-close-warning"
    ));
}

#[test]
fn a_silent_station_is_told_and_the_band_is_a_part_of_the_window() {
    let (station, mut window) = powered();
    station.set_answers(Answers::Never);
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    window.harness.get_by_value("Station: sent");
    assert!(leads_to(
        &mut window,
        Modifiers::NONE,
        "emergency-stop-release"
    ));
}

#[test]
fn nothing_claims_a_stop_that_the_station_has_not_confirmed() {
    let (station, mut window) = powered();
    station.set_answers(Answers::Never);
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    assert!(window.is_stopped("emergency-stop-unconfirmed"));
    assert!(!window.is_stopped("emergency-stop-complete"));
}

#[test]
fn the_warning_about_a_station_outlasts_the_release_until_it_confirms() {
    let (station, mut window) = powered();
    station.cut();
    window.settle();
    assert!(window.is_stopped("emergency-stop-unconfirmed"));
    window
        .harness
        .get_by_label("Release emergency stop")
        .click();
    window.settle();
    assert!(window.is_stopped("emergency-stop-released-unconfirmed"));
    window
        .harness
        .get_by_value("Station: lost. No confirmation. Use the stop on the device itself.");
    let released = "Emergency stop released.";
    window.harness.get_by_role_and_label(Role::Status, released);

    assert_eq!(station.track_power(), TrackPower::On);
    station.restore();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(!window.is_stopped("emergency-stop-released-unconfirmed"));
}

#[test]
fn the_user_closes_the_warning_until_the_next_stop() {
    let (station, mut window) = powered();
    station.cut();
    window.settle();
    window.click_text("emergency-stop-release");
    window.click_text("emergency-stop-close-warning");
    assert!(!window.is_stopped("emergency-stop-released-unconfirmed"));
    assert_eq!(window.focused(), Some(window.text("emergency-stop")));

    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    assert!(window.is_stopped("emergency-stop-unconfirmed"));
    window.click_text("emergency-stop-release");
    assert!(window.is_stopped("emergency-stop-released-unconfirmed"));

    window.click_text("emergency-stop-close-warning");
    station.restore();
    window.settle();
    assert_eq!(
        station.track_power(),
        TrackPower::Off,
        "it still gets the stop"
    );
}

#[test]
fn the_warning_fits_into_the_smallest_window_at_every_scale_and_language() {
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
            station.cut();
            window.settle();
            window.press(Modifiers::NONE, Key::Pause);
            window.settle();
            window.click_text("emergency-stop-release");
            let close = window.text("emergency-stop-close-warning");
            let place = window.harness.get_by_label(&close).rect();
            let inside = window.harness.ctx.content_rect();
            assert!(
                inside.contains_rect(place),
                "{language} {scale:?} {place:?}"
            );
        }
    }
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
    assert!(!window.is_stopped("emergency-stop-complete"));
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
        (Watched::Windows, "emergency-stop-cause-window-watchdog"),
        (Watched::Runtime, "emergency-stop-cause-runtime-watchdog"),
    ] {
        let (station, mut window) = powered();
        let support = TrackPowerSupport::Switched;
        let (operation, mut stop) =
            operation::Desk::new(Some((station.clone(), support)), &Messages::default());
        stop.silent = Some(silent);
        let trigger = stop.trigger();
        let safety = Safety::new(Box::new(operation), Box::new(stop), trigger);
        window.harness.state_mut().safety = safety;
        window.settle();
        assert!(window.is_stopped(title), "{silent:?}");
        assert_eq!(station.track_power(), TrackPower::Off);
    }
}

fn has_closed(commands: &[ViewportCommand]) -> bool {
    commands.contains(&ViewportCommand::Close)
}

/// Runs single frames until the window closes itself; tells whether it did.
fn closes_itself(window: &mut Window) -> bool {
    (0..10).any(|_| {
        window.harness.step();
        has_closed(&window.commands())
    })
}

#[test]
fn quitting_with_track_power_asks_once_stops_the_layout_and_then_quits() {
    let (station, mut window) = powered();
    assert!(window.close().contains(&ViewportCommand::CancelClose));
    assert!(window.is_asking());
    let question = window.harness.get_by_role(Role::AlertDialog);
    let name = question.accesskit_node().label();
    assert_eq!(name.as_deref(), Some("Stop the layout and quit?"));
    assert_eq!(station.track_power(), TrackPower::On, "only asked");

    window.harness.get_by_label("Stop and quit").click();
    assert!(closes_itself(&mut window));
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(!window.close().contains(&ViewportCommand::CancelClose));
    assert!(!window.is_asking());
    assert!(window.is_stopped("emergency-stop-cause-quitting"));
}

/// Notes the elements that the window had drawn when the layout was stopped.
#[derive(Debug)]
struct DrawnAtStop {
    context: Context,
    drawn: Sender<Vec<NodeId>>,
}

impl StopTrigger for DrawnAtStop {
    fn trigger(&self, _input: StopInput) {
        let layers = |viewport: &ViewportState| {
            let layers = viewport.this_pass.widgets.layers();
            let elements = layers.flat_map(|(_, elements)| elements);
            elements.map(|element| element.id.accesskit_id()).collect()
        };
        self.drawn.send(self.context.viewport(layers)).unwrap();
    }
}

/// How the user activates a button.
#[derive(Clone, Copy, Debug)]
enum Way {
    Pointer,
    /// Through assistive technology.
    Assistance,
    Keyboard,
}

#[test]
fn the_layout_stops_before_the_window_is_drawn() {
    for way in [Way::Pointer, Way::Assistance, Way::Keyboard] {
        let mut window = on_linux().open();
        let (mut operation, stop) = operation::Desk::new(None, &Messages::default());
        let busy = operation::BusyDesk(operation.snapshot().clone());
        // The menu bar comes before everything else in the window.
        let file = window.text("menu-file");
        let first = window.harness.get_by_label(&file).accesskit_node();
        let (first, _) = first.locate();
        let (drawn, at_stop) = mpsc::channel();
        let trigger = DrawnAtStop {
            context: window.harness.ctx.clone(),
            drawn,
        };
        window.harness.state_mut().safety =
            Safety::new(Box::new(busy), Box::new(stop), Arc::new(trigger));
        window.settle();
        window.close();
        assert!(window.is_asking());
        let stop = window.harness.get_by_label("Stop and quit");
        match way {
            Way::Pointer => stop.click(),
            Way::Assistance => stop.click_accesskit(),
            Way::Keyboard => {
                window.tab_to("Stop and quit");
                window.harness.key_press(Key::Enter);
            }
        }
        window.settle();
        let drawn = at_stop.try_recv().unwrap();
        assert!(!drawn.contains(&first), "{way:?}: {} elements", drawn.len());
        assert!(at_stop.try_recv().is_err(), "{way:?}: one stop is enough");
        assert!(!window.is_asking());
    }
}

#[test]
fn a_save_that_hangs_holds_up_neither_the_question_nor_the_stop() {
    let (station, mut window) = powered();
    window.files.change(|files| files.state.work = Work::Busy);
    assert!(window.close().contains(&ViewportCommand::CancelClose));
    assert!(window.is_asking());
    window.harness.get_by_label("Stop and quit").click();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(!closes_itself(&mut window), "the save still runs");

    window.files.change(|files| files.state.work = Work::Done);
    assert!(closes_itself(&mut window));
    assert!(!window.close().contains(&ViewportCommand::CancelClose));
}

#[test]
fn the_layout_stops_before_the_question_about_unsaved_changes() {
    let (station, mut window) = powered();
    window
        .files
        .change(|files| files.state.changes = Changes::Unsaved);
    window.close();
    assert!(window.is_asking());
    window.harness.get_by_label("Stop and quit").click();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(!closes_itself(&mut window));
    // Whoever stays after all has a layout that stands.
    window.harness.get_by_label("Cancel").click();
    window.settle();
    assert!(!window.has_dialog());
    assert!(!closes_itself(&mut window));
    assert!(window.is_stopped("emergency-stop-cause-quitting"));
}

#[test]
fn windows_that_go_without_asking_stop_the_layout_first() {
    let (station, mut window) = powered();
    window.harness.state_mut().on_exit();
    window.settle();
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(window.is_stopped("emergency-stop-cause-quitting"));
}

#[test]
fn the_user_can_stay_and_the_layout_goes_on() {
    let (station, mut window) = powered();
    window.close();
    assert_eq!(window.focused().as_deref(), Some("Cancel"));
    window.press(Modifiers::NONE, Key::Enter);
    window.settle();
    assert!(!window.is_asking());
    assert_eq!(station.track_power(), TrackPower::On);
    // The question comes again the next time.
    window.close();
    assert!(window.is_asking());
}

#[test]
fn quitting_asks_nothing_without_track_power_and_after_a_stop() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = operate(&station, TrackPowerSupport::Switched, on_linux());
    assert!(!window.close().contains(&ViewportCommand::CancelClose));
    assert!(!window.is_asking());

    let (_station, mut window) = powered();
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    assert!(!window.close().contains(&ViewportCommand::CancelClose));
    assert!(!window.is_asking());
}

/// What the windows know may be older than what the runtime still has to deal with.
#[test]
fn quitting_asks_while_the_runtime_has_not_dealt_with_what_came_in() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = operate(&station, TrackPowerSupport::Switched, on_linux());
    let support = TrackPowerSupport::Switched;
    let (mut operation, stop) =
        operation::Desk::new(Some((station, support)), &Messages::default());
    let busy = operation::BusyDesk(operation.snapshot().clone());
    assert!(!busy.0.may_run_on());
    let trigger = stop.trigger();
    window.harness.state_mut().safety = Safety::new(Box::new(busy), Box::new(stop), trigger);
    window.settle();
    assert!(window.close().contains(&ViewportCommand::CancelClose));
    assert!(window.is_asking());
}

#[test]
fn the_window_stays_until_a_silent_station_has_confirmed_the_stop() {
    let (station, mut window) = powered();
    station.set_answers(Answers::Never);
    window.close();
    window.harness.get_by_label("Stop and quit").click();
    assert!(!closes_itself(&mut window));
    window.harness.get_by_value("Station: sent");
    assert!(!window.is_asking());
    // Closing again does not get round it.
    assert!(window.close().contains(&ViewportCommand::CancelClose));
}

#[test]
fn a_stop_at_the_command_station_and_a_lost_connection_are_named() {
    let (station, mut window) = powered();
    station.press_stop_key();
    window.settle();
    window
        .harness
        .get_by_value("Emergency stop triggered at Station.");

    let (station, mut window) = powered();
    station.cut();
    window.settle();
    window
        .harness
        .get_by_value("Connection to Station lost. This triggered the emergency stop.");
    window.harness.get_by_value("Station: connection lost");
}
