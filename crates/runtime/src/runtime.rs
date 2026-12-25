// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What happens in operation.

use std::time::Duration;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessoryCommand;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::Direction;
use spwk_hal::api::Event;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::FunctionState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::TrackPower;
use spwk_shared_kernel::api::Timestamp;

use crate::connection::Connection;
use crate::connection::Peer;
use crate::snapshot::Snapshot;

/// How long a command station has time to confirm a command (R-SAFE-4), and how long the runtime
/// waits before it asks again for a state that it could not ask for.
pub const CONFIRMATION_LIMIT: Duration = Duration::from_secs(3);

/// What the runtime can be asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Request {
    /// Switches the track power of every command station that offers it.
    SwitchTrackPower(TrackPower),
    /// Does something with one locomotive.
    Drive(LocomotiveAddress, DrivingRequest),
    /// Does something with one accessory; one that nobody follows is not set.
    Switch(AccessoryAddress, AccessoryCommand),
}

/// What can be asked for a locomotive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrivingRequest {
    /// Begins to follow it, so that it can be driven.
    Follow,
    /// Ends that; one that drives stays, because nobody would watch it.
    LetGo,
    /// Sets its speed in the present direction.
    SetSpeed(SpeedStep),
    /// Lets it take this direction, with a standstill in between.
    Turn(Direction),
    /// Stops it at once, without its momentum.
    Stop,
    /// Switches one of its functions.
    Switch(FunctionNumber, FunctionState),
}

/// The live state of the layout with the backends behind it.
#[derive(Debug)]
pub struct Runtime {
    peers: Vec<Peer>,
}

impl Runtime {
    /// Takes over `connections` and switches their track power off, whatever it was (R-SAFE-2).
    #[must_use]
    pub fn new(connections: Vec<Connection>, now: Timestamp) -> Self {
        let peers = connections.into_iter().map(Peer::new).collect();
        let mut runtime = Self { peers };
        for peer in &mut runtime.peers {
            peer.ask_again(now);
        }
        runtime.request(Request::SwitchTrackPower(TrackPower::Off), now);
        runtime
    }

    /// Does what was asked for at `now`.
    pub fn request(&mut self, request: Request, now: Timestamp) {
        match request {
            Request::SwitchTrackPower(power) => {
                for peer in &mut self.peers {
                    peer.switch(power, now.after(CONFIRMATION_LIMIT));
                }
            }
            Request::Drive(address, request) => {
                if let Some(peer) = self.peers.iter_mut().find(|peer| peer.drives()) {
                    peer.drive(address, request, now);
                }
            }
            Request::Switch(address, command) => {
                if let Some(peer) = self.peers.iter_mut().find(|peer| peer.has_accessories()) {
                    peer.switch_accessory(address, command, now);
                }
            }
        }
    }

    /// Takes in what the backend of `connection` heard.
    pub fn hear(&mut self, connection: ConnectionId, event: Event) {
        if let Some(peer) = self.peers.iter_mut().find(|peer| peer.id() == connection) {
            peer.hear(event);
        }
    }

    /// Makes up for events that were lost: nothing is known until the command stations report again.
    pub fn recover(&mut self, now: Timestamp) {
        for peer in &mut self.peers {
            peer.ask_again(now);
        }
    }

    /// Gives up on everything whose time is over at `now`.
    pub fn pass_time(&mut self, now: Timestamp) {
        for peer in &mut self.peers {
            peer.pass_time(now);
        }
    }

    /// When [`pass_time`](Self::pass_time) has something to do next.
    #[must_use]
    pub fn deadline(&self) -> Option<Timestamp> {
        self.peers.iter().filter_map(Peer::deadline).min()
    }

    /// The present state.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            connections: self.peers.iter().map(Peer::state).collect(),
        }
    }
}

#[cfg(test)]
mod tests;
