// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Motion;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;

use super::*;
use crate::connection::StopKey;
use crate::snapshot::LayoutPower;

const ID: ConnectionId = ConnectionId::new(1);
const OFF: Command = Command::SwitchTrackPower(TrackPower::Off);
const ON: Command = Command::SwitchTrackPower(TrackPower::On);

/// Notes what it is told and never answers by itself.
#[derive(Debug)]
struct Recorder {
    capabilities: Capabilities,
    commands: Sender<Command>,
    answer: Result<(), Refusal>,
}

impl Backend for Recorder {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
        self.commands.send(command).unwrap();
        self.answer
    }
}

fn start(support: TrackPowerSupport, answer: Result<(), Refusal>) -> (Runtime, Receiver<Command>) {
    start_with(Capabilities::default().with_track_power(support), answer)
}

fn start_with(
    capabilities: Capabilities,
    answer: Result<(), Refusal>,
) -> (Runtime, Receiver<Command>) {
    let (commands, sent) = mpsc::channel();
    let connection = Connection {
        id: ID,
        name: "Test".to_owned(),
        stop_key: StopKey::WithinReach,
        backend: Box::new(Recorder {
            capabilities,
            commands,
            answer,
        }),
    };
    (Runtime::new(vec![connection], at(0)), sent)
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_start(Duration::from_secs(seconds))
}

fn report(runtime: &mut Runtime, power: TrackPower) {
    let report = Report::TrackPower(power);
    runtime.hear(ID, Event { at: at(0), report });
}

fn power(runtime: &Runtime) -> LayoutPower {
    runtime.snapshot().track_power()
}

#[test]
fn starts_without_track_power_whatever_the_command_station_had() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    let commands: Vec<_> = sent.try_iter().collect();
    assert_eq!(commands, [Command::ReportState, OFF]);
    report(&mut runtime, TrackPower::On);
    assert_eq!(power(&runtime), LayoutPower::SwitchingOff);
    report(&mut runtime, TrackPower::Off);
    assert_eq!(power(&runtime), LayoutPower::Off);
    assert_eq!(runtime.deadline(), None);
    assert_eq!(sent.try_iter().count(), 0);
}

#[test]
fn track_power_is_on_only_once_the_command_station_says_so() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off);
    let _start: Vec<_> = sent.try_iter().collect();
    runtime.request(Request::SwitchTrackPower(TrackPower::On), at(1));
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [ON]);
    assert_eq!(power(&runtime), LayoutPower::SwitchingOn);
    report(&mut runtime, TrackPower::On);
    assert_eq!(power(&runtime), LayoutPower::On);
    report(&mut runtime, TrackPower::Off);
    assert_eq!(
        power(&runtime),
        LayoutPower::Off,
        "someone else switched it"
    );
}

#[test]
fn an_answer_that_does_not_come_leaves_the_state_unknown() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off);
    runtime.request(Request::SwitchTrackPower(TrackPower::On), at(1));
    let _before: Vec<_> = sent.try_iter().collect();
    assert_eq!(runtime.deadline(), Some(at(4)));
    runtime.pass_time(at(3));
    assert_eq!(power(&runtime), LayoutPower::SwitchingOn);
    runtime.pass_time(at(4));
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [Command::ReportState]);
    report(&mut runtime, TrackPower::On);
    assert_eq!(power(&runtime), LayoutPower::On);
}

#[test]
fn a_refused_command_leaves_the_state_unknown() {
    let (mut runtime, _sent) = start(TrackPowerSupport::Switched, Err(Refusal::Full));
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    report(&mut runtime, TrackPower::Off);
    runtime.request(Request::SwitchTrackPower(TrackPower::On), at(1));
    assert_eq!(power(&runtime), LayoutPower::Unknown);
}

