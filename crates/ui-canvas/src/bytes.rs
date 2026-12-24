// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Numbers as the bytes that a buffer of the graphics device holds.

use glam::DVec2;

/// The content of a buffer in the making.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Bytes(Vec<u8>);

impl Bytes {
    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.0
    }

    pub(crate) const fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn push(&mut self, value: f32) {
        self.0.extend(value.to_ne_bytes());
    }

    /// Adds the coordinates of a point near the origin, where `f32` is precise enough.
    pub(crate) fn push_point(&mut self, point: DVec2) {
        let point = point.as_vec2();
        self.push(point.x);
        self.push(point.y);
    }

    pub(crate) fn push_index(&mut self, index: u32) {
        self.0.extend(index.to_ne_bytes());
    }

    pub(crate) fn append(&mut self, other: &Self) {
        self.0.extend_from_slice(&other.0);
    }

    pub(crate) fn push_colour(&mut self, colour: [u8; 4]) {
        self.0.extend(colour);
    }

    /// Adds zeros until the length is a multiple of `size`.
    pub(crate) fn pad_to(&mut self, size: usize) {
        self.0.resize(self.0.len().next_multiple_of(size), 0);
    }
}
