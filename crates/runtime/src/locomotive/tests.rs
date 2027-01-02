// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::mem;
use std::sync::Arc;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::FrameGate;
use spwk_hal::api::Ticket;

use super::*;
use crate::line::Clearance;

const ADDRESS: LocomotiveAddress = LocomotiveAddress::MIN;
const LIGHT: FunctionNumber = FunctionNumber::MAX;

/// What a report covers that comes after every command.
const ALL: CommandNumber = CommandNumber::new(u64::MAX);

/// Notes what it is told.
#[derive(Debug)]
struct Recorder {
    gate: FrameGate,
    commands: Vec<Command>,
    answer: Result<(), Refusal>,
}

/// A backend in a turn that lasts.
#[derive(Debug)]
struct Rail {
    recorder: Recorder,
    clearance: Clearance,
}

impl Rail {
    fn new() -> Self {
        Self {
            recorder: Recorder {
                gate: FrameGate::default(),
                commands: Vec::new(),
                answer: Ok(()),
            },
            clearance: Clearance::new(Arc::default()),
        }
    }

    fn line(&mut self) -> Line<'_> {
        self.clearance.line(&mut self.recorder)
    }

    fn take(&mut self) -> Vec<Command> {
        mem::take(&mut self.recorder.commands)
    }
}

impl Backend for Recorder {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }

    fn ticket(&self) -> Option<Ticket> {
        self.gate.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
        self.commands.push(command);
        self.answer?;
        self.gate.number(ticket).ok_or(Refusal::Stopped)
    }
}

fn number(number: u64) -> CommandNumber {
    CommandNumber::new(number)
}

fn at(milliseconds: u64) -> Timestamp {
    Timestamp::from_start(Duration::from_millis(milliseconds))
}

fn step(number: u8) -> SpeedStep {
    SpeedStep::new(number).unwrap()
}

fn motion(speed: u8, direction: Direction) -> Motion {
    Motion {
        speed: step(speed),
        direction,
    }
}

fn forward(speed: u8) -> Motion {
    motion(speed, Direction::Forward)
}

fn drive(motion: Motion) -> Command {
    Command::Locomotive(ADDRESS, LocomotiveCommand::Drive(motion))
}

/// A locomotive that drives forward at `speed`.
fn driving(speed: u8) -> (Locomotive, Rail) {
    let mut backend = Rail::new();
    let mut locomotive = Locomotive::new(ADDRESS);
    locomotive.follow(&mut backend.line(), at(0));
    locomotive.hear_motion(forward(speed), ALL, &mut backend.line(), at(0));
    assert_eq!(
        backend.take(),
        [Command::Locomotive(ADDRESS, LocomotiveCommand::Follow)]
    );
    (locomotive, backend)
}

#[test]
fn it_drives_as_reported_and_not_as_told() {
    let (mut locomotive, mut backend) = driving(0);
    locomotive.set_speed(step(40), &mut backend.line(), at(1));
    assert_eq!(backend.take(), [drive(forward(40))]);
    assert_eq!(locomotive.state().motion, Some(forward(0)));
    assert_eq!(locomotive.state().target, Some(forward(40)));
    assert!(locomotive.is_moving(), "it is about to");
    locomotive.hear_motion(forward(40), ALL, &mut backend.line(), at(2));
    assert_eq!(locomotive.state().motion, Some(forward(40)));
    assert_eq!(locomotive.deadline(), None);
}

#[test]
fn a_moved_speed_control_tells_only_its_newest_speed() {
    let (mut locomotive, mut backend) = driving(0);
    for speed in 1..=50 {
        locomotive.set_speed(step(speed), &mut backend.line(), at(1));
    }
    assert_eq!(backend.take(), [drive(forward(1))]);
    locomotive.hear_motion(forward(1), ALL, &mut backend.line(), at(2));
    assert_eq!(backend.take(), [drive(forward(50))]);
    locomotive.set_speed(step(20), &mut backend.line(), at(3));
    assert_eq!(locomotive.deadline(), Some(at(102)));
    locomotive.pass_time(&mut backend.line(), at(101));
    assert_eq!(backend.take(), []);
    locomotive.pass_time(&mut backend.line(), at(102));
    assert_eq!(
        backend.take(),
        [drive(forward(20))],
        "a lost confirmation keeps nobody from braking"
    );
}

#[test]
fn what_someone_else_drives_shows() {
    let (mut locomotive, mut backend) = driving(10);
    let by_hand = motion(70, Direction::Reverse);
    locomotive.hear_motion(by_hand, ALL, &mut backend.line(), at(1));
    assert_eq!(locomotive.state().motion, Some(by_hand));
    assert_eq!(locomotive.state().target, Some(by_hand));
    assert_eq!(backend.take(), []);
}

