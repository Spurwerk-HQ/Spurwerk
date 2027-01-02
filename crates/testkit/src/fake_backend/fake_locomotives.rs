// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The locomotives on the track of a command station in memory.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FunctionState;
use spwk_hal::api::Functions;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Motion;
use spwk_hal::api::Report;

/// What a command station keeps for every address, and which of them the program follows.
#[derive(Debug, Default)]
pub(super) struct Locomotives {
    pub(super) support: DrivingSupport,
    states: BTreeMap<LocomotiveAddress, Locomotive>,
    followed: BTreeSet<LocomotiveAddress>,
}

/// A locomotive as its decoder was last told; it takes on every speed at once.
#[derive(Clone, Copy, Debug)]
pub(super) struct Locomotive {
    pub(super) motion: Motion,
    pub(super) functions: Functions,
}

impl Locomotives {
    /// The locomotive at `address`; it stands with every function off until someone changes that.
    pub(super) fn at(&mut self, address: LocomotiveAddress) -> &mut Locomotive {
        let support = self.support;
        self.states.entry(address).or_insert_with(|| Locomotive {
            motion: Motion::default(),
            functions: all_off(support),
        })
    }

    /// Does what `command` asks for; what became of it shows in the [`reports`](Self::reports).
    pub(super) fn take(&mut self, address: LocomotiveAddress, command: LocomotiveCommand) {
        let locomotive = self.at(address);
        match command {
            LocomotiveCommand::Follow => {
                self.followed.insert(address);
            }
            LocomotiveCommand::LetGo => {
                self.followed.remove(&address);
            }
            LocomotiveCommand::Drive(motion) => locomotive.motion = motion,
            LocomotiveCommand::Stop => locomotive.motion = locomotive.motion.stopped(),
            LocomotiveCommand::Switch(function, state) => {
                locomotive.functions = locomotive.functions.with(function, state);
            }
        }
    }
    /// Stops every locomotive.
    pub(super) fn stop(&mut self) {
        for locomotive in self.states.values_mut() {
            locomotive.motion = locomotive.motion.stopped();
        }
    }

    /// What the program hears about `address`: nothing unless it follows the locomotive.
    pub(super) fn reports(&mut self, address: LocomotiveAddress) -> Vec<Report> {
        if !self.followed.contains(&address) {
            return Vec::new();
        }
        let Locomotive { motion, functions } = *self.at(address);
        vec![
            Report::Motion(address, motion),
            Report::Functions(address, functions),
        ]
    }

    /// Whether a command station with `support` offers `command`.
    pub(super) fn offers(support: DrivingSupport, command: LocomotiveCommand) -> bool {
        match (support, command) {
            (DrivingSupport::None, _) => false,
            (
                DrivingSupport::ByAddress { last_function },
                LocomotiveCommand::Switch(function, _),
            ) => function <= last_function,
            (DrivingSupport::ByAddress { .. }, _) => true,
        }
    }
}
fn all_off(support: DrivingSupport) -> Functions {
    match support {
        DrivingSupport::None => Functions::default(),
        DrivingSupport::ByAddress { last_function } => last_function
            .up_to()
            .fold(Functions::default(), |functions, function| {
                functions.with(function, FunctionState::Off)
            }),
    }
}
