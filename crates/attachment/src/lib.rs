// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Files that a Project embeds: what they are, and images without their metadata (ADR-0005 rule 3).

pub mod api;

mod attachment;
mod byte_reader;
mod image;
mod jpeg;
mod media_type;
mod orientation;
mod png;
#[cfg(test)]
mod sample;
