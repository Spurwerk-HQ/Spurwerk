// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Curves in the plane that track is made of.
//!
//! Coordinates are millimetres in layout space, x to the right and y up. Angles turn against the
//! clock, and so does a positive curvature. A curve is measured by the length along it.

pub mod api;

mod arcs;
mod bezier;
mod bounds;
mod conversion;
mod curvature;
mod curve;
mod curve_key;
mod easement;
mod error;
mod intersection;
mod parallel;
mod placement;
mod pose;
mod quadrature;
mod reach;
mod root;
mod sweep;
