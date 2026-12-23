// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Spurwerk programs and the composition of their components (07 §2.3).

pub mod api;
mod command_line;
#[cfg(feature = "desktop")]
mod desktop;
mod log;
mod session;
mod start_error;
