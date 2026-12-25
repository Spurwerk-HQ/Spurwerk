// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The atomic slots through which the threads of the emergency stop hand things to each other.

use std::num::NonZeroU64;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::thread;
use std::thread::Thread;
use std::time::Duration;

use spwk_emergency_stop::api::LaneProgress;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;
use spwk_shared_kernel::api::Timestamp;

/// The bits of a report that hold the progress; the rest holds the number of the stop.
const PROGRESS_BITS: u32 = 2;

/// Every progress; its place is its code in a report.
const PROGRESSES: [LaneProgress; 1 << PROGRESS_BITS] = [
    LaneProgress::Sending,
    LaneProgress::Sent,
    LaneProgress::Confirmed,
    LaneProgress::Lost,
];

/// Every way into the path.
#[derive(Debug)]
pub(super) struct Slots {
    pub(super) latch: Waker,
    inputs: [InputSlot; StopInput::ALL.len()],
    /// The number of the stop that the user releases, or 0.
    release: AtomicU64,
    /// When each thread gave its last sign of life, in the order of [`Watched::ALL`].
    alive_at: [TimeSlot; Watched::ALL.len()],
    pub(super) timer: Waker,
    /// When the timer wakes the latch.
    alarm: TimeSlot,
    pub(super) lanes: Vec<LaneSlot>,
    is_ended: AtomicBool,
}

/// The channel of one input, which holds its first trigger until the latch takes it.
#[derive(Debug)]
struct InputSlot {
    input: StopInput,
    triggered_at: TimeSlot,
}

/// A moment, or none: the nanoseconds since the start of the clock, and one, or 0 without one.
#[derive(Debug, Default)]
struct TimeSlot(AtomicU64);

/// What the latch and one lane tell each other.
#[derive(Debug)]
pub(super) struct LaneSlot {
    pub(super) id: ConnectionId,
    pub(super) thread: Waker,
    /// The number of the stop to write, or 0.
    wanted: AtomicU64,
    /// The number of the stop that the lane has and its progress, or 0.
    report: AtomicU64,
    /// Whether the latch has to give signs of life through this lane.
    needs_heartbeat: bool,
    /// Whether the lane has to write one.
    has_heartbeat: AtomicBool,
}

/// Wakes a thread that registered itself.
#[derive(Debug, Default)]
pub(super) struct Waker(OnceLock<Thread>);

impl Waker {
    /// Makes this the thread that is woken. It looks at its slots before it first waits.
    pub(super) fn register(&self) {
        // Every thread registers once, at its start.
        let _is_first = self.0.set(thread::current()).is_ok();
    }

    pub(super) fn wake(&self) {
        if let Some(thread) = self.0.get() {
            thread.unpark();
        }
    }
}

impl TimeSlot {
    fn encode(at: Timestamp) -> u64 {
        let nanoseconds = at.since(Timestamp::default()).as_nanos();
        let code = u64::try_from(nanoseconds).unwrap_or(u64::MAX);
        code.saturating_add(1)
    }

    fn decode(code: u64) -> Option<Timestamp> {
        let since = Duration::from_nanos(code.checked_sub(1)?);
        Some(Timestamp::from_start(since))
    }

    /// Keeps `at` unless a moment is there already.
    fn fill(&self, at: Timestamp) {
        let (order, code) = (Ordering::SeqCst, Self::encode(at));
        let _is_first = self.0.compare_exchange(0, code, order, order).is_ok();
    }

    /// Returns what was there before.
    fn replace(&self, at: Option<Timestamp>) -> Option<Timestamp> {
        Self::decode(self.0.swap(at.map_or(0, Self::encode), Ordering::SeqCst))
    }

    fn get(&self) -> Option<Timestamp> {
        Self::decode(self.0.load(Ordering::SeqCst))
    }
}

impl Slots {
    pub(super) fn new(lanes: impl IntoIterator<Item = (ConnectionId, ConnectionWatchdog)>) -> Self {
        let lane = |(id, watchdog)| LaneSlot {
            id,
            thread: Waker::default(),
            wanted: AtomicU64::new(0),
            report: AtomicU64::new(0),
            needs_heartbeat: watchdog == ConnectionWatchdog::WithHeartbeat,
            has_heartbeat: AtomicBool::new(false),
        };
        Self {
            latch: Waker::default(),
            inputs: StopInput::ALL.map(|input| InputSlot {
                input,
                triggered_at: TimeSlot::default(),
            }),
            release: AtomicU64::new(0),
            alive_at: Watched::ALL.map(|_| TimeSlot::default()),
            timer: Waker::default(),
            alarm: TimeSlot::default(),
            lanes: lanes.into_iter().map(lane).collect(),
            is_ended: AtomicBool::new(false),
        }
    }

