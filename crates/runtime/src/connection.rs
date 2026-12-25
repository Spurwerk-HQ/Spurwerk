// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A backend and what is known about its peer.

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_shared_kernel::api::Timestamp;

use crate::snapshot::ConnectionState;

/// Tells the connections of a session apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectionId(u16);

impl ConnectionId {
    /// The ID with this number.
    #[must_use]
    pub const fn new(number: u16) -> Self {
        Self(number)
    }
}

/// A backend that the runtime takes over.
#[derive(Debug)]
pub struct Connection {
    /// Its ID in this session.
    pub id: ConnectionId,
    /// The name that the user gave it.
    pub name: String,
    /// The backend.
    pub backend: Box<dyn Backend>,
}

/// A command that the peer has not confirmed yet.
#[derive(Clone, Copy, Debug)]
struct Pending {
    power: TrackPower,
    deadline: Timestamp,
}

/// A connection in operation.
#[derive(Debug)]
pub(crate) struct Peer {
    connection: Connection,
    reported: Option<TrackPower>,
    pending: Option<Pending>,
}

impl Peer {
    pub(crate) const fn new(connection: Connection) -> Self {
        Self {
            connection,
            reported: None,
            pending: None,
        }
    }

    pub(crate) const fn id(&self) -> ConnectionId {
        self.connection.id
    }

    pub(crate) fn state(&self) -> ConnectionState {
        ConnectionState {
            id: self.connection.id,
            name: self.connection.name.clone(),
            capabilities: self.connection.backend.capabilities(),
            track_power: self.reported,
            switching_to: self.pending.map(|pending| pending.power),
        }
    }

    /// Switches the track power where the backend offers it, and waits for the answer until
    /// `deadline`.
    pub(crate) fn switch(&mut self, power: TrackPower, deadline: Timestamp) {
        let support = self.connection.backend.capabilities().track_power;
        if support != TrackPowerSupport::Switched {
            return;
        }
        let sent = self
            .connection
            .backend
            .send(Command::SwitchTrackPower(power));
        self.pending = sent.is_ok().then_some(Pending { power, deadline });
        if self.pending.is_none() {
            self.reported = None;
        }
    }

    pub(crate) fn hear(&mut self, report: Report) {
        let Report::TrackPower(power) = report else {
            return;
        };
        self.reported = Some(power);
        self.pending.take_if(|pending| pending.power == power);
    }

    pub(crate) fn deadline(&self) -> Option<Timestamp> {
        self.pending.map(|pending| pending.deadline)
    }

    /// Gives up waiting for an answer that is overdue; nothing is known until the peer reports.
    pub(crate) fn pass_time(&mut self, now: Timestamp) {
        if self
            .pending
            .take_if(|pending| pending.deadline <= now)
            .is_some()
        {
            self.ask_again();
        }
    }

    /// Forgets what was reported and asks the peer for it.
    pub(crate) fn ask_again(&mut self) {
        self.reported = None;
        // Without an answer the state stays unknown, which is what a refusal means too.
        let _is_asked = self.connection.backend.send(Command::ReportState).is_ok();
    }
}
