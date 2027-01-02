// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The hardware ports (ADR-0003): what Spurwerk asks of a command station and hears from it.
//!
//! A backend translates between its wire protocol and these types and nothing else.

mod accessory;
mod alarm;
pub mod api;
mod backend;
mod capabilities;
mod command_number;
mod connection_id;
mod connection_watchdog;
mod feedback;
mod frame_gate;
mod function;
mod locomotive;
mod message;
mod stop_lane;
mod track_power;
mod turns;
