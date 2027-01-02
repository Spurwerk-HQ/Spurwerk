// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port that every backend implements.

use std::fmt::Debug;

use spwk_shared_kernel::api::Timestamp;

use crate::accessory::AccessoryAddress;
use crate::accessory::AccessoryCommand;
use crate::accessory::TurnoutPosition;
use crate::capabilities::Capabilities;
use crate::command_number::CommandNumber;
use crate::connection_watchdog::WatchdogState;
use crate::feedback::Detection;
use crate::feedback::FeedbackInput;
use crate::feedback::Occupancy;
use crate::feedback::Presence;
use crate::frame_gate::Ticket;
use crate::function::Functions;
use crate::locomotive::LocomotiveAddress;
use crate::locomotive::LocomotiveCommand;
use crate::locomotive::Motion;
use crate::track_power::TrackPower;

/// A connection to a command station, or to something that stands for one.
///
/// It is given its [`EventSink`] when it is built. No call waits for the peer.
pub trait Backend: Debug + Send {
    /// What the backend offers, the same during its whole life.
    fn capabilities(&self) -> Capabilities;

    /// The ticket of the commands that are sent next, or `None` while the emergency stop has the
    /// connection.
    fn ticket(&self) -> Option<Ticket>;

    /// Queues `command` behind the ones before it, unless its `ticket` is void, and returns its
    /// number, which is higher than every one before. It is written only if the ticket is not void
    /// by then either.
    ///
    /// The command has taken effect only once an event says so (R-SAFE-4).
    ///
    /// # Errors
    ///
    /// Returns [`Refusal`] when the peer will never get the command.
    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal>;
}

/// What a backend can be asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Command {
    /// Reports the present state of everything the backend can report, except what has to be
    /// followed. The backend itself reports whether the peer answers, also while it does not.
    ReportState,
    /// Switches the power of the track.
    SwitchTrackPower(TrackPower),
    /// Switches on the watchdog with which the peer stops the layout when it loses the program.
    SwitchOnConnectionWatchdog,
    /// Does something with one locomotive.
    Locomotive(LocomotiveAddress, LocomotiveCommand),
    /// Does something with one accessory.
    Accessory(AccessoryAddress, AccessoryCommand),
}

/// Why a backend did not take a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// The backend does not offer it.
    #[error("the backend does not offer this")]
    Unsupported,
    /// Too many commands are waiting.
    #[error("too many commands are waiting")]
    Full,
    /// The ticket is void: the emergency stop took the connection, or the peer was lost.
    #[error("an emergency stop or a lost connection came in between")]
    Stopped,
}

/// What a backend heard from its peer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// When the backend received it.
    pub at: Timestamp,
    /// The last command that it takes into account: each one up to it has taken effect before the
    /// peer said this, or never will. A backend that cannot tell names an earlier one.
    pub covers: CommandNumber,
    /// What the peer reported.
    pub report: Report,
}

/// What a peer can report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Report {
    /// The power of the track, also when the peer or someone else switched it.
    TrackPower(TrackPower),
    /// Whether the peer watches over the connection.
    ConnectionWatchdog(WatchdogState),
    /// The emergency stop is in effect: no locomotive drives, no track has power, and what was
    /// asked for before is void.
    Stopped,
    /// Whether the peer answers.
    Link(LinkState),
    /// How a locomotive moves, whoever drives it. After a command it tells the speed step of the
    /// command, also where the peer drives with fewer steps.
    Motion(LocomotiveAddress, Motion),
    /// The functions of a locomotive that the peer told, whoever switched them.
    Functions(LocomotiveAddress, Functions),
    /// How an accessory is set, whoever set it, or `None` when the peer does not know it.
    Accessory(AccessoryAddress, Option<TurnoutPosition>),
    /// Whether the track of an input is occupied.
    Occupancy(FeedbackInput, Occupancy),
    /// Whether a locomotive answers through RailCom.
    RailCom(Detection, Presence),
}

/// Whether a connection reaches its peer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkState {
    /// The peer answers.
    #[default]
    Up,
    /// The peer has not answered for too long.
    Lost,
}

/// Takes the events of one backend in their order. The backend holds neither a lock nor the mark of
/// a frame while it calls it.
pub trait EventSink: Debug + Send {
    /// Hands `event` on without waiting.
    fn report(&self, event: Event);
}
