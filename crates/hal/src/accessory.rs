// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Turnouts and other accessories by their DCC address, and how they are set.

/// The DCC address of an accessory with two positions, as the user knows it (RCN-213 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccessoryAddress(u16);

impl AccessoryAddress {
    /// The first address.
    pub const MIN: Self = Self(1);

    /// The last address.
    pub const MAX: Self = Self(2048);

    /// The address `number`, or `None` when no accessory can have it.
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

/// How a turnout is set; a signal at the same kind of address shows stop for the diverging
/// position and proceed for the straight one (RCN-213 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurnoutPosition {
    /// The way goes straight on.
    Straight,
    /// The way branches off.
    Diverging,
}

/// What a backend can be asked to do with an accessory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessoryCommand {
    /// Reports its state now, and every change of it until it is let go.
    Follow,
    /// Ends [`Follow`](Self::Follow); the accessory stays as it is.
    LetGo,
    /// Sets it.
    Set(TurnoutPosition),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_an_accessory_can_have_is_an_address() {
        for (number, is_address) in [(0, false), (1, true), (2048, true), (2049, false)] {
            let address = AccessoryAddress::new(number);
            assert_eq!(
                address.map(AccessoryAddress::get),
                is_address.then_some(number)
            );
        }
    }
}
