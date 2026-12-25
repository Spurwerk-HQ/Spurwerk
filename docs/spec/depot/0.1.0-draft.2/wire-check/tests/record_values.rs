// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joint checks of decoded synthetic record values after structural validation.

#[path = "record_values/calendar.rs"]
mod calendar;
#[path = "record_values/custom_grants.rs"]
mod custom_grants;
#[path = "record_values/exact.rs"]
mod exact;
#[path = "record_values/measurements.rs"]
mod measurements;
#[path = "record_values/placements.rs"]
mod placements;
#[path = "record_values/price_precision.rs"]
mod price_precision;
#[path = "record_values/review.rs"]
mod review;
