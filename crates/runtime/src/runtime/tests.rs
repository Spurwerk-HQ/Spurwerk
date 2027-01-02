// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Detection;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::FrameGate;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Presence;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::TurnoutPosition;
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
    gate: FrameGate,
    capabilities: Capabilities,
    commands: Sender<Command>,
    answer: Result<(), Refusal>,
}

impl Backend for Recorder {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn ticket(&self) -> Option<Ticket> {
        self.gate.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
        self.commands.send(command).unwrap();
        self.answer?;
        self.gate.number(ticket).ok_or(Refusal::Stopped)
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
            gate: FrameGate::default(),
            capabilities,
            commands,
            answer,
        }),
    };
    (Runtime::new(vec![connection], Arc::default(), at(0)), sent)
}

/// Asks for something in the present turn.
fn ask(runtime: &mut Runtime, request: Request, now: Timestamp) {
    let turn = runtime.clearance.turns().now();
    runtime.request(request, turn, now);
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_start(Duration::from_secs(seconds))
}

/// Takes in a report that comes after every command.
fn hear(runtime: &mut Runtime, report: Report, seconds: u64) {
    hear_covering(runtime, CommandNumber::new(u64::MAX), report, seconds);
}

/// Takes in a report that says nothing about the commands after `covers`.
fn hear_covering(runtime: &mut Runtime, covers: CommandNumber, report: Report, seconds: u64) {
    let now = at(seconds);
    let event = Event {
        at: now,
        covers,
        report,
    };
    runtime.hear(ID, event, now);
}

fn report(runtime: &mut Runtime, power: TrackPower, seconds: u64) {
    hear(runtime, Report::TrackPower(power), seconds);
}

fn power(runtime: &Runtime) -> LayoutPower {
    runtime.snapshot().track_power()
}

#[test]
fn starts_without_track_power_whatever_the_command_station_had() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    let commands: Vec<_> = sent.try_iter().collect();
    assert_eq!(commands, [Command::ReportState, OFF]);
    report(&mut runtime, TrackPower::On, 0);
    assert_eq!(power(&runtime), LayoutPower::SwitchingOff);
    report(&mut runtime, TrackPower::Off, 0);
    assert_eq!(power(&runtime), LayoutPower::Off);
    assert_eq!(runtime.deadline(), None);
    assert_eq!(sent.try_iter().count(), 0);
}

#[test]
fn track_power_is_on_only_once_the_command_station_says_so() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off, 0);
    let _start: Vec<_> = sent.try_iter().collect();
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(1),
    );
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [ON]);
    assert_eq!(power(&runtime), LayoutPower::SwitchingOn);
    let on = Report::TrackPower(TrackPower::On);
    hear_covering(&mut runtime, CommandNumber::new(2), on, 1);
    assert_eq!(
        power(&runtime),
        LayoutPower::SwitchingOn,
        "that was said before the command"
    );
    report(&mut runtime, TrackPower::On, 1);
    assert_eq!(power(&runtime), LayoutPower::On);
    report(&mut runtime, TrackPower::Off, 2);
    assert_eq!(
        power(&runtime),
        LayoutPower::Off,
        "someone else switched it"
    );
}

#[test]
fn an_answer_that_does_not_come_leaves_the_state_unknown() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off, 0);
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(1),
    );
    let _before: Vec<_> = sent.try_iter().collect();
    assert_eq!(runtime.deadline(), Some(at(4)));
    runtime.pass_time(at(3));
    assert_eq!(power(&runtime), LayoutPower::SwitchingOn);
    runtime.pass_time(at(4));
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [Command::ReportState]);
    report(&mut runtime, TrackPower::On, 0);
    assert_eq!(power(&runtime), LayoutPower::On);
}

#[test]
fn a_refused_command_leaves_the_state_unknown() {
    let (mut runtime, _sent) = start(TrackPowerSupport::Switched, Err(Refusal::Full));
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    report(&mut runtime, TrackPower::Off, 0);
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(1),
    );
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
    report(&mut runtime, TrackPower::Off, 0);
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(1),
    );
    hear(&mut runtime, Report::Stopped, 1);
    assert_eq!(power(&runtime), LayoutPower::Off);
    assert_eq!(runtime.deadline(), None);
}

