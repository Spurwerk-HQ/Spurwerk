// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which alarms of a backend stop the layout.

use spwk_hal::api::AlarmKind;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::TrackPower;

use crate::stop::StopCause;

/// Why `alarm` of `connection` stops the layout, or `None` when it does not.
///
/// A lost connection stops nothing only when its tracks are known to have had no power
/// (ADR-0011 rule 11).
#[must_use]
pub fn cause_of_alarm(connection: ConnectionId, alarm: AlarmKind) -> Option<StopCause> {
    match alarm {
        AlarmKind::StopHeld => Some(StopCause::Station(connection)),
        AlarmKind::ConnectionLost { track_power } => {
            (track_power != Some(TrackPower::Off)).then_some(StopCause::LostConnection(connection))
        }
        // The lane writes the present stop again.
        AlarmKind::ConnectionReturned | AlarmKind::StopUndone => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: ConnectionId = ConnectionId::new(3);

    #[test]
    fn a_lost_connection_stops_the_layout_unless_its_tracks_had_no_power() {
        for (track_power, expected) in [
            (Some(TrackPower::On), Some(StopCause::LostConnection(ID))),
            (None, Some(StopCause::LostConnection(ID))),
            (Some(TrackPower::Off), None),
        ] {
            let alarm = AlarmKind::ConnectionLost { track_power };
            assert_eq!(cause_of_alarm(ID, alarm), expected, "{track_power:?}");
        }
    }

    #[test]
    fn a_stop_at_the_command_station_stops_the_layout() {
        let held = cause_of_alarm(ID, AlarmKind::StopHeld);
        assert_eq!(held, Some(StopCause::Station(ID)));
    }

    #[test]
    fn what_only_makes_a_lane_begin_again_is_no_new_stop() {
        for kind in [AlarmKind::ConnectionReturned, AlarmKind::StopUndone] {
            assert_eq!(cause_of_alarm(ID, kind), None, "{kind:?}");
        }
    }
}
