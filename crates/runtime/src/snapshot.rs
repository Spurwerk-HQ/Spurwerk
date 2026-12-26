// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The state of the layout at one moment, as everything outside the runtime sees it.

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Capabilities;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::Detection;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::Functions;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::TurnoutPosition;
use spwk_hal::api::WatchdogState;

use crate::connection::StopKey;

/// The state of the layout at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// The connected command stations.
    pub connections: Vec<ConnectionState>,
}

/// What is known about one command station.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionState {
    /// Its ID in this session.
    pub id: ConnectionId,
    /// The name that the user gave it.
    pub name: String,
    /// What it offers.
    pub capabilities: Capabilities,
    /// The track power that it reported last, or `None` while it is not known.
    pub track_power: Option<TrackPower>,
    /// What it was told and has not confirmed yet.
    pub switching_to: Option<TrackPower>,
    /// Whether it was told to switch the track power on and has not confirmed since then that the
    /// track has none.
    pub may_have_power: bool,
    /// Whether it says that it watches over the connection, or `None` while it is not known.
    pub connection_watchdog: Option<WatchdogState>,
    /// Whether the command station answers.
    pub link: LinkState,
    /// Whether a stop key of it is within reach.
    pub stop_key: StopKey,
    /// The locomotives that are driven through it, in the order of their addresses.
    pub locomotives: Vec<LocomotiveState>,
    /// The accessories that are switched through it, in the order of their addresses.
    pub accessories: Vec<AccessoryState>,
    /// The inputs that it can have, in their order.
    pub inputs: Vec<InputState>,
    /// The locomotives that answer through RailCom, in the order of their addresses.
    pub detected: Vec<Detection>,
}

/// What is known about an accessory that the program switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccessoryState {
    /// Its DCC address.
    pub address: AccessoryAddress,
    /// The position that the command station reported last, or `None` while it is not known.
    pub position: Option<TurnoutPosition>,
    /// What it was told and has not reported yet.
    pub switching_to: Option<TurnoutPosition>,
}

/// What is known about a feedback input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputState {
    /// The input.
    pub input: FeedbackInput,
    /// What it reported last, or `None` while it is not known.
    pub occupancy: Option<Occupancy>,
}

/// What is known about a locomotive that the program drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocomotiveState {
    /// Its DCC address.
    pub address: LocomotiveAddress,
    /// The motion that the command station reported last, or `None` while it is not known.
    pub motion: Option<Motion>,
    /// The motion that was asked for last, by whomever, or `None` while nothing is known.
    pub target: Option<Motion>,
    /// The functions that the command station reported.
    pub functions: Functions,
    /// What functions were switched to that are not reported yet.
    pub switching_to: Functions,
}

/// The track power of the whole layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LayoutPower {
    /// No command station has anything to do with it.
    #[default]
    None,
    /// At least one command station does not report it, and none is known to have it on.
    Unknown,
    /// No track has power.
    Off,
    /// Every track has power.
    On,
    /// Some track has power.
    PartlyOn,
    /// At least one command station has to confirm that it switched it on.
    SwitchingOn,
    /// At least one command station has to confirm that it switched it off.
    SwitchingOff,
}

impl Snapshot {
    /// The track power of all command stations together.
    #[must_use]
    pub fn track_power(&self) -> LayoutPower {
        let is_involved =
            |one: &&ConnectionState| one.capabilities.track_power != TrackPowerSupport::None;
        let involved = || self.connections.iter().filter(is_involved);
        let is_switching = |power| involved().any(|one| one.switching_to == Some(power));
        let is_any = |power| involved().any(|one| one.track_power == power);
        if involved().next().is_none() {
            LayoutPower::None
        } else if is_switching(TrackPower::Off) {
            LayoutPower::SwitchingOff
        } else if is_switching(TrackPower::On) {
            LayoutPower::SwitchingOn
        } else if !is_any(Some(TrackPower::On)) {
            if is_any(None) {
                LayoutPower::Unknown
            } else {
                LayoutPower::Off
            }
        } else if is_any(Some(TrackPower::Off)) || is_any(None) {
            LayoutPower::PartlyOn
        } else {
            LayoutPower::On
        }
    }

    /// Whether some track has power, may have it or is about to get it, so that trains could go on
    /// without the program (ADR-0011 rule 11).
    #[must_use]
    pub fn may_run_on(&self) -> bool {
        let is_off = |one: &ConnectionState| {
            one.track_power == Some(TrackPower::Off)
                && one.switching_to != Some(TrackPower::On)
                && !one.may_have_power
        };
        !self.connections.iter().all(is_off)
    }