#[test]
fn it_turns_only_after_it_was_told_to_stand() {
    let (mut locomotive, mut backend) = driving(60);
    locomotive.turn(Direction::Reverse, &mut backend.line(), at(1));
    assert_eq!(backend.take(), [drive(forward(0))]);
    locomotive.hear_motion(forward(0), ALL, &mut backend.line(), at(2));
    let turned = motion(0, Direction::Reverse);
    assert_eq!(backend.take(), [drive(turned)]);
    locomotive.hear_motion(turned, ALL, &mut backend.line(), at(3));
    assert_eq!(backend.take(), [], "it starts again only when asked to");
    locomotive.turn(Direction::Forward, &mut backend.line(), at(4));
    assert_eq!(backend.take(), [drive(forward(0))]);
}

#[test]
fn a_new_speed_ends_a_turn_that_has_not_happened() {
    let (mut locomotive, mut backend) = driving(60);
    locomotive.turn(Direction::Reverse, &mut backend.line(), at(1));
    locomotive.set_speed(step(30), &mut backend.line(), at(1));
    let _brake = backend.take();
    locomotive.hear_motion(forward(0), ALL, &mut backend.line(), at(2));
    assert_eq!(backend.take(), [drive(forward(30))]);
}

#[test]
fn a_stop_goes_ahead_of_the_speed_that_waits() {
    let (mut locomotive, mut backend) = driving(0);
    locomotive.set_speed(step(40), &mut backend.line(), at(1));
    locomotive.set_speed(step(80), &mut backend.line(), at(1));
    let _before = backend.take();
    locomotive.stop(&mut backend.line(), at(2));
    assert_eq!(
        backend.take(),
        [Command::Locomotive(ADDRESS, LocomotiveCommand::Stop)]
    );
    locomotive.hear_motion(forward(40), ALL, &mut backend.line(), at(3));
    locomotive.hear_motion(forward(0), ALL, &mut backend.line(), at(4));
    assert_eq!(backend.take(), []);
    assert!(!locomotive.is_moving());
}

#[test]
fn a_locomotive_that_nothing_is_known_about_can_only_be_stopped() {
    let mut backend = Rail::new();
    let mut locomotive = Locomotive::new(ADDRESS);
    locomotive.follow(&mut backend.line(), at(0));
    locomotive.set_speed(step(40), &mut backend.line(), at(1));
    locomotive.turn(Direction::Reverse, &mut backend.line(), at(1));
    locomotive.stop(&mut backend.line(), at(1));
    let expected = [
        Command::Locomotive(ADDRESS, LocomotiveCommand::Follow),
        Command::Locomotive(ADDRESS, LocomotiveCommand::Stop),
    ];
    assert_eq!(backend.take(), expected);
}

#[test]
fn without_a_confirmation_nothing_is_known_and_it_is_asked_for_again() {
    let (mut locomotive, mut backend) = driving(0);
    locomotive.set_speed(step(40), &mut backend.line(), at(0));
    let _told = backend.take();
    assert_eq!(locomotive.deadline(), Some(at(3000)));
    for seconds in [3, 6] {
        locomotive.pass_time(&mut backend.line(), at(seconds * 1000));
        assert_eq!(locomotive.state().motion, None);
        assert_eq!(
            backend.take(),
            [Command::Locomotive(ADDRESS, LocomotiveCommand::Follow)]
        );
    }
}

#[test]
fn someone_else_who_drives_it_at_the_same_time_wins() {
    let (mut locomotive, mut backend) = driving(0);
    locomotive.set_speed(step(40), &mut backend.line(), at(0));
    let by_hand = forward(90);
    locomotive.hear_motion(by_hand, ALL, &mut backend.line(), at(1));
    let _told = backend.take();
    locomotive.pass_time(&mut backend.line(), at(3000));
    assert_eq!(locomotive.state().target, Some(by_hand));
    assert_eq!(locomotive.deadline(), None);
    assert_eq!(backend.take(), []);
}

#[test]
fn a_function_is_on_once_it_is_reported() {
    let (mut locomotive, mut backend) = driving(0);
    let on = FunctionState::On;
    locomotive.switch((LIGHT, on), &mut backend.line(), at(1));
    assert_eq!(
        backend.take(),
        [Command::Locomotive(
            ADDRESS,
            LocomotiveCommand::Switch(LIGHT, on)
        )]
    );
    let state = locomotive.state();
    assert_eq!(state.functions.state(LIGHT), None);
    assert_eq!(state.switching_to.state(LIGHT), Some(on));
    locomotive.hear_functions(Functions::default().with(LIGHT, on), ALL);
    let state = locomotive.state();
    assert_eq!(state.functions.state(LIGHT), Some(on));
    assert_eq!(state.switching_to, Functions::default());
    assert_eq!(locomotive.deadline(), None);
}