#[test]
fn a_backend_is_never_told_what_it_does_not_offer() {
    for support in [TrackPowerSupport::None, TrackPowerSupport::Reported] {
        let (mut runtime, sent) = start(support, Ok(()));
        ask(
            &mut runtime,
            Request::SwitchTrackPower(TrackPower::On),
            at(1),
        );
        let commands: Vec<_> = sent.try_iter().collect();
        assert_eq!(commands, [Command::ReportState], "{support:?}");
    }
}

#[test]
fn lost_events_are_asked_for_again() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off, 0);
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
        hear(&mut runtime, Report::ConnectionWatchdog(state), 0);
        assert_eq!(watched(&runtime), Some(state));
    }
    runtime.recover(at(1));
    assert_eq!(watched(&runtime), None);
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
}

fn link(runtime: &mut Runtime, link: LinkState, seconds: u64) {
    hear(runtime, Report::Link(link), seconds);
}

#[test]
fn a_lost_command_station_is_unknown_and_told_nothing() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off, 0);
    let _start: Vec<_> = sent.try_iter().collect();
    link(&mut runtime, LinkState::Lost, 1);
    assert_eq!(power(&runtime), LayoutPower::Unknown);
    assert!(runtime.snapshot().may_run_on());
    assert_eq!(runtime.snapshot().connections[0].link, LinkState::Lost);
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(2),
    );
    runtime.pass_time(at(60));
    assert_eq!(sent.try_iter().count(), 0);
}

#[test]
fn a_command_station_that_returns_is_asked_for_its_state_and_not_switched_on() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off, 0);
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(1),
    );
    report(&mut runtime, TrackPower::On, 0);
    let _start: Vec<_> = sent.try_iter().collect();
    link(&mut runtime, LinkState::Lost, 2);
    link(&mut runtime, LinkState::Up, 9);
    let commands: Vec<_> = sent.try_iter().collect();
    assert!(commands.contains(&Command::ReportState), "{commands:?}");
    assert!(!commands.contains(&ON), "nothing resumes by itself");
    report(&mut runtime, TrackPower::Off, 0);
    assert_eq!(power(&runtime), LayoutPower::Off);
}

const LOCOMOTIVE: LocomotiveAddress = LocomotiveAddress::MIN;

fn start_driving() -> (Runtime, Receiver<Command>) {
    let last_function = FunctionNumber::MAX;
    let driving = DrivingSupport::ByAddress { last_function };
    let capabilities = Capabilities::default().with_driving(driving);
    let (mut runtime, sent) = start_with(capabilities, Ok(()));
    ask(
        &mut runtime,
        Request::Drive(LOCOMOTIVE, DrivingRequest::Follow),
        at(0),
    );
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
    hear(runtime, Report::Motion(LOCOMOTIVE, motion), 0);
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
    ask(&mut runtime, Request::Drive(other, full_speed), at(0));
    ask(
        &mut runtime,
        Request::Drive(LOCOMOTIVE, DrivingRequest::Follow),
        at(0),
    );
    assert_eq!(sent.try_iter().count(), 0);
    ask(&mut runtime, Request::Drive(LOCOMOTIVE, full_speed), at(0));
    let motion = hear_speed(&mut runtime, SpeedStep::MAX);
    let told: Vec<_> = sent.try_iter().collect();
    assert_eq!(
        told,
        [Command::Locomotive(
            LOCOMOTIVE,
            LocomotiveCommand::Drive(motion)
        )]
    );
    ask(
        &mut runtime,
        Request::Drive(LOCOMOTIVE, DrivingRequest::LetGo),
        at(0),
    );
    assert_eq!(locomotives(&runtime), 1);
    let _stands = hear_speed(&mut runtime, SpeedStep::STOP);
    ask(
        &mut runtime,
        Request::Drive(LOCOMOTIVE, DrivingRequest::LetGo),
        at(0),
    );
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
        ask(&mut runtime, Request::Drive(LOCOMOTIVE, request), at(2));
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
    ask(
        &mut runtime,
        Request::Drive(LOCOMOTIVE, DrivingRequest::Follow),
        at(0),
    );
    assert_eq!(sent.try_iter().count(), 0);
    assert_eq!(locomotives(&runtime), 0);
    assert!(runtime.snapshot().driver().is_none());
}