    /// Whether some track has power while nobody could stop the layout away from the program
    /// (R-SAFE-10, ADR-0032 rule 6).
    #[must_use]
    pub fn lacks_stop_key(&self) -> bool {
        let has_power = |one: &ConnectionState| one.track_power == Some(TrackPower::On);
        let has_key = |one: &ConnectionState| {
            one.stop_key == StopKey::WithinReach && one.link == LinkState::Up
        };
        self.connections.iter().any(has_power) && !self.connections.iter().any(has_key)
    }

    /// The command station through which locomotives are driven, if one is connected that can.
    #[must_use]
    pub fn driver(&self) -> Option<&ConnectionState> {
        let mut connections = self.connections.iter();
        connections.find(|one| one.capabilities.driving != DrivingSupport::None)
    }

    /// The command station through which accessories are switched, if one is connected that can.
    #[must_use]
    pub fn accessory_station(&self) -> Option<&ConnectionState> {
        let mut connections = self.connections.iter();
        connections.find(|one| one.capabilities.accessories != AccessorySupport::None)
    }

    /// The command station that tells about the track, if one is connected that does.
    #[must_use]
    pub fn feedback_station(&self) -> Option<&ConnectionState> {
        let mut connections = self.connections.iter();
        connections.find(|one| one.capabilities.feedback != FeedbackSupport::None)
    }

    /// Whether the user can switch the track power.
    #[must_use]
    pub fn can_switch_track_power(&self) -> bool {
        let mut connections = self.connections.iter();
        connections.any(|one| one.capabilities.track_power == TrackPowerSupport::Switched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Option<TrackPower> = Some(TrackPower::On);
    const OFF: Option<TrackPower> = Some(TrackPower::Off);

    fn snapshot(states: &[(Option<TrackPower>, Option<TrackPower>)]) -> Snapshot {
        let support = TrackPowerSupport::Switched;
        let state = |(track_power, switching_to): &(_, _)| ConnectionState {
            id: ConnectionId::new(1),
            name: String::new(),
            capabilities: Capabilities::default().with_track_power(support),
            track_power: *track_power,
            switching_to: *switching_to,
            may_have_power: false,
            connection_watchdog: None,
            link: LinkState::Up,
            stop_key: StopKey::default(),
            locomotives: Vec::new(),
            accessories: Vec::new(),
            inputs: Vec::new(),
            detected: Vec::new(),
        };
        Snapshot {
            connections: states.iter().map(state).collect(),
        }
    }

    #[test]
    fn the_layout_is_only_called_off_when_every_command_station_says_so() {
        for (states, expected) in [
            (&[][..], LayoutPower::None),
            (&[(OFF, None), (OFF, None)], LayoutPower::Off),
            (&[(OFF, None), (None, None)], LayoutPower::Unknown),
            (&[(ON, None), (None, None)], LayoutPower::PartlyOn),
            (&[(ON, None), (OFF, None)], LayoutPower::PartlyOn),
            (&[(ON, None), (ON, None)], LayoutPower::On),
            (&[(OFF, ON), (OFF, None)], LayoutPower::SwitchingOn),
            (&[(OFF, ON), (ON, OFF)], LayoutPower::SwitchingOff),
        ] {
            assert_eq!(snapshot(states).track_power(), expected, "{states:?}");
        }
    }

    #[test]
    fn only_a_layout_that_is_known_to_be_off_cannot_run_on() {
        for (states, expected) in [
            (&[][..], false),
            (&[(OFF, None), (OFF, OFF)], false),
            (&[(OFF, None), (None, None)], true),
            (&[(OFF, None), (ON, None)], true),
            (&[(ON, OFF)], true),
            (&[(OFF, ON)], true),
        ] {
            assert_eq!(snapshot(states).may_run_on(), expected, "{states:?}");
        }
    }

    #[test]
    fn a_layout_with_power_needs_a_stop_key_within_reach_that_still_works() {
        let mut snapshot = snapshot(&[(OFF, None), (ON, OFF)]);
        assert!(snapshot.lacks_stop_key());
        snapshot.connections[0].stop_key = StopKey::WithinReach;
        assert!(!snapshot.lacks_stop_key());
        snapshot.connections[0].link = LinkState::Lost;
        assert!(snapshot.lacks_stop_key(), "nobody hears of its stop");
        snapshot.connections[1].track_power = OFF;
        assert!(!snapshot.lacks_stop_key(), "nothing drives");
    }

    #[test]
    fn a_command_station_without_track_power_does_not_count() {
        let mut snapshot = snapshot(&[(None, None), (ON, None)]);
        snapshot.connections[0].capabilities = Capabilities::default();
        assert_eq!(snapshot.track_power(), LayoutPower::On);
        assert!(snapshot.can_switch_track_power());
        snapshot.connections[1].capabilities =
            Capabilities::default().with_track_power(TrackPowerSupport::Reported);
        assert_eq!(snapshot.track_power(), LayoutPower::On);
        assert!(!snapshot.can_switch_track_power());
    }
}