#[test]
fn an_emergency_stop_voids_everything_and_leaves_it_standing() {
    let (mut locomotive, mut backend) = driving(60);
    locomotive.set_speed(step(80), &mut backend.line(), at(1));
    locomotive.turn(Direction::Reverse, &mut backend.line(), at(1));
    let _before = backend.take();
    locomotive.halt(ALL);
    assert_eq!(locomotive.state().target, Some(forward(0)));
    assert_eq!(locomotive.deadline(), None);
    backend.recorder.answer = Err(Refusal::Stopped);
    locomotive.set_speed(step(30), &mut backend.line(), at(2));
    assert_eq!(locomotive.state().target, Some(forward(0)));
    assert_eq!(locomotive.state().motion, Some(forward(0)));
}

#[test]
fn a_full_queue_leaves_it_unknown() {
    let (mut locomotive, mut backend) = driving(60);
    backend.recorder.answer = Err(Refusal::Full);
    locomotive.set_speed(step(0), &mut backend.line(), at(0));
    assert_eq!(locomotive.state().motion, None);
    assert_eq!(locomotive.deadline(), Some(at(3000)));
}

#[test]
fn a_stop_does_not_make_an_unknown_direction_known() {
    let mut backend = Rail::new();
    let mut locomotive = Locomotive::new(ADDRESS);
    locomotive.follow(&mut backend.line(), at(0));
    locomotive.stop(&mut backend.line(), at(1));
    assert_eq!(locomotive.state().target, None);
    let _told = backend.take();
    locomotive.set_speed(step(5), &mut backend.line(), at(120));
    locomotive.turn(Direction::Reverse, &mut backend.line(), at(120));
    assert_eq!(backend.take(), []);
    let stands = motion(0, Direction::Reverse);
    locomotive.hear_motion(
        motion(9, Direction::Reverse),
        ALL,
        &mut backend.line(),
        at(130),
    );
    assert_eq!(locomotive.deadline(), Some(at(3001)), "it still drives");
    locomotive.hear_motion(stands, ALL, &mut backend.line(), at(140));
    assert_eq!(locomotive.deadline(), None);
    assert_eq!(locomotive.state().target, Some(stands));
}

#[test]
fn a_report_from_before_a_command_neither_confirms_nor_voids_it() {
    let (mut locomotive, mut backend) = driving(0);
    let on = FunctionState::On;
    locomotive.set_speed(step(40), &mut backend.line(), at(200));
    locomotive.set_speed(step(80), &mut backend.line(), at(210));
    locomotive.switch((LIGHT, on), &mut backend.line(), at(210));
    let _told = backend.take();
    let (follow, drive, switch) = (number(1), number(2), number(3));
    locomotive.halt(follow);
    locomotive.hear_motion(forward(40), follow, &mut backend.line(), at(220));
    locomotive.hear_functions(Functions::default().with(LIGHT, on), drive);
    assert_eq!(backend.take(), [], "the speed that waits still waits");
    assert!(locomotive.is_moving());
    assert_eq!(locomotive.state().target, Some(forward(80)));
    assert_eq!(locomotive.state().switching_to.state(LIGHT), Some(on));

    locomotive.halt(drive);
    assert_eq!(locomotive.state().target, Some(forward(0)));
    assert_eq!(locomotive.state().switching_to.state(LIGHT), Some(on));
    locomotive.halt(switch);
    assert_eq!(locomotive.state().switching_to, Functions::default());
}

#[test]
fn a_speed_from_before_a_command_does_not_mean_that_someone_else_drives() {
    let (mut locomotive, mut backend) = driving(0);
    locomotive.set_speed(step(40), &mut backend.line(), at(5));
    locomotive.hear_motion(forward(90), number(1), &mut backend.line(), at(6));
    let _told = backend.take();
    locomotive.pass_time(&mut backend.line(), at(3005));
    let follow = Command::Locomotive(ADDRESS, LocomotiveCommand::Follow);
    assert_eq!(backend.take(), [follow], "nobody confirmed it");
}

/// The report may wait long until somebody takes it in.
#[test]
fn a_command_that_follows_a_late_report_counts_from_when_it_was_sent() {
    let (mut locomotive, mut backend) = driving(0);
    locomotive.set_speed(step(40), &mut backend.line(), at(0));
    locomotive.set_speed(step(80), &mut backend.line(), at(1));
    locomotive.hear_motion(forward(40), ALL, &mut backend.line(), at(900));
    assert_eq!(backend.take().last(), Some(&drive(forward(80))));
    assert_eq!(locomotive.deadline(), Some(at(3900)));
}
