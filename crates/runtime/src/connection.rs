// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A backend and what is known about its peer.

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Event;
use spwk_hal::api::LinkState;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Timestamp;

use crate::runtime::CONFIRMATION_LIMIT;
use crate::snapshot::ConnectionState;

/// Whether a stop key of a command station, or of a throttle plugged into it, is within reach.
///
/// Only the user knows (ADR-0032 rule 6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StopKey {
    /// Nobody has confirmed it.
    #[default]
    Unconfirmed,
    /// The user has confirmed it.
    WithinReach,
}

/// A backend that the runtime takes over.
#[derive(Debug)]
pub struct Connection {
    /// Its ID in this session.
    pub id: ConnectionId,
    /// The name that the user gave it.
    pub name: String,
    /// Whether a stop key of its command station is within reach.
    pub stop_key: StopKey,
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
    watchdog: Option<WatchdogState>,
    link: LinkState,
    /// When it is asked again for its state, because it could not be asked before.
    asks_at: Option<Timestamp>,
}

impl Peer {
    pub(crate) const fn new(connection: Connection) -> Self {
        Self {
            connection,
            reported: None,
            pending: None,
            watchdog: None,
            link: LinkState::Up,
            asks_at: None,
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
            connection_watchdog: self.watchdog,
            link: self.link,
            stop_key: self.connection.stop_key,
        }
    }

    /// Switches the track power where the backend offers it, and waits for the answer until
    /// `deadline`. A lost peer is told nothing, so that nothing starts when it returns.
    pub(crate) fn switch(&mut self, power: TrackPower, deadline: Timestamp) {
        let support = self.connection.backend.capabilities().track_power;
        if support != TrackPowerSupport::Switched || self.link == LinkState::Lost {
            return;
        }
        let sent = self
            .connection
            .backend
            .send(Command::SwitchTrackPower(power));
        self.pending = sent.is_ok().then_some(Pending { power, deadline });
        // A stopped layout stays as it is; otherwise nobody knows what the peer does next.
        if sent.is_err_and(|refusal| refusal != Refusal::Stopped) {
            self.reported = None;
        }
    }

    pub(crate) fn hear(&mut self, Event { at, report }: Event) {
        match report {
            Report::TrackPower(power) => {
                self.reported = Some(power);
                self.pending.take_if(|pending| pending.power == power);
            }
            Report::ConnectionWatchdog(state) => self.watchdog = Some(state),
            Report::Stopped => {
                self.reported = Some(TrackPower::Off);
                self.pending = None;
            }
            Report::Link(link) => {
                self.link = link;
                self.pending = None;
                self.ask_again(at);
            }
            _ => {}
        }
    }

    pub(crate) fn deadline(&self) -> Option<Timestamp> {
        let pending = self.pending.map(|pending| pending.deadline);
        pending.into_iter().chain(self.asks_at).min()
    }

    /// Gives up waiting for an answer that is overdue; nothing is known until the peer reports.
    pub(crate) fn pass_time(&mut self, now: Timestamp) {
        let is_overdue = self.pending.take_if(|pending| pending.deadline <= now);
        if is_overdue.is_some() || self.asks_at.is_some_and(|at| at <= now) {
            self.ask_again(now);
        }
    }

    /// Forgets what was reported and asks the peer for it, with its watchdog on where it has one.
    pub(crate) fn ask_again(&mut self, now: Timestamp) {
        self.reported = None;
        self.watchdog = None;
        self.asks_at = None;
        if self.link == LinkState::Lost {
            return;
        }
        let backend = &mut self.connection.backend;
        if backend.capabilities().connection_watchdog != ConnectionWatchdog::None {
            // What becomes of it shows in the report that follows.
            let _is_taken = backend.send(Command::SwitchOnConnectionWatchdog).is_ok();
        }
        let asked = backend.send(Command::ReportState);
        let is_worth_repeating = asked.is_err_and(|refusal| refusal != Refusal::Unsupported);
        self.asks_at = is_worth_repeating.then(|| now.after(CONFIRMATION_LIMIT));
    }
}