const TURNOUT: AccessoryAddress = AccessoryAddress::MAX;

fn start_switching() -> (Runtime, Receiver<Command>) {
    let capabilities = Capabilities::default().with_accessories(AccessorySupport::ByAddress);
    let (mut runtime, sent) = start_with(capabilities, Ok(()));
    ask(
        &mut runtime,
        Request::Switch(TURNOUT, AccessoryCommand::Follow),
        at(0),
    );
    let expected = [Command::ReportState, FOLLOW];
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
    (runtime, sent)
}

const FOLLOW: Command = Command::Accessory(TURNOUT, AccessoryCommand::Follow);
const DIVERGE: AccessoryCommand = AccessoryCommand::Set(TurnoutPosition::Diverging);

/// The reported position of the turnout and the one that it is switching to.
fn turnout(runtime: &Runtime) -> (Option<TurnoutPosition>, Option<TurnoutPosition>) {
    let state = runtime.snapshot().connections[0].accessories[0];
    (state.position, state.switching_to)
}

#[test]
fn a_turnout_shows_the_position_that_is_reported_and_not_the_one_it_was_told() {
    let (mut runtime, sent) = start_switching();
    assert_eq!(turnout(&runtime), (None, None));
    let [straight, diverging] = [TurnoutPosition::Straight, TurnoutPosition::Diverging].map(Some);
    hear(&mut runtime, Report::Accessory(TURNOUT, straight), 0);
    ask(&mut runtime, Request::Switch(TURNOUT, DIVERGE), at(0));
    assert_eq!(turnout(&runtime), (straight, diverging));
    let told = sent.try_iter().collect::<Vec<_>>();
    assert_eq!(told, [Command::Accessory(TURNOUT, DIVERGE)]);
    hear(&mut runtime, Report::Accessory(TURNOUT, diverging), 0);
    assert_eq!(turnout(&runtime), (diverging, None));
    assert_eq!(runtime.deadline(), None);
}

#[test]
fn a_turnout_that_does_not_answer_is_unknown_and_asked_for_again() {
    let (mut runtime, sent) = start_switching();
    let straight = Some(TurnoutPosition::Straight);
    hear(&mut runtime, Report::Accessory(TURNOUT, straight), 0);
    ask(&mut runtime, Request::Switch(TURNOUT, DIVERGE), at(0));
    let _told: Vec<_> = sent.try_iter().collect();
    assert_eq!(runtime.deadline(), Some(at(3)));
    runtime.pass_time(at(3));
    assert_eq!(turnout(&runtime), (None, None));
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [FOLLOW]);
}

#[test]
fn a_stop_voids_what_a_turnout_was_told() {
    let (mut runtime, _sent) = start_switching();
    ask(&mut runtime, Request::Switch(TURNOUT, DIVERGE), at(0));
    hear(&mut runtime, Report::Stopped, 0);
    assert_eq!(turnout(&runtime), (None, None));
    assert_eq!(runtime.deadline(), None);
}

#[test]
fn only_a_followed_turnout_of_a_reachable_command_station_is_switched() {
    let (mut runtime, sent) = start_switching();
    ask(
        &mut runtime,
        Request::Switch(AccessoryAddress::MIN, DIVERGE),
        at(0),
    );
    link(&mut runtime, LinkState::Lost, 1);
    ask(&mut runtime, Request::Switch(TURNOUT, DIVERGE), at(1));
    assert_eq!(sent.try_iter().count(), 0);
    assert_eq!(turnout(&runtime), (None, None));
    link(&mut runtime, LinkState::Up, 2);
    let told = sent.try_iter().collect::<Vec<_>>();
    assert_eq!(told, [Command::ReportState, FOLLOW]);
    ask(
        &mut runtime,
        Request::Switch(TURNOUT, AccessoryCommand::LetGo),
        at(2),
    );
    assert_eq!(runtime.snapshot().connections[0].accessories, []);
}

