// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every contract suite is built from.

use std::fmt::Debug;

/// A rule of a contract that an implementation breaks.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{rule}: {observed}")]
pub struct Violation {
    /// The rule, as a sentence.
    pub rule: &'static str,
    /// What happened instead.
    pub observed: String,
}

/// Compares what an implementation did with what `rule` asks for.
pub(crate) fn expect<T: Debug + PartialEq>(
    rule: &'static str,
    actual: &T,
    expected: &T,
) -> Result<(), Violation> {
    if actual == expected {
        return Ok(());
    }
    Err(Violation {
        rule,
        observed: format!("got {actual:?} instead of {expected:?}"),
    })
}
