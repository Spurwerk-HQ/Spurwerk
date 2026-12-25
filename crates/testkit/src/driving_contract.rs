// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules for a backend that drives locomotives.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Direction;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::Event;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::FunctionState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Motion;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::StopLane;

use crate::backend_contract::ANSWER_LIMIT;
use crate::backend_contract::BackendFixture;
use crate::backend_contract::connect;
use crate::backend_contract::take_connection;
use crate::backend_contract::wait_until;
use crate::contract::Violation;
use crate::contract::expect;

/// The motions that the suite tells a locomotive, each different from the one before.
const MOTIONS: [Motion; 3] = [
    Motion {
        speed: SpeedStep::MAX,
        direction: Direction::Forward,
    },
    Motion {
        speed: SpeedStep::STOP,
        direction: Direction::Reverse,
    },
    Motion {
        speed: SpeedStep::MAX,
        direction: Direction::Reverse,
    },
];

/// Which locomotives the suite drives: the first address, one above every short one, and the last.
const ADDRESSES: [LocomotiveAddress; 3] = [
    LocomotiveAddress::MIN,
    match LocomotiveAddress::new(128) {
        Some(address) => address,
        None => LocomotiveAddress::MAX,
    },
    LocomotiveAddress::MAX,
];

/// A locomotive is reported while it is followed, drives as it is told and stands after a stop.
pub(crate) fn check_driving<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    let last_function = match backend.capabilities().driving {
        DrivingSupport::None => return expect_no_driving(&mut backend),
        DrivingSupport::ByAddress { last_function } => last_function,
    };
    for address in ADDRESSES {
        check_motions(fixture, &mut backend, &heard, address)?;
        for function in [FunctionNumber::default(), last_function] {
            check_function(fixture, &mut backend, &heard, (address, function))?;
        }
    }
    if let Some(next) = FunctionNumber::new(last_function.get() + 1) {
        let command = LocomotiveCommand::Switch(next, FunctionState::On);
        expect(
            "a function behind the last one is refused",
            &tell(&mut backend, LocomotiveAddress::MIN, command),
            &Err(Refusal::Unsupported),
        )?;
    }
    check_stop_of_all(fixture, &mut backend, &mut lane)?;
    expect(
        "a locomotive can be let go",
        &tell(
            &mut backend,
            LocomotiveAddress::MIN,
            LocomotiveCommand::LetGo,
        ),
        &Ok(()),
    )
}

fn tell(
    backend: &mut impl Backend,
    address: LocomotiveAddress,
    command: LocomotiveCommand,
) -> Result<(), Refusal> {
    backend.send(Command::Locomotive(address, command))
}

fn expect_no_driving(backend: &mut impl Backend) -> Result<(), Violation> {
    for command in [
        LocomotiveCommand::Follow,
        LocomotiveCommand::Drive(MOTIONS[0]),
        LocomotiveCommand::Stop,
        LocomotiveCommand::Switch(FunctionNumber::default(), FunctionState::On),
    ] {
        expect(
            "driving that is not offered is refused",
            &tell(backend, LocomotiveAddress::MIN, command),
            &Err(Refusal::Unsupported),
        )?;
    }
    Ok(())
}

fn check_motions<F: BackendFixture>(
    fixture: &F,
    backend: &mut F::Backend,
    heard: &Receiver<Event>,
    address: LocomotiveAddress,
) -> Result<(), Violation> {
    let present = fixture.motion(address);
    let sent = tell(backend, address, LocomotiveCommand::Follow);
    expect("a locomotive can be followed", &sent, &Ok(()))?;
    let rule = "a locomotive is reported once it is followed";
    expect_motion(rule, heard, address, present)?;
    for motion in MOTIONS {
        let sent = tell(backend, address, LocomotiveCommand::Drive(motion));
        expect("a locomotive can be driven", &sent, &Ok(()))?;
        expect_motion("a motion is reported", heard, address, motion)?;
        expect(
            "a motion is reported only once it is told",
            &fixture.motion(address),
            &motion,
        )?;
    }
    let by_hand = MOTIONS[0];
    fixture.drive_by_hand(address, by_hand);
    expect_motion("what others drive is reported", heard, address, by_hand)?;
    let sent = tell(backend, address, LocomotiveCommand::Stop);
    expect("one locomotive can be stopped", &sent, &Ok(()))?;
    let rule = "a stopped locomotive is reported";
    expect_motion(rule, heard, address, by_hand.stopped())
}

fn check_function<F: BackendFixture>(
    fixture: &F,
    backend: &mut F::Backend,
    heard: &Receiver<Event>,
    (address, function): (LocomotiveAddress, FunctionNumber),
) -> Result<(), Violation> {
    for state in [FunctionState::On, FunctionState::Off] {
        let sent = tell(backend, address, LocomotiveCommand::Switch(function, state));
        expect("a function can be switched", &sent, &Ok(()))?;
        let is_reported = wait_for(heard, |report| {
            let Report::Functions(reported, functions) = report else {
                return false;
            };
            reported == address && functions.state(function) == Some(state)
        });
        expect("a switched function is reported", &is_reported, &true)?;
        expect(
            "a function is reported only once it is switched",
            &fixture.functions(address).state(function),
            &Some(state),
        )?;
    }
    Ok(())
}

/// The emergency stop leaves every locomotive standing, also after its release.
fn check_stop_of_all<F: BackendFixture>(
    fixture: &F,
    backend: &mut F::Backend,
    lane: &mut F::Lane,
) -> Result<(), Violation> {
    for address in ADDRESSES {
        fixture.drive_by_hand(address, MOTIONS[0]);
    }
    take_connection(lane)?;
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let stands = |address| fixture.motion(address).speed == SpeedStep::STOP;
    let all_stand = wait_until(|| ADDRESSES.into_iter().all(stands));
    expect("a stop ends every motion", &all_stand, &true)?;
    let drive = LocomotiveCommand::Drive(MOTIONS[0]);
    let refused = tell(backend, LocomotiveAddress::MIN, drive);
    expect("a stop refuses to drive", &refused, &Err(Refusal::Stopped))?;
    lane.release();
    let all_stand = ADDRESSES.into_iter().all(stands);
    expect("no locomotive starts on its own", &all_stand, &true)
}
/// Waits until the peer reports `motion`; other reports may come first.
fn expect_motion(
    rule: &'static str,
    heard: &Receiver<Event>,
    address: LocomotiveAddress,
    motion: Motion,
) -> Result<(), Violation> {
    let expected = Report::Motion(address, motion);
    expect(rule, &wait_for(heard, |report| report == expected), &true)
}

fn wait_for(heard: &Receiver<Event>, is_wanted: impl Fn(Report) -> bool) -> bool {
    let end = Instant::now() + ANSWER_LIMIT;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        match heard.recv_timeout(left) {
            Ok(event) if is_wanted(event.report) => return true,
            Ok(_other) => {}
            Err(_ended) => return false,
        }
    }
}