#[test]
fn an_input_is_unknown_until_it_is_reported_and_again_once_the_connection_is_lost() {
    let feedback = FeedbackSupport::Modules {
        modules: 2,
        contacts: 8,
    };
    let (mut runtime, _sent) = start_with(Capabilities::default().with_feedback(feedback), Ok(()));
    let input = |module, contact| FeedbackInput { module, contact };
    let known = |runtime: &Runtime| -> Vec<_> {
        let inputs = &runtime.snapshot().connections[0].inputs;
        assert_eq!(inputs.len(), 16);
        let known = inputs.iter().filter(|one| one.occupancy.is_some());
        known.map(|one| one.input).collect()
    };
    assert_eq!(known(&runtime), []);
    let detection = Detection {
        address: LOCOMOTIVE,
        input: Some(input(2, 3)),
    };
    hear(&mut runtime, Report::RailCom(detection, Presence::Here), 0);
    for (module, occupancy) in [(2, Occupancy::Occupied), (3, Occupancy::Free)] {
        hear(
            &mut runtime,
            Report::Occupancy(input(module, 3), occupancy),
            0,
        );
    }
    assert_eq!(known(&runtime), [input(2, 3)]);
    assert_eq!(runtime.snapshot().connections[0].detected, [detection]);
    link(&mut runtime, LinkState::Lost, 1);
    assert_eq!(known(&runtime), []);
    assert_eq!(runtime.snapshot().connections[0].detected, []);
}

#[test]
fn a_layout_that_was_told_to_switch_on_may_run_on_until_it_confirms_that_it_is_off() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    let is_off = |runtime: &Runtime| !runtime.snapshot().may_run_on();

    report(&mut runtime, TrackPower::Off, 0);
    assert!(is_off(&runtime));
    let _start: Vec<_> = sent.try_iter().collect();
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::On),
        at(1),
    );
    ask(
        &mut runtime,
        Request::SwitchTrackPower(TrackPower::Off),
        at(2),
    );
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [ON, OFF]);
    assert!(!is_off(&runtime));
    // The question at the start and the command to switch it off came first.
    let on = CommandNumber::new(3);
    let off = Report::TrackPower(TrackPower::Off);
    hear_covering(&mut runtime, on, off, 2);
    assert!(!is_off(&runtime), "that was said before the last command");
    report(&mut runtime, TrackPower::Off, 2);
    assert!(is_off(&runtime));
}

#[test]
fn events_that_were_lost_may_have_told_of_a_connection_that_returned() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    link(&mut runtime, LinkState::Lost, 1);
    let _before: Vec<_> = sent.try_iter().collect();
    runtime.recover(at(2));
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [Command::ReportState]);
    link(&mut runtime, LinkState::Up, 3);
    report(&mut runtime, TrackPower::Off, 0);
    assert_eq!(power(&runtime), LayoutPower::Off);
    let _state: Vec<_> = sent.try_iter().collect();
    link(&mut runtime, LinkState::Up, 4);
    assert_eq!(sent.try_iter().count(), 0, "nothing has changed");
}

#[test]
fn what_was_asked_for_before_a_stop_never_happens() {
    for is_released in [false, true] {
        let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
        report(&mut runtime, TrackPower::Off, 0);
        let _start: Vec<_> = sent.try_iter().collect();
        let turns = Arc::clone(runtime.clearance.turns());
        let asked = turns.now();
        turns.begin_stop();
        if is_released {
            turns.end_stop(turns.now());
        }
        let on = Request::SwitchTrackPower(TrackPower::On);
        runtime.request(on, asked, at(1));
        runtime.request(on, turns.now(), at(1));
        let expected: &[Command] = if is_released { &[ON] } else { &[] };
        assert_eq!(sent.try_iter().collect::<Vec<_>>(), expected);
    }
}

