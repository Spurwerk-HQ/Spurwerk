// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The hand-over of a connection between the queue writer and the priority lane.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use crate::command_number::CommandNumber;
use crate::turns::Turn;
use crate::turns::Turns;

/// Lets the priority lane take a connection from its one queue writer at the next frame boundary,
/// without a lock.
///
/// The writer marks a frame and then looks whether the lane wants the connection; the lane says so
/// and then looks for the mark. Both orders are sequentially consistent, so one of them always
/// sees the other.
#[derive(Debug, Default)]
pub struct FrameGate {
    /// Free while the queue has the connection, and a stop while the lane has it.
    turns: Turns,
    /// The number of the last command, or 0.
    last: AtomicU64,
    /// The number of the command whose frame is being written, or 0.
    in_frame: AtomicU64,
}

/// Lets commands through the gate until the lane next takes the connection or the peer is lost.
///
/// Whoever sends a command takes the ticket before looking whether the command is still wanted: a
/// stop that comes after the look voids the ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket(Turn);

/// Marks the frame that the queue writer writes until it is dropped.
///
/// The writer never waits and calls no sink while it holds the mark. Right before the step after which
/// the peer acts on the frame it asks [`is_wanted`](Self::is_wanted), and gives a void frame up.
#[derive(Debug)]
#[must_use = "the frame is only marked while this lives"]
pub struct FrameMark<'a> {
    gate: &'a FrameGate,
    ticket: Ticket,
}

impl FrameMark<'_> {
    /// Whether neither the lane has taken the connection since the frame began nor the peer was
    /// lost.
    #[must_use]
    pub fn is_wanted(&self) -> bool {
        self.gate.admits(self.ticket)
    }
}

impl FrameGate {
    /// The ticket of a new command, or `None` while the lane has the connection.
    #[must_use]
    pub fn ticket(&self) -> Option<Ticket> {
        let turn = self.turns.now();
        turn.is_free().then_some(Ticket(turn))
    }

    /// Whether `ticket` still lets a command through.
    #[must_use]
    pub fn admits(&self, ticket: Ticket) -> bool {
        self.turns.now() == ticket.0
    }

    /// Numbers a new command with `ticket`, or returns `None` when the command is void.
    #[must_use]
    pub fn number(&self, ticket: Ticket) -> Option<CommandNumber> {
        // The number comes first: a stop after this look at the ticket covers it.
        let number = self.last.fetch_add(1, Ordering::SeqCst) + 1;
        self.admits(ticket).then(|| CommandNumber::new(number))
    }

    /// Marks the frame of the command `number` with `ticket`, or returns `None` when the command is
    /// void.
    ///
    /// Only one queue writer uses the gate.
    pub fn enter(&self, ticket: Ticket, number: CommandNumber) -> Option<FrameMark<'_>> {
        self.in_frame.store(number.get(), Ordering::SeqCst);
        let mark = FrameMark { gate: self, ticket };
        mark.is_wanted().then_some(mark)
    }

    /// Takes the connection for the lane and voids every ticket.
    pub fn hold(&self) {
        self.turns.begin_stop();
    }

    /// Whether no frame of the queue is being written.
    ///
    /// The writer gives a frame up that is void by then. The gate cannot see whether it was too late
    /// for that, so what the lane writes beside a frame, it writes again once this says yes.
    #[must_use]
    pub fn is_clear(&self) -> bool {
        self.in_frame.load(Ordering::SeqCst) == 0
    }

    /// The last command that a stop covers which the lane writes now, while it holds the connection:
    /// none up to it takes effect any more. The one whose frame is being written is not among them.
    #[must_use]
    pub fn covered(&self) -> CommandNumber {
        let last = self.last.load(Ordering::SeqCst);
        let in_frame = self.in_frame.load(Ordering::SeqCst);
        CommandNumber::new(in_frame.checked_sub(1).unwrap_or(last))
    }

    /// Gives the connection back to the queue. Only the lane holds and releases it.
    pub fn release(&self) {
        let mut turn = self.turns.now();
        // A connection that is lost or returns meanwhile changes the turn.
        while !turn.is_free() && !self.turns.end_stop(turn) {
            turn = self.turns.now();
        }
    }

    /// Voids every ticket, because the connection was lost or returned; the lane and the queue keep
    /// what they have.
    pub fn void_tickets(&self) {
        self.turns.void();
    }
}

impl Drop for FrameMark<'_> {
    fn drop(&mut self) {
        self.gate.in_frame.store(0, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: CommandNumber = CommandNumber::new(1);

    #[test]
    fn a_frame_that_has_begun_ends_before_the_lane_has_the_connection() {
        let gate = FrameGate::default();
        let ticket = gate.ticket().unwrap();
        let mark = gate.enter(ticket, FIRST).unwrap();
        assert!(mark.is_wanted());
        gate.hold();
        assert!(!gate.is_clear());
        drop(mark);
        assert!(gate.is_clear());
    }

    #[test]
    fn a_frame_that_a_stop_or_a_loss_overtakes_is_void_for_good() {
        let gate = FrameGate::default();
        for overtake in [FrameGate::hold, FrameGate::void_tickets] {
            let mark = gate.enter(gate.ticket().unwrap(), FIRST).unwrap();
            overtake(&gate);
            assert!(!mark.is_wanted());
            gate.release();
            assert!(!mark.is_wanted());
        }
    }

    #[test]
    fn no_frame_begins_and_no_command_is_taken_while_the_lane_has_the_connection() {
        let gate = FrameGate::default();
        let ticket = gate.ticket().unwrap();
        gate.hold();
        gate.hold();
        assert!(gate.enter(ticket, FIRST).is_none());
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
        assert!(gate.enter(old, FIRST).is_none());
        let new = gate.ticket().unwrap();
        assert!(gate.enter(new, FIRST).is_some());
    }

    #[test]
    fn what_waited_when_the_connection_was_lost_stays_void() {
        let gate = FrameGate::default();
        let old = gate.ticket().unwrap();
        gate.void_tickets();
        assert!(!gate.admits(old));
        assert!(gate.enter(old, FIRST).is_none());
        let new = gate.ticket().unwrap();
        assert!(gate.enter(new, FIRST).is_some());
        gate.hold();
        gate.void_tickets();
        assert_eq!(gate.ticket(), None, "the lane keeps the connection");
    }

    #[test]
    fn a_stop_covers_every_command_before_it_but_the_one_in_its_frame() {
        let gate = FrameGate::default();
        let old = gate.ticket().unwrap();
        let first = gate.number(old).unwrap();
        let second = gate.number(old).unwrap();
        assert!(second > first);
        let mark = gate.enter(old, second).unwrap();
        gate.hold();
        assert_eq!(gate.covered(), first);
        drop(mark);
        assert_eq!(gate.covered(), second);
        assert_eq!(gate.number(old), None);

        gate.release();
        let covered = gate.covered();
        assert!(gate.number(gate.ticket().unwrap()).unwrap() > covered);
    }
}