#[test]
fn a_state_that_could_not_be_asked_for_is_asked_for_again() {
    let (mut runtime, sent) = start(TrackPowerSupport::Reported, Err(Refusal::Stopped));
    assert_eq!(sent.try_iter().count(), 1);
    assert_eq!(runtime.deadline(), Some(at(3)));
    runtime.pass_time(at(2));
    assert_eq!(sent.try_iter().count(), 0);
    runtime.pass_time(at(3));
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [Command::ReportState]);
}

#[test]
fn a_stop_voids_what_was_asked_for() {
    let (mut runtime, _sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off);
    runtime.request(Request::SwitchTrackPower(TrackPower::On), at(1));
    let report = Report::Stopped;
    runtime.hear(ID, Event { at: at(1), report });
    assert_eq!(power(&runtime), LayoutPower::Off);
    assert_eq!(runtime.deadline(), None);
}

#[test]
fn a_backend_is_never_told_what_it_does_not_offer() {
    for support in [TrackPowerSupport::None, TrackPowerSupport::Reported] {
        let (mut runtime, sent) = start(support, Ok(()));
        runtime.request(Request::SwitchTrackPower(TrackPower::On), at(1));
        let commands: Vec<_> = sent.try_iter().collect();
        assert_eq!(commands, [Command::ReportState], "{support:?}");
    }
}

#[test]
fn lost_events_are_asked_for_again() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off);
    let _before: Vec<_> = sent.try_iter().collect();
    runtime.recover(at(1));
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [Command::ReportState]);
}

#[test]
fn a_watchdog_over_the_connection_is_switched_on_and_counts_once_it_is_reported() {
    let watched = |runtime: &Runtime| runtime.snapshot().connections[0].connection_watchdog;
    let offer = ConnectionWatchdog::OfTheStation;
    let capabilities = Capabilities::default().with_connection_watchdog(offer);
    let (mut runtime, sent) = start_with(capabilities, Ok(()));
    let expected = [Command::SwitchOnConnectionWatchdog, Command::ReportState];
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
    assert_eq!(watched(&runtime), None);
    for state in [WatchdogState::On, WatchdogState::Off] {
        let report = Report::ConnectionWatchdog(state);
        runtime.hear(ID, Event { at: at(0), report });
        assert_eq!(watched(&runtime), Some(state));
    }
    runtime.recover(at(1));
    assert_eq!(watched(&runtime), None);
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
}

fn link(runtime: &mut Runtime, link: LinkState, seconds: u64) {
    let event = Event {
        at: at(seconds),
        report: Report::Link(link),
    };
    runtime.hear(ID, event);
}

#[test]
fn a_lost_command_station_is_unknown_and_told_nothing() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off);
    let _start: Vec<_> = sent.try_iter().collect();
    link(&mut runtime, LinkState::Lost, 1);
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    assert!(runtime.snapshot().may_run_on());
    assert_eq!(runtime.snapshot().connections[0].link, LinkState::Lost);
    runtime.request(Request::SwitchTrackPower(TrackPower::On), at(2));
    runtime.pass_time(at(60));
    assert_eq!(sent.try_iter().count(), 0);
}

#[test]
fn a_command_station_that_returns_is_asked_for_its_state_and_not_switched_on() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off);
    runtime.request(Request::SwitchTrackPower(TrackPower::On), at(1));
    report(&mut runtime, TrackPower::On);
    let _start: Vec<_> = sent.try_iter().collect();
    link(&mut runtime, LinkState::Lost, 2);
    link(&mut runtime, LinkState::Up, 9);
    let commands: Vec<_> = sent.try_iter().collect();
    assert!(commands.contains(&Command::ReportState), "{commands:?}");
    assert!(!commands.contains(&ON), "nothing resumes by itself");
    report(&mut runtime, TrackPower::Off);
    assert_eq!(power(&runtime), LayoutPower::Off);
}

const LOCOMOTIVE: LocomotiveAddress = LocomotiveAddress::MIN;

