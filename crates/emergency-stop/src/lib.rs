// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The emergency stop without its threads and connections (ADR-0011 rules 2 and 4).
//!
//! The latch decides whether the layout is stopped; the duty of a lane decides what the thread of
//! one backend does next.

mod alarm;
pub mod api;
mod lane_duty;
mod latch;
mod stop;
mod watchdog;
