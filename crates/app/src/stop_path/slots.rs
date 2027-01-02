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
    /// How often someone has asked for a stop.
    requests: AtomicU64,
    /// How many of these requests the latch has handed on to the lanes.
    handed_on: AtomicU64,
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
            requests: AtomicU64::new(0),
            handed_on: AtomicU64::new(0),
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

    /// Asks for a stop, and returns the number of this request.
    pub(super) fn trigger(&self, input: StopInput, at: Timestamp) -> u64 {
        let cause = StopCause::Input(input);
        if let Some(slot) = self.inputs.iter().find(|slot| slot.cause() == cause) {
            slot.trigger(&self.turns, at);
        }
        // It is counted last, so that whoever knows the number finds the trigger too.
        let request = self.requests.fetch_add(1, Ordering::SeqCst) + 1;
        self.latch.wake();
        request
    }

    /// How many requests there have been. Their triggers wait to be taken, or have been.
    pub(super) fn requests(&self) -> u64 {
        self.requests.load(Ordering::SeqCst)
    }

    /// Notes that the lanes have the stop that answers the first `requests`.
    pub(super) fn hand_on(&self, requests: u64) {
        self.handed_on.store(requests, Ordering::SeqCst);
    }

    /// Takes every trigger that waits, those of the user first.
    pub(super) fn take_triggers(&self) -> impl Iterator<Item = (StopCause, Timestamp)> {
        let alarms = self.lanes.iter().flat_map(|lane| lane.alarms.take());
        self.inputs.iter().filter_map(CauseSlot::take).chain(alarms)
    }

    /// Whether every lane has the stop that answers `request` and nothing left to do for it.
    pub(super) fn is_stopped(&self, request: u64) -> bool {
        let is_handed_on = self.handed_on.load(Ordering::SeqCst) >= request;
        is_handed_on && self.lanes.iter().all(LaneSlot::is_stopped)
    }

    /// Notes a sign of life. The latch looks at most of them only when a limit is over.
    ///
    /// One that comes too late ends free operation at once, so that a thread that was held up or
    /// asleep commands nothing before the latch has seen it.
    pub(super) fn beat(&self, thread: Watched, at: Timestamp) {
        match self.life(thread).map_or(News::None, |slot| slot.beat(at)) {
            News::None => return,
            News::Late if self.is_watched() => self.turns.begin_stop(),
            News::Begun | News::Late => {}
        }
        self.latch.wake();
    }

    fn is_watched(&self) -> bool {
        !self.lanes.is_empty() && !self.is_watch_over.load(Ordering::SeqCst)
    }

    /// Takes what is known of `thread`. Without a command station nobody is watched, because there
    /// is nothing to stop, and neither is a thread that has ended in good order.
    pub(super) fn take_life(&self, thread: Watched) -> Option<Life> {
        let slot = self.life(thread).filter(|_| self.is_watched());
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

    use spwk_hal::api::ConnectionId;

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
    fn a_late_sign_of_life_ends_free_operation_only_while_a_command_station_is_connected() {
        let alarms = || AlarmSlots::new(ConnectionId::new(1), Arc::default(), Arc::default());
        for (lanes, is_free) in [
            (vec![], true),
            (vec![(ConnectionWatchdog::None, Arc::new(alarms()))], false),
        ] {
            let slots = Slots::new(Arc::default(), Arc::default(), lanes);
            slots.beat(Watched::Runtime, at(0));
            assert!(slots.turns.now().is_free());
            slots.beat(Watched::Runtime, at(60));
            assert_eq!(slots.turns.now().is_free(), is_free);
        }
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
