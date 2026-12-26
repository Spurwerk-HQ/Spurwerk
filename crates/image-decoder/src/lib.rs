// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Turns the images that a user attached into pixels (ADR-0013 rule 10), without any I/O.

mod decode;
mod jpeg;
mod pixels;
mod png_image;
mod reduction;
mod thumbnail;

pub mod api;
