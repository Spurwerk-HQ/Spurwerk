// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What track lies on and what covers it (R-TRK-15).

/// How a piece of track lies on the layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TrackBed {
    /// Whether it can be seen.
    pub cover: Cover,
    /// What it lies on.
    pub support: Support,
    /// How its rails are held.
    pub sleepers: Sleepers,
}

/// Another value for one property of a bed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BedChange {
    /// Whether the track can be seen.
    Cover(Cover),
    /// What it lies on.
    Support(Support),
    /// How its rails are held.
    Sleepers(Sleepers),
}

impl TrackBed {
    /// The bed after `change`.
    #[must_use]
    pub const fn with(self, change: BedChange) -> Self {
        match change {
            BedChange::Cover(cover) => Self { cover, ..self },
            BedChange::Support(support) => Self { support, ..self },
            BedChange::Sleepers(sleepers) => Self { sleepers, ..self },
        }
    }
}

/// Whether track can be seen from above.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cover {
    /// It lies in the open.
    #[default]
    Open,
    /// It is hidden, as in a tunnel or below the landscape.
    Hidden,
}

/// What track lies on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Support {
    /// The table or the ground.
    #[default]
    Ground,
    /// Roadbed.
    Roadbed,
    /// A bridge.
    Bridge,
}

/// How the rails are held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Sleepers {
    /// By sleepers that can be seen.
    #[default]
    Visible,
    /// Without visible sleepers, as in a street.
    Covered,
}

impl Cover {
    /// Every cover, the usual one first.
    pub const ALL: [Self; 2] = [Self::Open, Self::Hidden];
}

impl Support {
    /// Every support, the usual one first.
    pub const ALL: [Self; 3] = [Self::Ground, Self::Roadbed, Self::Bridge];
}

impl Sleepers {
    /// Every kind, the usual one first.
    pub const ALL: [Self; 2] = [Self::Visible, Self::Covered];
}
