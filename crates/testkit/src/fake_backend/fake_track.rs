// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The accessories and the detectors of a command station in memory.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessoryCommand;
use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Detection;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Presence;
use spwk_hal::api::Report;
use spwk_hal::api::TurnoutPosition;

/// What a command station knows of the track beside its locomotives.
#[derive(Debug, Default)]
pub(super) struct Track {
    pub(super) accessories: AccessorySupport,
    pub(super) feedback: FeedbackSupport,
    positions: BTreeMap<AccessoryAddress, TurnoutPosition>,
    followed: BTreeSet<AccessoryAddress>,
    occupancies: BTreeMap<FeedbackInput, Occupancy>,
    detected: BTreeSet<Detection>,
}

impl Track {
    /// How an accessory is set, or `None` while nobody has set it.
    pub(super) fn position(&self, address: AccessoryAddress) -> Option<TurnoutPosition> {
        self.positions.get(&address).copied()
    }

    /// Does what `command` asks for and returns what the program hears of it.
    pub(super) fn take(
        &mut self,
        address: AccessoryAddress,
        command: AccessoryCommand,
    ) -> Option<Report> {
        match command {
            AccessoryCommand::Follow => {
                self.followed.insert(address);
            }
            AccessoryCommand::LetGo => {
                self.followed.remove(&address);
            }
            AccessoryCommand::Set(position) => return self.set(address, position),
        }
        self.report(address)
    }

    /// Sets an accessory and returns what the program hears of it.
    pub(super) fn set(
        &mut self,
        address: AccessoryAddress,
        position: TurnoutPosition,
    ) -> Option<Report> {
        self.positions.insert(address, position);
        self.report(address)
    }

    fn report(&self, address: AccessoryAddress) -> Option<Report> {
        let is_followed = self.followed.contains(&address);
        is_followed.then(|| Report::Accessory(address, self.position(address)))
    }

    pub(super) fn occupy(&mut self, input: FeedbackInput, occupancy: Occupancy) -> Report {
        self.occupancies.insert(input, occupancy);
        Report::Occupancy(input, occupancy)
    }

    pub(super) fn detect(&mut self, detection: Detection, presence: Presence) -> Report {
        match presence {
            Presence::Here => self.detected.insert(detection),
            Presence::Gone => self.detected.remove(&detection),
        };
        Report::RailCom(detection, presence)
    }

    /// Everything that the detectors have told so far.
    pub(super) fn known(&self) -> Vec<Report> {
        let occupancies = self.occupancies.iter();
        let occupancies = occupancies.map(|(input, one)| Report::Occupancy(*input, *one));
        let detected = self.detected.iter();
        let detected = detected.map(|one| Report::RailCom(*one, Presence::Here));
        occupancies.chain(detected).collect()
    }
}
