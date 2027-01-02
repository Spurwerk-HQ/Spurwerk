// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the thread of one priority lane does next.

use std::mem;
use std::time::Duration;

use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::Confirmation;
use spwk_hal::api::LinkState;
use spwk_shared_kernel::api::Timestamp;

use crate::stop::LaneProgress;
use crate::stop::StopNumber;

/// How long the lane waits for a confirmation before it writes the stop again.
pub const REPEAT_PAUSE: Duration = Duration::from_millis(100);

/// What the thread of a lane does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneStep {
    /// Takes the connection from the queue.
    Hold,
    /// Writes the stop.
    Write,
    /// Looks for a confirmation until then.
    AwaitUntil(Timestamp),
    /// Looks for a sign of the peer, without an end.
    Await,
    /// Gives the connection back to the queue, unless something has changed meanwhile, and says so
    /// with [`note_released`](LaneDuty::note_released).
    Release,
    /// Waits until the latch wakes it.
    Rest,
}

/// The last stop that the latch had. A lane owes it to its peer whether or not the user has
/// released it since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopOrder {
    /// The latch still has it.
    Active(StopNumber),
    /// The user has released it.
    Released(StopNumber),
}

impl StopOrder {
    /// The stop.
    #[must_use]
    pub const fn number(self) -> StopNumber {
        match self {
            Self::Active(number) | Self::Released(number) => number,
        }
    }
}

/// What a lane has heard of its peer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard {
    /// Whether the peer has confirmed the stop since the lane took the connection.
    pub confirmation: Confirmation,
    /// When it last answered anything.
    pub at: Timestamp,
    /// Whether the frame that the queue was writing when the lane took the connection is out.
    pub is_clear: bool,
}

/// Follows the stop at one backend.
#[derive(Clone, Copy, Debug, Default)]
pub struct LaneDuty {
    held: Option<Held>,
    /// The last stop that the peer has confirmed and the user has released.
    done: Option<StopNumber>,
    link: LinkState,
    is_renewed: bool,
}

#[derive(Clone, Copy, Debug)]
struct Held {
    number: StopNumber,
    progress: LaneProgress,
    /// When it is written again, or `None` before the first time.
    writes_at: Option<Timestamp>,
    /// Whether it was written beside an unfinished frame of the queue, which may go out after it.
    is_beside_frame: bool,
}

impl Held {
    const fn new(number: StopNumber) -> Self {
        Self {
            number,
            progress: LaneProgress::Sending,
            writes_at: None,
            is_beside_frame: false,
        }
    }

    fn write(&mut self, heard: Heard, now: Timestamp) -> LaneStep {
        self.writes_at = Some(now.after(REPEAT_PAUSE));
        self.is_beside_frame |= !heard.is_clear;
        LaneStep::Write
    }
}

impl LaneDuty {
    /// Says what comes next, with the last `order` of the latch and what the lane has `heard`.
    ///
    /// A stop that the peer has not confirmed stays with the lane after its release, so that the
    /// peer gets it once it answers again (ADR-0011 rule 11).
    pub fn next(&mut self, order: Option<StopOrder>, heard: Heard, now: Timestamp) -> LaneStep {
        let Some(order) = order.filter(|order| self.done != Some(order.number())) else {
            return LaneStep::Rest;
        };
        let number = order.number();
        let ends_at = heard.at.after(CONNECTION_LIMIT);
        let is_lost = self.link == LinkState::Lost || now >= ends_at;
        let is_renewed = mem::take(&mut self.is_renewed);
        let held = match &mut self.held {
            Some(held) if held.number == number && !is_renewed => held,
            // The lane has waited for the frame of the queue already, and the stop that it writes
            // now answers everyone who has asked for one meanwhile.
            Some(held) if held.progress == LaneProgress::Sending => {
                held.number = number;
                held.writes_at = None;
                held
            }
            held => {
                *held = Some(Held::new(number));
                return LaneStep::Hold;
            }
        };
        let has_come_back = held.progress == LaneProgress::Lost && !is_lost;
        let is_frame_out = held.is_beside_frame && heard.is_clear;
        if has_come_back || is_frame_out {
            *held = Held::new(number);
            return LaneStep::Hold;
        }
        let is_confirmed = heard.confirmation == Confirmation::Received
            && held.progress != LaneProgress::Sending
            && !held.is_beside_frame
            && self.link == LinkState::Up;
        if is_confirmed {
            held.progress = LaneProgress::Confirmed;
            if matches!(order, StopOrder::Active(_)) {
                return LaneStep::Rest;
            }
            return LaneStep::Release;
        }
        let Some(writes_at) = held.writes_at else {
            return held.write(heard, now);
        };
        if is_lost {
            held.progress = LaneProgress::Lost;
            return LaneStep::Await;
        }
        if now >= writes_at {
            return held.write(heard, now);
        }
        LaneStep::AwaitUntil(writes_at.min(ends_at))
    }

    /// Notes that the connection took the stop.
    pub const fn note_written(&mut self) {
        if let Some(held) = &mut self.held
            && matches!(held.progress, LaneProgress::Sending)
        {
            held.progress = LaneProgress::Sent;
        }
    }

    /// Notes that the queue has the connection back, and with it that the peer is owed nothing.
    pub fn note_released(&mut self) {
        self.done = self.held.take().map(|held| held.number).or(self.done);
    }

    /// Notes that what the peer has said about the stop no longer holds, with the present state of
    /// the connection.
    ///
    /// Only a connection that is lost at this moment does not make the lane begin again: that waits
    /// for its return.
    pub fn note_change(&mut self, link: LinkState) {
        let is_loss = self.link == LinkState::Up && link == LinkState::Lost;
        self.is_renewed = self.held.is_some() && !is_loss;
        self.link = link;
    }

    /// Whether the lane has a stop that the connection has not taken yet. Nothing else may be
    /// written before it.
    #[must_use]
    pub fn is_unwritten(&self) -> bool {
        self.held
            .is_some_and(|held| held.progress == LaneProgress::Sending)
    }

    /// The last stop that the lane has or had, and how far it has come.
    #[must_use]
    pub fn progress(&self) -> Option<(StopNumber, LaneProgress)> {
        let held = self.held.map(|held| (held.number, held.progress));
        held.or(self.done.map(|number| (number, LaneProgress::Confirmed)))
    }
}

#[cfg(test)]
mod tests;
