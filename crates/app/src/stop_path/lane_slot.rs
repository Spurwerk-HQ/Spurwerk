// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the latch and one lane tell each other.

use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use spwk_emergency_stop::api::LaneProgress;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::StopOrder;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;

use crate::stop_path::alarm_slots::AlarmSlots;
use crate::stop_path::epochs::Epoch;
use crate::stop_path::waker::Waker;

/// The lowest bits of a report, which hold the progress.
const PROGRESS_BITS: u32 = 2;

/// The bits of a report above those, which hold the epoch; the rest holds the number of the stop.
const EPOCH_BITS: u32 = u32::BITS;

/// Every progress; its place is its code in a report.
const PROGRESSES: [LaneProgress; 1 << PROGRESS_BITS] = [
    LaneProgress::Sending,
    LaneProgress::Sent,
    LaneProgress::Confirmed,
    LaneProgress::Lost,
];

/// The bit of an order that says that the user has released the stop; the rest is its number.
const RELEASED: u64 = 1;

/// The slots between the latch and one lane.
#[derive(Debug)]
pub(super) struct LaneSlot {
    pub(super) id: ConnectionId,
    pub(super) thread: Waker,
    pub(super) alarms: Arc<AlarmSlots>,
    /// The last stop and whether the user has released it, or 0 before the first.
    order: AtomicU64,
    /// The number of the stop that the lane has, or 0, the epoch in which that was so, and its
    /// progress.
    report: AtomicU64,
    /// Whether the latch has to give signs of life through this lane.
    needs_heartbeat: bool,

    /// Whether the lane has to write one.
    has_heartbeat: AtomicBool,
}

impl LaneSlot {
    pub(super) fn new(watchdog: ConnectionWatchdog, alarms: Arc<AlarmSlots>) -> Self {
        Self {
            id: alarms.connection(),
            thread: Waker::default(),
            alarms,
            order: AtomicU64::new(0),
            report: AtomicU64::new(0),
            needs_heartbeat: watchdog == ConnectionWatchdog::WithHeartbeat,
            has_heartbeat: AtomicBool::new(false),
        }
    }

    /// Hands the stop to the lane, or the release of the one before. Only the latch does.
    ///
    /// The lane keeps a stop that it has not seen before the release.
    pub(super) fn hand(&self, stop: Option<StopNumber>) {
        let before = self.order.load(Ordering::SeqCst);
        let code = match stop {
            Some(number) => number.get().get() << 1,
            None if before == 0 => 0,
            None => before | RELEASED,
        };
        if code != before {
            self.order.store(code, Ordering::SeqCst);
            self.thread.wake();
        }
    }

    /// The last stop that the latch handed over.
    pub(super) fn order(&self) -> Option<StopOrder> {
        let code = self.order.load(Ordering::SeqCst);
        let number = number(code >> 1)?;
        Some(if code & RELEASED == 0 {
            StopOrder::Active(number)
        } else {
            StopOrder::Released(number)
        })
    }

    /// The epoch of the peer.
    pub(super) fn epoch(&self) -> Epoch {
        self.alarms.epochs.now()
    }

    /// Lets the lane write its stop again and wait for a new confirmation.
    pub(super) fn renew(&self) {
        self.alarms.epochs.begin();
    }

    /// Wakes the lane if it has not reported in the present epoch.
    pub(super) fn follow_epoch(&self) {
        if !self.is_up_to_date(self.report.load(Ordering::SeqCst)) {
            self.thread.wake();
        }
    }

    fn is_up_to_date(&self, report: u64) -> bool {
        epoch(report) == self.epoch()
    }

    /// Whether the lane has nothing left to do for the last stop.
    pub(super) fn is_settled(&self) -> bool {
        self.order().is_none_or(|order| self.has_settled(order))
    }

    /// Whether the lane has a stop that is in force and nothing left to do for it.
    pub(super) fn is_stopped(&self) -> bool {
        let order = self.order();
        order.is_some_and(|order| matches!(order, StopOrder::Active(_)) && self.has_settled(order))
    }

    fn has_settled(&self, order: StopOrder) -> bool {
        let report = self.reported();
        report.is_some_and(|(number, progress)| number == order.number() && progress.is_settled())
    }

    /// Lets the lane write a sign of life, if its command station waits for them.
    pub(super) fn beat(&self) {
        if self.needs_heartbeat {
            self.has_heartbeat.store(true, Ordering::SeqCst);
            self.thread.wake();
        }
    }

    pub(super) const fn needs_heartbeat(&self) -> bool {
        self.needs_heartbeat
    }

    pub(super) fn take_heartbeat(&self) -> bool {
        self.has_heartbeat.swap(false, Ordering::SeqCst)
    }

