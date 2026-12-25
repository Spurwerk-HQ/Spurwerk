// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::alarm::Alarm;
pub use crate::alarm::AlarmKind;
pub use crate::alarm::AlarmSink;
pub use crate::alarm::Sinks;
pub use crate::backend::Backend;
pub use crate::backend::Command;
pub use crate::backend::Event;
pub use crate::backend::EventSink;
pub use crate::backend::LinkState;
pub use crate::backend::Refusal;
pub use crate::backend::Report;
pub use crate::capabilities::Capabilities;
pub use crate::capabilities::DrivingSupport;
pub use crate::capabilities::TrackPowerSupport;
pub use crate::connection_id::ConnectionId;
pub use crate::connection_watchdog::ConnectionWatchdog;
pub use crate::connection_watchdog::HEARTBEAT_LIMIT;
pub use crate::connection_watchdog::HEARTBEAT_PAUSE;
pub use crate::connection_watchdog::WatchdogState;
pub use crate::frame_gate::FrameGate;
pub use crate::frame_gate::FrameMark;
pub use crate::frame_gate::Ticket;
pub use crate::function::FunctionNumber;
pub use crate::function::FunctionState;
pub use crate::function::Functions;
pub use crate::locomotive::Direction;
pub use crate::locomotive::LocomotiveAddress;
pub use crate::locomotive::LocomotiveCommand;
pub use crate::locomotive::Motion;
pub use crate::locomotive::SpeedStep;
pub use crate::stop_lane::NotWritten;
pub use crate::stop_lane::StopLane;
pub use crate::track_power::TrackPower;
