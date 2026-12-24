// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Values that say where they come from.

/// A technical value of an article (ADR-0054 rules 5 and 6).
#[derive(Clone, Debug, PartialEq)]
pub enum Value<T> {
    /// The value is known.
    Known {
        /// The value.
        value: T,
        /// How far an article may differ from it, if a source states that.
        tolerance: Option<T>,
        /// What it rests on; the user's own entries and imports may leave it out.
        evidence: Option<Evidence>,
    },
    /// No source states the value.
    Unknown,
    /// The article cannot have the value.
    Inapplicable,
}

/// What a value rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    /// The key of the entry in the list of sources.
    pub source: String,
    /// The day on which the source was checked, as RFC 3339 writes a date.
    pub checked: String,
    /// Whether a second look confirmed the value.
    pub status: EvidenceStatus,
}

/// How sure a value is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceStatus {
    /// The value still waits for its confirmation and is shown as such.
    Provisional,
    /// The value is confirmed.
    Confirmed,
}

impl<T> Value<T> {
    /// A value without evidence.
    pub const fn plain(value: T) -> Self {
        Self::Known {
            value,
            tolerance: None,
            evidence: None,
        }
    }

    /// What a known value rests on, if it says so.
    #[must_use]
    pub const fn evidence(&self) -> Option<&Evidence> {
        match self {
            Self::Known { evidence, .. } => evidence.as_ref(),
            Self::Unknown | Self::Inapplicable => None,
        }
    }

    /// Whether a known value says what it rests on.
    pub(crate) const fn is_evident(&self) -> bool {
        !matches!(self, Self::Known { evidence: None, .. })
    }

    /// The value, if it is known.
    pub const fn known(&self) -> Option<&T> {
        match self {
            Self::Known { value, .. } => Some(value),
            Self::Unknown | Self::Inapplicable => None,
        }
    }
}
