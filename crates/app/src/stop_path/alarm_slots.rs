// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backend tells the latch.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::cause_of_alarm;
use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::Turns;
use spwk_shared_kernel::api::Timestamp;

use crate::stop_path::cause_slot::CauseSlot;
use crate::stop_path::waker::Waker;

/// The alarms of one backend, which exist before the path does.
#[derive(Debug)]
pub(crate) struct AlarmSlots {
    connection: ConnectionId,
    latch: Arc<Waker>,
    turns: Arc<Turns>,
    stop_held: CauseSlot,
    lost: CauseSlot,
    is_link_changed: AtomicBool,
}

impl AlarmSlots {
    /// The slots of `connection`, which wake `latch` and begin a stop in `turns`.
    pub(super) fn new(connection: ConnectionId, latch: Arc<Waker>, turns: Arc<Turns>) -> Self {
        Self {
            connection,
            latch,
            turns,
            stop_held: CauseSlot::new(StopCause::Station(connection)),
            lost: CauseSlot::new(StopCause::LostConnection(connection)),
            is_link_changed: AtomicBool::new(false),
        }
    }

    pub(super) const fn connection(&self) -> ConnectionId {
        self.connection
    }

    /// Notes `alarm` and wakes the latch, without waiting for it.
    pub(super) fn raise(&self, alarm: Alarm) {
        if let Some(cause) = cause_of_alarm(self.connection, alarm.kind) {
            let slots = [&self.stop_held, &self.lost];
            if let Some(slot) = slots.into_iter().find(|slot| slot.cause() == cause) {
                slot.trigger(&self.turns, alarm.at);
            }
        }
        match alarm.kind {
            AlarmKind::StopHeld => {}
            AlarmKind::ConnectionLost { .. } | AlarmKind::ConnectionReturned => {
                self.is_link_changed.store(true, Ordering::SeqCst);
            }
        }
        self.latch.wake();
    }

    pub(super) fn take(&self) -> impl Iterator<Item = (StopCause, Timestamp)> {
        self.stop_held.take().into_iter().chain(self.lost.take())
    }

    /// Whether the connection was lost or returned since the last call.
    pub(super) fn take_link_change(&self) -> bool {
        self.is_link_changed.swap(false, Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use spwk_hal::api::TrackPower;

    use super::*;

    const ID: ConnectionId = ConnectionId::new(7);

    fn at(seconds: u64) -> Timestamp {
        Timestamp::from_start(Duration::from_secs(seconds))
    }

    #[test]
    fn alarms_reach_the_latch_with_their_cause() {
        let slots = AlarmSlots::new(ID, Arc::default(), Arc::default());
        let raise = |seconds, kind| {
            let at = at(seconds);
            slots.raise(Alarm { at, kind });
        };
        raise(1, AlarmKind::StopHeld);
        let triggers: Vec<_> = slots.take().collect();
        assert_eq!(triggers, [(StopCause::Station(ID), at(1))]);
        assert!(!slots.take_link_change(), "the connection is as it was");
        raise(2, AlarmKind::ConnectionLost { track_power: None });
        let triggers: Vec<_> = slots.take().collect();
        assert_eq!(triggers, [(StopCause::LostConnection(ID), at(2))]);
        raise(3, AlarmKind::ConnectionReturned);
        assert_eq!(slots.take().count(), 0);
        assert!(slots.take_link_change());
        assert!(!slots.take_link_change());
    }

    #[test]
    fn only_an_alarm_that_stops_the_layout_ends_free_operation() {
        let off = Some(TrackPower::Off);
        for (kind, is_free) in [
            (AlarmKind::StopHeld, false),
            (AlarmKind::ConnectionLost { track_power: None }, false),
            (AlarmKind::ConnectionLost { track_power: off }, true),
            (AlarmKind::ConnectionReturned, true),
        ] {
            let turns = Arc::<Turns>::default();
            let slots = AlarmSlots::new(ID, Arc::default(), Arc::clone(&turns));
            slots.raise(Alarm { at: at(1), kind });
            assert_eq!(turns.now().is_free(), is_free, "{kind:?}");
        }
    }
}
