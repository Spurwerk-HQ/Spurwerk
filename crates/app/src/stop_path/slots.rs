// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The atomic slots through which the threads of the emergency stop hand things to each other.

use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use spwk_emergency_stop::api::Life;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Turns;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

use crate::stop_path::alarm_slots::AlarmSlots;
use crate::stop_path::cause_slot::CauseSlot;
use crate::stop_path::lane_slot::LaneSlot;
use crate::stop_path::life_slot::LifeSlot;
use crate::stop_path::life_slot::News;
use crate::stop_path::waker::Waker;

/// Every way into the path.
#[derive(Debug)]
pub(super) struct Slots {
    pub(super) latch: Arc<Waker>,
    /// Who may command. A stop begins here before the latch knows of it, and only the latch ends
    /// one.
    pub(super) turns: Arc<Turns>,
    inputs: [CauseSlot; StopInput::ALL.len()],
    /// The number of the stop that the user releases, or 0.
    release: AtomicU64,
    lives: [LifeSlot; Watched::ALL.len()],
    pub(super) timer: Waker,
    /// When the timer wakes the latch.
    alarm: TimeSlot,
    pub(super) lanes: Vec<LaneSlot>,
    /// Whether the watched threads have ended in good order.
    is_watch_over: AtomicBool,
    /// Whether the latch may end once no lane has anything left to do.
    is_ending: AtomicBool,
    is_ended: AtomicBool,
}

impl Slots {
    /// Slots for `lanes`; the alarms of their backends wake `latch` and use the same `turns`.
    pub(super) fn new(
        latch: Arc<Waker>,
        turns: Arc<Turns>,
        lanes: impl IntoIterator<Item = (ConnectionWatchdog, Arc<AlarmSlots>)>,
    ) -> Self {
        let lane = |(watchdog, alarms)| LaneSlot::new(watchdog, alarms);
        Self {
            latch,
            turns,
            inputs: StopInput::ALL.map(|input| CauseSlot::new(StopCause::Input(input))),
            release: AtomicU64::new(0),
            lives: Watched::ALL.map(LifeSlot::new),
            timer: Waker::default(),
            alarm: TimeSlot::default(),
            lanes: lanes.into_iter().map(lane).collect(),
            is_watch_over: AtomicBool::new(false),
            is_ending: AtomicBool::new(false),
            is_ended: AtomicBool::new(false),
        }
    }

    pub(super) fn trigger(&self, input: StopInput, at: Timestamp) {
        let cause = StopCause::Input(input);
        if let Some(slot) = self.inputs.iter().find(|slot| slot.cause() == cause) {
            slot.trigger(&self.turns, at);
        }
        self.latch.wake();
    }

    /// Takes every trigger that waits, those of the user first.
    pub(super) fn take_triggers(&self) -> impl Iterator<Item = (StopCause, Timestamp)> {
        let alarms = self.lanes.iter().flat_map(|lane| lane.alarms.take());
        self.inputs.iter().filter_map(CauseSlot::take).chain(alarms)
    }

    /// Whether every lane has the stop and nothing left to do for it.
    pub(super) fn is_stopped(&self) -> bool {
        self.lanes.iter().all(LaneSlot::is_stopped)
    }

    /// Notes a sign of life. The latch looks at most of them only when a limit is over.
    pub(super) fn beat(&self, thread: Watched, at: Timestamp) {
        if self.life(thread).map(|slot| slot.beat(at)) == Some(News::Some) {
            self.latch.wake();
        }
    }

    /// Takes what is known of `thread`. Without a command station nobody is watched, because there
    /// is nothing to stop, and neither is a thread that has ended in good order.
    pub(super) fn take_life(&self, thread: Watched) -> Option<Life> {
        let is_watched = !self.lanes.is_empty() && !self.is_watch_over.load(Ordering::SeqCst);
        let slot = self.life(thread).filter(|_| is_watched);
        slot?.take()
    }

    /// Lets the watched threads be silent from now on.
    pub(super) fn end_watch(&self) {
        self.is_watch_over.store(true, Ordering::SeqCst);
    }

    fn life(&self, thread: Watched) -> Option<&LifeSlot> {
        self.lives.iter().find(|slot| slot.thread() == thread)
    }

    /// Lets the timer wake the latch at `at`.
    pub(super) fn set_alarm(&self, at: Option<Timestamp>) {
        if self.alarm.replace(at) != at {
            self.timer.wake();
        }
    }

    pub(super) fn alarm(&self) -> Option<Timestamp> {
        self.alarm.get()
    }

    pub(super) fn release(&self, number: StopNumber) {
        self.release.store(number.get().get(), Ordering::SeqCst);
        self.latch.wake();
    }

    pub(super) fn take_release(&self) -> Option<StopNumber> {
        let number = self.release.swap(0, Ordering::SeqCst);
        NonZeroU64::new(number).map(StopNumber::new)
    }

    /// Lets the path end once no lane has anything left to do.
    pub(super) fn begin_end(&self) {
        self.is_ending.store(true, Ordering::SeqCst);
        self.latch.wake();
    }

    pub(super) fn is_ending(&self) -> bool {
        self.is_ending.load(Ordering::SeqCst)
    }

    /// Ends every thread of the path at once.
    pub(super) fn end(&self) {
        self.is_ended.store(true, Ordering::SeqCst);
        self.latch.wake();
        self.timer.wake();
        for lane in &self.lanes {
            lane.thread.wake();
        }
    }

    pub(super) fn is_ended(&self) -> bool {
        self.is_ended.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn at(seconds: u64) -> Timestamp {
        Timestamp::from_start(Duration::from_secs(seconds))
    }

    #[test]
    fn every_input_keeps_its_first_trigger() {
        let slots = Slots::new(Arc::default(), Arc::default(), []);
        slots.trigger(StopInput::Shortcut, at(0));
        slots.trigger(StopInput::Shortcut, at(2));
        slots.trigger(StopInput::Control, at(3));
        let input = |input| StopCause::Input(input);
        let expected = [
            (input(StopInput::Control), at(3)),
            (input(StopInput::Shortcut), at(0)),
        ];
        assert_eq!(slots.take_triggers().collect::<Vec<_>>(), expected);
        assert_eq!(slots.take_triggers().count(), 0);
    }

    #[test]
    fn a_trigger_ends_free_operation_before_the_latch_sees_it() {
        let slots = Slots::new(Arc::default(), Arc::default(), []);
        let asked = slots.turns.now();
        slots.trigger(StopInput::Control, at(1));
        assert_ne!(slots.turns.now(), asked);
        assert!(!slots.turns.now().is_free());
    }
}
