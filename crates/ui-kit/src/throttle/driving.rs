// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a throttle knows of its locomotive and what the user wants from it.

use spwk_ports_platform::api::Marked;

/// What a throttle shows of its locomotive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThrottleState {
    /// What the user can do.
    pub control: ThrottleControl,
    /// The speed step that was asked for.
    pub speed: u8,
    /// The last speed step.
    pub last_speed: u8,
    /// Where it drives to, or `None` while that is not known.
    pub direction: Option<ThrottleDirection>,
}

/// What the user can do with a throttle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThrottleControl {
    /// Everything.
    Full,
    /// Only to stop, because nobody knows what the locomotive does.
    StopOnly,
    /// Only to read it.
    None,
}

/// Where a locomotive drives to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThrottleDirection {
    /// With its rear end ahead.
    Reverse,
    /// With its front end ahead.
    Forward,
}

/// A button of a function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThrottleFunction {
    /// Its name.
    pub label: String,
    /// Whether it is on, or `None` while that is not known.
    pub state: Option<Marked>,
}

/// What the user wants from a locomotive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThrottleInput {
    /// This speed step.
    Speed(u8),
    /// The other direction.
    Turn(ThrottleDirection),
    /// To stand at once.
    Stop,
    /// The function at this place switched.
    Function(usize),
    /// Nothing more.
    LetGo,
}

impl ThrottleDirection {
    /// Every direction, in the order in which the options stand.
    pub const ALL: [Self; 2] = [Self::Reverse, Self::Forward];
}
