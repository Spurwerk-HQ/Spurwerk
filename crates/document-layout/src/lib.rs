// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sets a document on pages in the words of one language (ADR-0013 rule 5).
//!
//! The writers of PDF, SVG and PNG and the print preview draw the same [`Layout`](api::Layout), so
//! that what is shown, what is printed and what a screen reader reads cannot differ.

pub mod api;

mod element;
mod figure_flow;
mod flow;
mod font;
mod furniture;
mod layout;
mod table_flow;
#[cfg(test)]
mod tests;
mod wording;
