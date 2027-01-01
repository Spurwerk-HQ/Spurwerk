// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! UI languages: language packs, messages and the formats of numbers and dates (ADR-0006).

pub mod api;
mod bundled;
mod check;
mod convention;
mod direction;
mod error;
mod expansion;
mod languages;
mod limit;
mod manifest;
mod measure;
mod number_mark;
mod outline;
mod pack;
mod template;
#[cfg(test)]
mod test_pack;
mod translator;
mod value;
