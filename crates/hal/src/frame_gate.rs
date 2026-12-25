// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The hand-over of a connection between the queue writer and the priority lane.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

/// Lets the priority lane take a connection from its one queue writer at the next frame boundary,
/// without a lock.
///
/// The writer marks a frame and then looks whether the lane wants the connection; the lane says so
/// and then looks for the mark. Both orders are sequentially consistent, so one of them always
/// sees the other.
#[derive(Debug, Default)]
pub struct FrameGate {
    /// Even while the queue has the connection and odd while the lane has it.
    turn: AtomicU64,
    is_in_frame: AtomicBool,
}

/// Lets one command through the gate until the lane next takes the connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket(u64);

/// Marks the frame that the queue writer writes until it is dropped.
///
/// The writer never waits while it holds the mark.
#[derive(Debug)]
#[must_use = "the frame is only marked while this lives"]
pub struct FrameMark<'a> {
    gate: &'a FrameGate,
}

impl FrameGate {
    /// The ticket of a new command, or `None` while the lane has the connection.
    #[must_use]
    pub fn ticket(&self) -> Option<Ticket> {
        let turn = self.turn.load(Ordering::SeqCst);
        turn.is_multiple_of(2).then_some(Ticket(turn))
    }

    /// Marks the frame of the command with `ticket`, or returns `None` when the command is void.
    ///
    /// Only one queue writer uses the gate.
    pub fn enter(&self, ticket: Ticket) -> Option<FrameMark<'_>> {
        self.is_in_frame.store(true, Ordering::SeqCst);
        let mark = FrameMark { gate: self };
        (self.turn.load(Ordering::SeqCst) == ticket.0).then_some(mark)
    }

    /// Takes the connection for the lane and voids every ticket.
    pub fn hold(&self) {
        self.turn.fetch_or(1, Ordering::SeqCst);
    }

    /// Whether no frame of the queue is being written.
    #[must_use]
    pub fn is_clear(&self) -> bool {
        !self.is_in_frame.load(Ordering::SeqCst)
    }

    /// Gives the connection back to the queue.
    pub fn release(&self) {
        if self.ticket().is_none() {
            self.turn.fetch_add(1, Ordering::SeqCst);
        }
    }
}

impl Drop for FrameMark<'_> {
    fn drop(&mut self) {
        self.gate.is_in_frame.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_that_has_begun_ends_before_the_lane_has_the_connection() {
        let gate = FrameGate::default();
        let ticket = gate.ticket().unwrap();
        let mark = gate.enter(ticket).unwrap();
        gate.hold();
        assert!(!gate.is_clear());
        drop(mark);
        assert!(gate.is_clear());
    }

    #[test]
    fn no_frame_begins_and_no_command_is_taken_while_the_lane_has_the_connection() {
        let gate = FrameGate::default();
        let ticket = gate.ticket().unwrap();
        gate.hold();
        gate.hold();
        assert!(gate.enter(ticket).is_none());
        assert!(gate.is_clear());
        assert_eq!(gate.ticket(), None);
    }

    #[test]
    fn what_waited_before_a_stop_stays_void_after_it() {
        let gate = FrameGate::default();
        let old = gate.ticket().unwrap();
        gate.hold();
        gate.release();
        gate.release();
        assert!(gate.enter(old).is_none());
        let new = gate.ticket().unwrap();
        assert!(gate.enter(new).is_some());
    }
}
