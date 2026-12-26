// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way of the emergency stop to a peer, apart from the command queue (ADR-0011 rule 4).

use std::fmt::Debug;

use spwk_shared_kernel::api::Timestamp;

/// The priority lane of one backend, used by a thread of its own.
///
/// It shares no lock with the command queue. A backend hands its connection over with a
/// [`FrameGate`](crate::api::FrameGate).
pub trait StopLane: Debug + Send {
    /// Takes the connection: no further frame of the queue begins, every waiting command is void
    /// and new ones are refused, until [`release`](Self::release).
    fn hold(&mut self);

    /// Whether the frame that the queue was writing at [`hold`](Self::hold) has ended.
    fn is_clear(&self) -> bool;

    /// Writes the stop of every locomotive and then switches the track power off.
    ///
    /// The lane is asked for it also while [`is_clear`](Self::is_clear) says no, because a frame
    /// that never ends must not hold the stop up. That frame is void: the writer gives it up before
    /// the peer can act on it ([`FrameMark`](crate::api::FrameMark)). The bytes of the two stay
    /// apart, or the backend gives the frame up with its connection and writes the stop on a new
    /// one. Once the frame has ended, the lane is asked for the stop again, for a frame that was too
    /// far on to be given up.
    ///
    /// # Errors
    ///
    /// Returns [`NotWritten`] when the connection does not take it.
    fn write_stop(&mut self) -> Result<(), NotWritten>;

    /// Whether the peer has confirmed a stop since the last [`hold`](Self::hold).
    ///
    /// The backend takes the confirmation back when the peer undoes the stop, and raises
    /// [`StopUndone`](crate::api::AlarmKind::StopUndone).
    fn confirmation(&self) -> Confirmation;

    /// When the peer last answered anything, which need not be a confirmation, or when the
    /// connection was made.
    fn heard_at(&self) -> Timestamp;

    /// Writes a sign of life between two frames of the queue, without voiding what waits there.
    ///
    /// The lane is asked for it only when the peer offers
    /// [`WithHeartbeat`](crate::api::ConnectionWatchdog::WithHeartbeat).
    ///
    /// # Errors
    ///
    /// Returns [`NotWritten`] when the connection does not take it.
    fn write_heartbeat(&mut self) -> Result<(), NotWritten>;

    /// Gives the connection back to the queue. Nothing that waited before is written.
    fn release(&mut self);
}

/// Whether a peer has confirmed the stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Confirmation {
    /// Not yet.
    #[default]
    Missing,
    /// It has.
    Received,
}

/// The connection did not take the stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the connection does not take the stop")]
pub struct NotWritten;
