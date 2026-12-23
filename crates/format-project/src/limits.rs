// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bounds of a Project file, with room for many times the largest layout planned for (A3).

/// The largest file in bytes.
pub(crate) const FILE: usize = 256 << 20;
/// The most entries of an archive.
pub(crate) const ENTRIES: usize = 1024;
/// The longest name of an entry in bytes.
pub(crate) const NAME: usize = 255;
/// The largest manifest in bytes.
pub(crate) const MANIFEST: usize = 1 << 20;
/// The largest part in bytes once it is decompressed.
pub(crate) const PART: usize = 64 << 20;
/// The largest sum of all parts in bytes once they are decompressed.
pub(crate) const ALL_PARTS: usize = 128 << 20;
/// The base-2 logarithm of the largest window of a frame.
pub(crate) const WINDOW_LOG: u32 = 23;
/// The longest text in characters.
pub(crate) const TEXT: usize = 10_000;
