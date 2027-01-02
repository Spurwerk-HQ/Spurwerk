// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the plan shows over the track (design system 14 §5).

/// A property of the track that the plan shows over it, one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Overlay {
    /// The heights of the ends and the grades between them.
    Heights,
}
