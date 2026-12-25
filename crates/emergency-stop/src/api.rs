// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::alarm::cause_of_alarm;
pub use crate::lane_duty::CONNECTION_LIMIT;
pub use crate::lane_duty::LaneDuty;
pub use crate::lane_duty::LaneStep;
pub use crate::lane_duty::REPEAT_PAUSE;
pub use crate::latch::Latch;
pub use crate::latch::LatchState;
pub use crate::stop::LaneProgress;
pub use crate::stop::LaneState;
pub use crate::stop::Stop;
pub use crate::stop::StopCause;
pub use crate::stop::StopInput;
pub use crate::stop::StopNumber;
pub use crate::stop::Watched;
pub use crate::watchdog::Watchdogs;
