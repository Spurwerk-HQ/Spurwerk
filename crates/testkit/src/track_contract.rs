// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules for a backend that switches accessories or tells about the track.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessoryCommand;
use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Event;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::StopLane;
use spwk_hal::api::TurnoutPosition;

use crate::backend_contract::BackendFixture;
use crate::backend_contract::connect;
use crate::backend_contract::send;
use crate::backend_contract::take_connection;
use crate::backend_contract::wait_for;
use crate::contract::Violation;
use crate::contract::expect;

const POSITIONS: [TurnoutPosition; 2] = [TurnoutPosition::Diverging, TurnoutPosition::Straight];

/// An accessory is reported while it is followed and set as it is told.
pub(crate) fn check_accessories<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    let support = backend.capabilities().accessories;
    let mut tell = |address, command| send(&mut backend, Command::Accessory(address, command));
    if support == AccessorySupport::None {
        return expect(
            "accessories that are not offered are refused",
            &tell(
                AccessoryAddress::MIN,
                AccessoryCommand::Set(TurnoutPosition::Straight),
            ),
            &Err(Refusal::Unsupported),
        );
    }
    for address in [AccessoryAddress::MIN, AccessoryAddress::MAX] {
        let present = Report::Accessory(address, fixture.position(address));
        let sent = tell(address, AccessoryCommand::Follow);
        expect("an accessory can be followed", &sent, &Ok(()))?;
        let rule = "an accessory is reported once it is followed";
        expect_report(rule, &heard, present)?;
        for position in POSITIONS {
            let report = Report::Accessory(address, Some(position));
            let sent = tell(address, AccessoryCommand::Set(position));
            expect("an accessory can be set", &sent, &Ok(()))?;
            expect_report("a set accessory is reported", &heard, report)?;
            expect(
                "an accessory is reported only once it is set",
                &fixture.position(address),
                &Some(position),
            )?;
        }
        for position in POSITIONS {
            fixture.set_accessory_by_hand(address, position);
            let report = Report::Accessory(address, Some(position));
            expect_report("what others set is reported", &heard, report)?;
        }
    }
    take_connection(&mut lane)?;
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let refused = tell(
        AccessoryAddress::MIN,
        AccessoryCommand::Set(TurnoutPosition::Diverging),
    );
    expect("a stop refuses to switch", &refused, &Err(Refusal::Stopped))?;
    lane.release();
    let sent = tell(AccessoryAddress::MIN, AccessoryCommand::LetGo);
    expect("an accessory can be let go", &sent, &Ok(()))
}

/// The detectors are reported when they change and when the state is asked for.
pub(crate) fn check_feedback<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, _lane) = connect(fixture, events);
    let inputs: Vec<_> = backend.capabilities().feedback.inputs().collect();
    let ends = [inputs.first(), inputs.last()].into_iter().flatten();
    for input in ends {
        for occupancy in [Occupancy::Occupied, Occupancy::Free] {
            fixture.occupy(*input, occupancy);
            let report = Report::Occupancy(*input, occupancy);
            expect_report("a changed input is reported", &heard, report)?;
        }
        let asked = send(&mut backend, Command::ReportState);
        expect("the state can be asked for", &asked, &Ok(()))?;
        let report = Report::Occupancy(*input, Occupancy::Free);
        expect_report("an input is reported when asked for", &heard, report)?;
    }
    Ok(())
}

fn expect_report(
    rule: &'static str,
    heard: &Receiver<Event>,
    expected: Report,
) -> Result<(), Violation> {
    expect(rule, &wait_for(heard, |report| report == expected), &true)
}