#[test]
fn a_stop_voids_the_speed_that_waits_also_when_it_was_released_at_once() {
    let (mut runtime, sent) = start_driving();
    let _stands = hear_speed(&mut runtime, SpeedStep::STOP);
    for speed in [SpeedStep::MAX, SpeedStep::STOP, SpeedStep::MAX] {
        let request = Request::Drive(LOCOMOTIVE, DrivingRequest::SetSpeed(speed));
        ask(&mut runtime, request, at(1));
    }
    assert_eq!(sent.try_iter().count(), 1);
    let turns = Arc::clone(runtime.clearance.turns());
    turns.begin_stop();
    turns.end_stop(turns.now());
    let _drives = hear_speed(&mut runtime, SpeedStep::MAX);
    runtime.pass_time(at(2));
    assert_eq!(sent.try_iter().count(), 0);
    let turn = Request::Drive(LOCOMOTIVE, DrivingRequest::Stop);
    ask(&mut runtime, turn, at(3));
    let stop = Command::Locomotive(LOCOMOTIVE, LocomotiveCommand::Stop);
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [stop]);
}

/// Releases a whole stop between the ticket and the look at the turn.
#[derive(Debug)]
struct Interrupted {
    gate: FrameGate,
    turns: Arc<Turns>,
    commands: Sender<Command>,
}

impl Backend for Interrupted {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default().with_track_power(TrackPowerSupport::Switched)
    }

    fn ticket(&self) -> Option<Ticket> {
        let ticket = self.gate.ticket();
        self.turns.begin_stop();
        self.gate.hold();
        self.gate.release();
        self.turns.end_stop(self.turns.now());
        ticket
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
        self.commands.send(command).unwrap();
        self.gate.number(ticket).ok_or(Refusal::Stopped)
    }
}

#[test]
fn a_stop_beside_a_command_voids_it() {
    let (commands, sent) = mpsc::channel();
    let turns = Arc::<Turns>::default();
    let connection = Connection {
        id: ID,
        name: "Test".to_owned(),
        stop_key: StopKey::WithinReach,
        backend: Box::new(Interrupted {
            gate: FrameGate::default(),
            turns: Arc::clone(&turns),
            commands,
        }),
    };
    let mut runtime = Runtime::new(vec![connection], Arc::clone(&turns), at(0));
    let on = Request::SwitchTrackPower(TrackPower::On);
    runtime.request(on, turns.now(), at(1));
    assert_eq!(sent.try_iter().count(), 0);
}

/// The answer to the stop before the release may arrive late, and the clock may not tell the two
/// apart.
#[test]
fn a_late_report_of_a_stop_leaves_what_was_asked_for_since_unconfirmed() {
    let (mut runtime, sent) = start(TrackPowerSupport::Switched, Ok(()));
    report(&mut runtime, TrackPower::Off, 0);
    let turns = Arc::clone(runtime.clearance.turns());
    turns.begin_stop();
    assert!(turns.end_stop(turns.now()));
    let on = Request::SwitchTrackPower(TrackPower::On);
    ask(&mut runtime, on, at(2));
    assert_eq!(sent.try_iter().last(), Some(ON));
    hear_covering(&mut runtime, CommandNumber::new(2), Report::Stopped, 2);
    assert_eq!(power(&runtime), LayoutPower::SwitchingOn);
    assert!(runtime.snapshot().may_run_on());
    assert_eq!(runtime.deadline(), Some(at(5)));
    hear(&mut runtime, Report::Stopped, 2);
    assert_eq!(power(&runtime), LayoutPower::Off);
    assert!(!runtime.snapshot().may_run_on());
}

#[test]
fn a_late_report_leaves_a_turnout_switching() {
    let (mut runtime, _sent) = start_switching();
    let diverging = Some(TurnoutPosition::Diverging);
    ask(&mut runtime, Request::Switch(TURNOUT, DIVERGE), at(2));
    let before = CommandNumber::default();
    hear_covering(&mut runtime, before, Report::Stopped, 2);
    let reported = Report::Accessory(TURNOUT, diverging);
    hear_covering(&mut runtime, before, reported, 2);
    assert_eq!(turnout(&runtime), (diverging, diverging));
    hear(&mut runtime, Report::Accessory(TURNOUT, diverging), 2);
    assert_eq!(turnout(&runtime), (diverging, None));
}
