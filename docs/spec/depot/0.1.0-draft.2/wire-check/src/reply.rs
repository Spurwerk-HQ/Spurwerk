// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Flat JSON responses checked before applying the decoded device profile.

use crate::authorisation::Shape;
pub(super) use crate::flat::Refusal;

#[derive(Clone, Copy)]
pub(super) enum Expected {
    Challenge,
    Issued,
    Failure,
}

impl Expected {
    fn shape(self) -> Shape {
        match self {
            Self::Challenge => Shape::Challenge,
            Self::Issued => Shape::Issued,
            Self::Failure => Shape::Failure,
        }
    }
}

pub(super) fn check(expected: Expected, bytes: &[u8]) -> Result<(), Refusal> {
    crate::flat::read(bytes, |pairs| {
        expected.shape().accepts(pairs, bytes.len()).then_some(())
    })
}
