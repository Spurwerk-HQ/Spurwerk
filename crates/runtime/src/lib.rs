// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The operation runtime (04 §5.2): it owns the live state of the layout and is the only holder of
//! the backends.
//!
//! It has no thread of its own: `app` feeds it with requests, events and the time.

mod accessory;
pub mod api;
mod connection;
mod line;
mod locomotive;
mod runtime;
mod snapshot;
mod track_feedback;
