// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A sink for tests that are not about alarms.

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmSink;

/// Takes every alarm and forgets it.
#[derive(Clone, Copy, Debug)]
pub struct NoAlarms;

impl AlarmSink for NoAlarms {
    fn raise(&self, _alarm: Alarm) {}
}
