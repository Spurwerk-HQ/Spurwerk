// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The functions of a locomotive.

/// The number of a function, from F0 to F68 (RCN-212 §2.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FunctionNumber(u8);

/// Whether a function is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FunctionState {
    /// It is off.
    Off,
    /// It is on.
    On,
}

/// The states of the functions of one locomotive, as far as they are known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Functions {
    /// One bit for each function whose state is known.
    known: u128,
    /// One bit for each function that is on; none that is not known.
    on: u128,
}

impl FunctionNumber {
    /// The last function that DCC has.
    pub const MAX: Self = Self(68);

    /// The function `number`, or `None` when DCC has none with it.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number <= Self::MAX.0 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number after the F.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    /// Every function from F0 to this one.
    pub fn up_to(self) -> impl Iterator<Item = Self> {
        (0..=self.0).map(Self)
    }

    const fn bit(self) -> u128 {
        1 << self.0
    }
}

impl Functions {
    /// No state is known.
    #[must_use]
    pub const fn unknown() -> Self {
        Self { known: 0, on: 0 }
    }

    /// The state of `function`, or `None` while it is not known.
    #[must_use]
    pub const fn state(self, function: FunctionNumber) -> Option<FunctionState> {
        if self.known & function.bit() == 0 {
            None
        } else if self.on & function.bit() == 0 {
            Some(FunctionState::Off)
        } else {
            Some(FunctionState::On)
        }
    }

    /// The same states, with `function` in `state`.
    #[must_use]
    pub const fn with(self, function: FunctionNumber, state: FunctionState) -> Self {
        let mut functions = self.without(function);
        functions.known |= function.bit();
        if matches!(state, FunctionState::On) {
            functions.on |= function.bit();
        }
        functions
    }

    /// The same states, with that of `function` not known.
    #[must_use]
    pub const fn without(self, function: FunctionNumber) -> Self {
        Self {
            known: self.known & !function.bit(),
            on: self.on & !function.bit(),
        }
    }

    /// The states of `newer`, and the present ones where it knows none.
    #[must_use]
    pub const fn updated(self, newer: Self) -> Self {
        Self {
            known: self.known | newer.known,
            on: self.on & !newer.known | newer.on,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: FunctionNumber = FunctionNumber(0);

    #[test]
    fn a_function_ends_where_dcc_does() {
        assert_eq!(FunctionNumber::new(68), Some(FunctionNumber::MAX));
        assert_eq!(FunctionNumber::new(69), None);
        assert_eq!(FunctionNumber::MAX.up_to().count(), 69);
    }

    #[test]
    fn a_newer_report_changes_only_what_it_tells() {
        let (on, off) = (Some(FunctionState::On), Some(FunctionState::Off));
        let before = Functions::default()
            .with(LIGHT, FunctionState::On)
            .with(FunctionNumber::MAX, FunctionState::On);
        let after = before.updated(Functions::default().with(LIGHT, FunctionState::Off));
        assert_eq!(after.state(LIGHT), off);
        assert_eq!(after.state(FunctionNumber::MAX), on);
        assert_eq!(after.state(FunctionNumber(1)), None);
        assert_eq!(before.without(LIGHT).state(LIGHT), None);
    }
}