    pub(super) fn trigger(&self, input: StopInput, at: Timestamp) {
        if let Some(slot) = self.inputs.iter().find(|slot| slot.input == input) {
            slot.triggered_at.fill(at);
        }
        self.latch.wake();
    }

    /// Takes every trigger that waits.
    pub(super) fn take_triggers(&self) -> impl Iterator<Item = (StopInput, Timestamp)> {
        self.inputs.iter().filter_map(|slot| {
            let at = slot.triggered_at.replace(None)?;
            Some((slot.input, at))
        })
    }

    /// Notes a sign of life. Only the first wakes the latch, which looks at the others when a limit
    /// is over.
    pub(super) fn beat(&self, thread: Watched, at: Timestamp) {
        let slot = self.alive_at(thread);
        if slot.is_some_and(|slot| slot.replace(Some(at)).is_none()) {
            self.latch.wake();
        }
    }

    /// When `thread` gave its last sign of life. Without a command station nobody is watched,
    /// because there is nothing to stop.
    pub(super) fn heard(&self, thread: Watched) -> Option<Timestamp> {
        let slot = self.alive_at(thread).filter(|_| !self.lanes.is_empty());
        slot?.get()
    }

    fn alive_at(&self, thread: Watched) -> Option<&TimeSlot> {
        let mut slots = Watched::ALL.iter().zip(&self.alive_at);
        slots.find_map(|(one, slot)| (*one == thread).then_some(slot))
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
        number(self.release.swap(0, Ordering::SeqCst))
    }

    /// Ends every thread of the path.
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

impl LaneSlot {
    /// Hands the stop, or its end, to the lane.
    pub(super) fn hand(&self, stop: Option<StopNumber>) {
        let code = stop.map_or(0, |number| number.get().get());
        if self.wanted.swap(code, Ordering::SeqCst) != code {
            self.thread.wake();
        }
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

    pub(super) fn wanted(&self) -> Option<StopNumber> {
        number(self.wanted.load(Ordering::SeqCst))
    }

    /// Returns whether this is news.
    pub(super) fn report(&self, report: Option<(StopNumber, LaneProgress)>) -> bool {
        let code = report.map_or(0, |(number, progress)| {
            let progress = (0..).zip(PROGRESSES).find(|(_, one)| *one == progress);
            let progress = progress.map_or(0, |(code, _)| code);
            (number.get().get() << PROGRESS_BITS) | progress
        });
        self.report.swap(code, Ordering::SeqCst) != code
    }

    pub(super) fn reported(&self) -> Option<(StopNumber, LaneProgress)> {
        let code = self.report.load(Ordering::SeqCst);
        let number = number(code >> PROGRESS_BITS)?;
        let place = code & ((1 << PROGRESS_BITS) - 1);
        let mut progresses = (0_u64..).zip(PROGRESSES);
        let (_, progress) = progresses.find(|(code, _)| *code == place)?;
        Some((number, progress))
    }
}

fn number(code: u64) -> Option<StopNumber> {
    NonZeroU64::new(code).map(StopNumber::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: ConnectionId = ConnectionId::new(7);

    #[test]
    fn a_report_keeps_its_stop_and_its_progress() {
        let slots = Slots::new([(ID, ConnectionWatchdog::None)]);
        let slot = slots.lanes.first().unwrap();
        assert_eq!(slot.reported(), None);
        for progress in PROGRESSES {
            let report = Some((StopNumber::FIRST.next(), progress));
            assert!(slot.report(report));
            assert!(!slot.report(report));
            assert_eq!(slot.reported(), report);
        }
    }

    #[test]
    fn every_input_keeps_its_first_trigger() {
        let slots = Slots::new([]);
        let at = |seconds| Timestamp::from_start(Duration::from_secs(seconds));
        slots.trigger(StopInput::Shortcut, at(0));
        slots.trigger(StopInput::Shortcut, at(2));
        slots.trigger(StopInput::Control, at(3));
        let expected = [(StopInput::Control, at(3)), (StopInput::Shortcut, at(0))];
        assert_eq!(slots.take_triggers().collect::<Vec<_>>(), expected);
        assert_eq!(slots.take_triggers().count(), 0);
    }
}
