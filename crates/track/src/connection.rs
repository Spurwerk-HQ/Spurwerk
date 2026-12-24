// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joined endpoints and the insulation between them (R-TRK-6).

use crate::piece::EndpointRef;

/// Which rails an insulated joint interrupts, seen from one of its endpoints looking away from the
/// piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Insulation {
    /// Both rails conduct.
    #[default]
    None,
    /// The left rail is interrupted.
    Left,
    /// The right rail is interrupted.
    Right,
    /// Both rails are interrupted.
    Both,
}

impl Insulation {
    /// Every insulation.
    pub const ALL: [Self; 4] = [Self::None, Self::Left, Self::Right, Self::Both];

    /// The same insulation seen from the other endpoint, or after both pieces were mirrored.
    #[must_use]
    pub const fn swapped(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::None | Self::Both => self,
        }
    }

    /// Whether the left rail is interrupted.
    #[must_use]
    pub const fn interrupts_left(self) -> bool {
        matches!(self, Self::Left | Self::Both)
    }

    /// Whether the right rail is interrupted.
    #[must_use]
    pub const fn interrupts_right(self) -> bool {
        matches!(self, Self::Right | Self::Both)
    }
}

/// Two endpoints that are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Connection {
    first: EndpointRef,
    second: EndpointRef,
    /// Seen from `first`.
    insulation: Insulation,
}

impl Connection {
    /// The conducting connection of two endpoints, whichever comes first.
    #[must_use]
    pub fn new(one: EndpointRef, other: EndpointRef) -> Self {
        Self::insulated(one, other, Insulation::None)
    }

    /// The connection of two endpoints with an insulation as seen from `one`.
    #[must_use]
    pub fn insulated(one: EndpointRef, other: EndpointRef, insulation: Insulation) -> Self {
        if one <= other {
            Self {
                first: one,
                second: other,
                insulation,
            }
        } else {
            Self {
                first: other,
                second: one,
                insulation: insulation.swapped(),
            }
        }
    }

    /// Both endpoints.
    #[must_use]
    pub const fn ends(self) -> [EndpointRef; 2] {
        [self.first, self.second]
    }

    /// The insulation as seen from the first endpoint.
    #[must_use]
    pub const fn insulation(self) -> Insulation {
        self.insulation
    }

    /// The connection after both pieces were mirrored.
    pub(crate) const fn mirrored(self) -> Self {
        Self {
            insulation: self.insulation.swapped(),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::EndpointIndex;

    use super::*;
    use crate::test_track::id;

    #[test]
    fn a_connection_is_the_same_from_both_ends() {
        let end = |piece| EndpointRef {
            piece: id(piece),
            index: EndpointIndex(0),
        };
        let one = Connection::insulated(end(1), end(2), Insulation::Left);
        let other = Connection::insulated(end(2), end(1), Insulation::Right);
        assert_eq!(one, other);
        assert_eq!(other.insulation(), Insulation::Left);
    }
}
