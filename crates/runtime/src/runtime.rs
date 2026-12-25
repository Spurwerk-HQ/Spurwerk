// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What happens in operation.

use std::time::Duration;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::Event;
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
        let Request::SwitchTrackPower(power) = request;
        for peer in &mut self.peers {
            peer.switch(power, now.after(CONFIRMATION_LIMIT));
        }
    }

    /// Takes in what the backend of `connection` heard.
    pub fn hear(&mut self, connection: ConnectionId, event: Event) {
        if let Some(peer) = self.peers.iter_mut().find(|peer| peer.id() == connection) {
            peer.hear(event.report);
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