fn start_driving() -> (Runtime, Receiver<Command>) {
    let last_function = FunctionNumber::MAX;
    let driving = DrivingSupport::ByAddress { last_function };
    let capabilities = Capabilities::default().with_driving(driving);
    let (mut runtime, sent) = start_with(capabilities, Ok(()));
    runtime.request(Request::Drive(LOCOMOTIVE, DrivingRequest::Follow), at(0));
    let expected = [
        Command::ReportState,
        Command::Locomotive(LOCOMOTIVE, LocomotiveCommand::Follow),
    ];
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
    (runtime, sent)
}

fn hear_speed(runtime: &mut Runtime, speed: SpeedStep) -> Motion {
    let motion = Motion {
        speed,
        ..Motion::default()
    };
    let report = Report::Motion(LOCOMOTIVE, motion);
    runtime.hear(ID, Event { at: at(0), report });
    motion
}

fn locomotives(runtime: &Runtime) -> usize {
    runtime.snapshot().connections[0].locomotives.len()
}

#[test]
fn a_locomotive_is_driven_once_it_is_followed_and_let_go_only_while_it_stands() {
    let (mut runtime, sent) = start_driving();
    let other = LocomotiveAddress::MAX;
    let full_speed = DrivingRequest::SetSpeed(SpeedStep::MAX);
    let _stands = hear_speed(&mut runtime, SpeedStep::STOP);
    runtime.request(Request::Drive(other, full_speed), at(0));
    runtime.request(Request::Drive(LOCOMOTIVE, DrivingRequest::Follow), at(0));
    assert_eq!(sent.try_iter().count(), 0);
    runtime.request(Request::Drive(LOCOMOTIVE, full_speed), at(0));
    let motion = hear_speed(&mut runtime, SpeedStep::MAX);
    let told: Vec<_> = sent.try_iter().collect();
    assert_eq!(
        told,
        [Command::Locomotive(
            LOCOMOTIVE,
            LocomotiveCommand::Drive(motion)
        )]
    );
    runtime.request(Request::Drive(LOCOMOTIVE, DrivingRequest::LetGo), at(0));
    assert_eq!(locomotives(&runtime), 1);
    let _stands = hear_speed(&mut runtime, SpeedStep::STOP);
    runtime.request(Request::Drive(LOCOMOTIVE, DrivingRequest::LetGo), at(0));
    assert_eq!(locomotives(&runtime), 0);
    let told: Vec<_> = sent.try_iter().collect();
    assert_eq!(
        told,
        [Command::Locomotive(LOCOMOTIVE, LocomotiveCommand::LetGo)]
    );
}

#[test]
fn a_command_station_that_returns_starts_no_locomotive() {
    let (mut runtime, sent) = start_driving();
    let _drives = hear_speed(&mut runtime, SpeedStep::MAX);
    link(&mut runtime, LinkState::Lost, 1);
    let state = runtime.snapshot().connections[0].locomotives[0];
    assert_eq!((state.motion, state.target), (None, None));
    let full_speed = DrivingRequest::SetSpeed(SpeedStep::MAX);
    for request in [full_speed, DrivingRequest::Stop] {
        runtime.request(Request::Drive(LOCOMOTIVE, request), at(2));
    }
    runtime.pass_time(at(60));
    assert_eq!(sent.try_iter().count(), 0);
    link(&mut runtime, LinkState::Up, 61);
    let expected = [
        Command::ReportState,
        Command::Locomotive(LOCOMOTIVE, LocomotiveCommand::Follow),
    ];
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
}

#[test]
fn a_backend_that_drives_nothing_is_told_nothing() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    let _start: Vec<_> = sent.try_iter().collect();
    runtime.request(Request::Drive(LOCOMOTIVE, DrivingRequest::Follow), at(0));
    assert_eq!(sent.try_iter().count(), 0);
    assert_eq!(locomotives(&runtime), 0);
    assert!(runtime.snapshot().driver().is_none());
}