    /// Tells what the lane saw during `epoch`, and returns whether this is news.
    pub(super) fn report(&self, report: Option<(StopNumber, LaneProgress)>, epoch: Epoch) -> bool {
        let stop = report.map_or(0, |(number, progress)| {
            let progress = (0..).zip(PROGRESSES).find(|(_, one)| *one == progress);
            let progress = progress.map_or(0, |(code, _)| code);
            (number.get().get() << (EPOCH_BITS + PROGRESS_BITS)) | progress
        });
        let code = stop | (u64::from(epoch.code()) << PROGRESS_BITS);
        self.report.swap(code, Ordering::SeqCst) != code
    }

    /// The last stop that the lane has or had, and how far it has come. A report from an earlier
    /// epoch only says which stop it is.
    pub(super) fn reported(&self) -> Option<(StopNumber, LaneProgress)> {
        let code = self.report.load(Ordering::SeqCst);
        let number = number(code >> (EPOCH_BITS + PROGRESS_BITS))?;
        if !self.is_up_to_date(code) {
            return Some((number, LaneProgress::Sending));
        }
        let place = code & ((1 << PROGRESS_BITS) - 1);
        let mut progresses = (0_u64..).zip(PROGRESSES);
        let (_, progress) = progresses.find(|(code, _)| *code == place)?;
        Some((number, progress))
    }
}

/// The epoch of a report.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the bits above belong to the number of the stop"
)]
const fn epoch(report: u64) -> Epoch {
    Epoch::new((report >> PROGRESS_BITS) as u32)
}

fn number(code: u64) -> Option<StopNumber> {
    NonZeroU64::new(code).map(StopNumber::new)
}

#[cfg(test)]
mod tests {
    use spwk_hal::api::Alarm;
    use spwk_hal::api::AlarmKind;
    use spwk_shared_kernel::api::Timestamp;

    use super::*;

    const FIRST: StopNumber = StopNumber::FIRST;

    fn lane() -> LaneSlot {
        let alarms = AlarmSlots::new(ConnectionId::new(7), Arc::default(), Arc::default());
        LaneSlot::new(ConnectionWatchdog::None, Arc::new(alarms))
    }

    #[test]
    fn a_lane_that_looks_only_after_the_release_still_finds_the_stop() {
        let lane = lane();
        lane.hand(None);
        assert_eq!(lane.order(), None);
        lane.hand(Some(FIRST));
        assert_eq!(lane.order(), Some(StopOrder::Active(FIRST)));
        for _ in 0..2 {
            lane.hand(None);
            assert_eq!(lane.order(), Some(StopOrder::Released(FIRST)));
        }
        lane.hand(Some(FIRST.next()));
        assert_eq!(lane.order(), Some(StopOrder::Active(FIRST.next())));
    }

    #[test]
    fn a_lane_is_settled_once_its_last_stop_is_confirmed_or_lost() {
        let lane = lane();
        assert!(lane.is_settled());
        assert!(!lane.is_stopped());
        for progress in PROGRESSES {
            lane.hand(Some(FIRST));
            lane.report(Some((FIRST, progress)), lane.epoch());
            assert_eq!(lane.is_settled(), progress.is_settled(), "{progress:?}");
            assert_eq!(lane.is_stopped(), progress.is_settled(), "{progress:?}");
            lane.hand(None);
            assert_eq!(lane.is_settled(), progress.is_settled(), "{progress:?}");
            assert!(!lane.is_stopped());
            lane.hand(Some(FIRST.next()));
            assert!(!lane.is_settled(), "{progress:?}");
        }
    }

    #[test]
    fn a_report_keeps_its_stop_and_its_progress() {
        let lane = lane();
        assert_eq!(lane.reported(), None);
        for progress in PROGRESSES {
            let report = Some((FIRST.next(), progress));
            assert!(lane.report(report, lane.epoch()));
            assert!(!lane.report(report, lane.epoch()));
            assert_eq!(lane.reported(), report);
        }
    }

    /// The lane has not looked since, so nobody may rely on what it said before.
    #[test]
    fn what_a_lane_said_before_its_peer_changed_settles_nothing() {
        for kind in [
            AlarmKind::ConnectionLost { track_power: None },
            AlarmKind::ConnectionReturned,
            AlarmKind::StopUndone,
        ] {
            for progress in PROGRESSES {
                let lane = lane();
                let before = lane.epoch();
                lane.hand(Some(FIRST));
                lane.report(Some((FIRST, progress)), before);
                let at = Timestamp::default();
                lane.alarms.raise(Alarm { at, kind });
                assert!(!lane.is_stopped() && !lane.is_settled(), "{kind:?}");
                assert_eq!(lane.reported(), Some((FIRST, LaneProgress::Sending)));

                lane.report(Some((FIRST, LaneProgress::Confirmed)), before);
                assert!(!lane.is_settled(), "a lane that was late, {kind:?}");
                lane.report(Some((FIRST, LaneProgress::Confirmed)), lane.epoch());
                assert!(lane.is_stopped() && lane.is_settled(), "{kind:?}");
            }
        }
    }
}
