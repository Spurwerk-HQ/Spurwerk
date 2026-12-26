// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backend tells the emergency stop, past the queue of its events (ADR-0011 rule 3).

use std::fmt::Debug;

use spwk_shared_kernel::api::Timestamp;

use crate::backend::EventSink;
use crate::message::MessageSink;
use crate::track_power::TrackPower;

/// The ways of one backend into the program.
#[derive(Debug)]
pub struct Sinks {
    /// Takes what the runtime has to learn.
    pub events: Box<dyn EventSink>,
    /// Takes what the emergency stop has to learn.
    pub alarms: Box<dyn AlarmSink>,
    /// Takes what the protocol monitor shows.
    pub messages: Box<dyn MessageSink>,
}

/// Takes the alarms of one backend, on a channel of its own.
///
/// The backend raises an alarm where it reads the connection, before any queue. It calls none of
/// its sinks while it holds a lock or the mark of a frame, so that a sink that hangs holds nothing
/// up.
pub trait AlarmSink: Debug + Send {
    /// Hands `alarm` on without waiting.
    fn raise(&self, alarm: Alarm);
}

/// Something at the peer that the emergency stop has to know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alarm {
    /// When the backend noticed it.
    pub at: Timestamp,
    /// What happened.
    pub kind: AlarmKind,
}

/// What an alarm is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlarmKind {
    /// The peer holds a stop until someone releases it, and the program did not ask for it
    /// (ADR-0032 rule 1). The confirmation of a stop of the program is no alarm, and neither is a
    /// short circuit that the peer clears itself.
    StopHeld,
    /// The peer has not answered for the time after which a connection counts as lost.
    ///
    /// Nothing that waited is written once the connection returns.
    ConnectionLost {
        /// The track power that the peer reported last, or `None` when it is not known.
        track_power: Option<TrackPower>,
    },
    /// The peer answers again.
    ///
    /// The backend hands this on before it lets a command through again, so that nothing starts
    /// that was asked for while the connection was lost.
    ConnectionReturned,
    /// The peer had confirmed the stop of the priority lane and reports power on its track again
    /// while the lane still has the connection. A peer that does not report its track power
    /// undoes the stop with a locomotive that moves.
    StopUndone,
}
