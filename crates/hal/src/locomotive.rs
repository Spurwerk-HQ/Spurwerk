// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Locomotives by their DCC address, and how they move.

use crate::function::FunctionNumber;
use crate::function::FunctionState;

/// The DCC address of a locomotive (RCN-211 §3, RCN-212 §2).
///
/// Address 0 reaches every decoder, so it names no locomotive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocomotiveAddress(u16);

impl LocomotiveAddress {
    /// The first address.
    pub const MIN: Self = Self(1);

    /// The last address.
    pub const MAX: Self = Self(10_239);

    /// The address `number`, or `None` when no locomotive can have it.
    #[must_use]
    pub const fn new(number: u16) -> Option<Self> {
        if Self::MIN.0 <= number && number <= Self::MAX.0 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number that the user knows.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// A speed step of the 126 that DCC has at most, or 0 for a locomotive that brakes to a standstill
/// (RCN-212 §2.2.2).
///
/// A backend whose peer drives with fewer steps converts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpeedStep(u8);

impl SpeedStep {
    /// Standstill.
    pub const STOP: Self = Self(0);

    /// Full speed.
    pub const MAX: Self = Self(126);

    /// The step `number`, or `None` above full speed.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number <= Self::MAX.0 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number of the step.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Which end of a locomotive goes first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Its first end.
    #[default]
    Forward,
    /// Its second end.
    Reverse,
}

/// The speed and the direction that a locomotive is told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Motion {
    /// How fast it goes.
    pub speed: SpeedStep,
    /// Which end goes first, also while it stands.
    pub direction: Direction,
}

/// What a backend can be asked to do with a locomotive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LocomotiveCommand {
    /// Reports its state now, and every change of it until it is let go.
    Follow,
    /// Ends [`Follow`](Self::Follow); the locomotive goes on as it is.
    LetGo,
    /// Sets its speed and direction, which it takes on with its momentum.
    Drive(Motion),
    /// Stops it at once, without its momentum.
    Stop,
    /// Switches one of its functions.
    Switch(FunctionNumber, FunctionState),
}

impl Motion {
    /// A standstill in the same direction.
    #[must_use]
    pub const fn stopped(self) -> Self {
        Self {
            speed: SpeedStep::STOP,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_a_locomotive_can_have_is_an_address() {
        for (number, is_address) in [(0, false), (1, true), (10_239, true), (10_240, false)] {
            let address = LocomotiveAddress::new(number);
            assert_eq!(
                address.map(LocomotiveAddress::get),
                is_address.then_some(number)
            );
        }
    }

    #[test]
    fn a_speed_step_ends_at_full_speed() {
        assert_eq!(SpeedStep::new(0), Some(SpeedStep::STOP));
        assert_eq!(SpeedStep::new(126), Some(SpeedStep::MAX));
        assert_eq!(SpeedStep::new(127), None);
    }
}
