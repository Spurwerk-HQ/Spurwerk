// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where an article comes from.

/// Where an article comes from and under which terms (ADR-0020, R-LIB-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The user entered it.
    Own,
    /// Our own data, with its licence as an SPDX expression.
    Bundled {
        /// The licence.
        licence: String,
    },
    /// Data of someone else. A Project only refers to such an article and never holds it.
    ThirdParty(ThirdPartySource),
}

/// The data of someone else that an article was read from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThirdPartySource {
    /// The program that the data belongs to, such as `XTrackCAD`.
    pub tool: String,
    /// The name of the data in that program, never a path.
    pub collection: String,
    /// The licence as an SPDX expression, if the data states one.
    pub licence: Option<String>,
    /// The SHA-256 of the file, in hexadecimal digits, which names the version.
    pub version: String,
}

impl ThirdPartySource {
    /// Whether both are versions of one collection.
    #[must_use]
    pub fn is_version_of(&self, other: &Self) -> bool {
        self.tool == other.tool && self.collection == other.collection
    }
}

impl Origin {
    /// Whether a Project may hold the article itself instead of a reference to it.
    #[must_use]
    pub const fn may_be_embedded(&self) -> bool {
        match self {
            Self::Own | Self::Bundled { .. } => true,
            Self::ThirdParty(_) => false,
        }
    }
}
