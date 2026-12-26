// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The threads of the emergency stop and the ways into and out of them (ADR-0011 rules 3 and 4).
//!
//! Nothing here waits for anything outside the path: every way in is an atomic slot of its own,
//! and the state goes out as the latest value.

use std::io;
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::Scope;
use std::time::Duration;

use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::StopLane;
use spwk_hal::api::Turns;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::StopDesk;
use spwk_ui::api::StopTrigger;

use crate::latest_value::Latest;
use crate::latest_value::latest_value;
use crate::stop_path::alarm_slots::AlarmSlots;
use crate::stop_path::slots::Slots;
use crate::stop_path::waker::Waker;

mod alarm_slots;
mod cause_slot;
mod epochs;
mod lane_slot;
mod lane_thread;
mod latch_thread;
mod life_slot;
mod priority;
mod slots;
mod timer_thread;
mod waker;

/// How often someone who waits for a stop looks at it.
const SETTLED_POLL: Duration = Duration::from_millis(5);

/// The priority lane of one connection.
#[derive(Debug)]
pub(crate) struct Lane {
    pub(crate) alarms: Arc<AlarmSlots>,
    /// The name that the user gave the connection.
    pub(crate) name: String,
    /// What the command station offers as a watchdog over the connection.
    pub(crate) watchdog: ConnectionWatchdog,
    pub(crate) writer: Box<dyn StopLane>,
}

/// The ways for the alarms of the backends, which exist before the path does.
#[derive(Debug)]
pub(crate) struct AlarmInbox {
    latch: Arc<Waker>,
    turns: Arc<Turns>,
}

/// The way of a backend's alarms to the latch.
#[derive(Debug)]
struct LatchAlarms(Arc<AlarmSlots>);

/// Ends the threads once it is dropped and every lane has done its duty. Nothing waits for that
/// here.
#[derive(Debug)]
pub(crate) struct PathEnd(Arc<Slots>);

/// Ends the watch over the runtime and the windows once it is dropped.
///
/// Threads that end in good order drop it after they have ended; one that crashes counts as silent.
#[derive(Debug)]
pub(crate) struct WatchEnd(Arc<Slots>);

/// Ends the other threads with the latch, however that ends.
#[derive(Debug)]
struct LatchEnd<'a>(&'a Slots);

/// The window's end.
#[derive(Debug)]
pub(crate) struct StopPath {
    slots: Arc<Slots>,
    state: Latest<LatchState>,
}

/// What starts with the path.
#[derive(Debug)]
pub(crate) struct StartedPath<C> {
    pub(crate) path: StopPath,
    pub(crate) trigger: Trigger<C>,
    pub(crate) hearts: Hearts<C>,
    /// Why threads run at normal priority, where the platform allows no more.
    pub(crate) refused: Vec<thread_priority::Error>,
    pub(crate) watch_end: WatchEnd,
    pub(crate) end: PathEnd,
}

/// The hearts of the threads that are watched.
#[derive(Debug)]
pub(crate) struct Hearts<C> {
    pub(crate) runtime: Heart<C>,
    pub(crate) windows: Heart<C>,
}

/// Gives the signs of life of one thread, which is watched from the first one.
#[derive(Debug)]
pub(crate) struct Heart<C> {
    slots: Arc<Slots>,
    clock: C,
    thread: Watched,
}

/// Triggers the stop from any thread.
#[derive(Clone, Debug)]
pub(crate) struct Trigger<C> {
    slots: Arc<Slots>,
    clock: C,
}

/// What became of a stop that someone waited for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StopOutcome {
    /// Every command station has confirmed it or counts as lost.
    Settled,
    /// The time was up before that.
    Unsettled,
}

impl AlarmInbox {
    /// The ways of a path whose stops are turns of `turns`.
    pub(crate) fn new(turns: Arc<Turns>) -> Self {
        Self {
            latch: Arc::default(),
            turns,
        }
    }

    /// The way for the alarms of `connection`, and their slots for its [`Lane`].
    pub(crate) fn sink(&self, connection: ConnectionId) -> (Box<dyn AlarmSink>, Arc<AlarmSlots>) {
        let (latch, turns) = (Arc::clone(&self.latch), Arc::clone(&self.turns));
        let slots = Arc::new(AlarmSlots::new(connection, latch, turns));
        (Box::new(LatchAlarms(Arc::clone(&slots))), slots)
    }
}

impl StopPath {
    /// Starts the latch and one thread per lane; they are ready when this returns.
    ///
    /// The slots for the alarms of `lanes` come from `inbox`.
    pub(crate) fn start<'scope, C: Clock + Clone + 'scope>(
        scope: &'scope Scope<'scope, '_>,
        clock: C,
        inbox: AlarmInbox,
        lanes: Vec<Lane>,
    ) -> io::Result<StartedPath<C>> {
        let backends = lanes
            .iter()
            .map(|lane| (lane.alarms.connection(), lane.name.clone()));
        let latch = Latch::new(backends);
        let slots = Arc::new(Slots::new(
            inbox.latch,
            inbox.turns,
            lanes
                .iter()
                .map(|lane| (lane.watchdog, Arc::clone(&lane.alarms))),
        ));
        let (publisher, state) = latest_value(latch.state().clone());
        // The path ends its threads also when one of them cannot start.
        let end = PathEnd(Arc::clone(&slots));
        let path = Self {
            slots: Arc::clone(&slots),
            state,
        };
        let (started, ready) = mpsc::channel();

        let latch_slots = Arc::clone(&slots);
        let latch_clock = clock.clone();
        let latch_started = started.clone();
        thread::Builder::new()
            .name("emergency-stop".to_owned())
            .spawn_scoped(scope, move || {
                latch_slots.latch.register();
                report_start(latch_started);
                let _end = LatchEnd(&latch_slots);
                latch_thread::run(latch, &latch_slots, &latch_clock, publisher);
            })?;
        if timer_thread::IS_NEEDED {
            let slots = Arc::clone(&slots);
            let started = started.clone();
            let clock = clock.clone();
            thread::Builder::new()
                .name("latch-timer".to_owned())
                .spawn_scoped(scope, move || {
                    slots.timer.register();
                    report_start(started);
                    timer_thread::run(&slots, &clock);
                })?;
        }
        for (index, lane) in lanes.into_iter().enumerate() {
            let slots = Arc::clone(&slots);
            let started = started.clone();
            let clock = clock.clone();
            thread::Builder::new()
                .name(format!("stop-lane-{index}"))
                .spawn_scoped(scope, move || {
                    let Some(slot) = slots.lanes.get(index) else {
                        return;
                    };
                    slot.thread.register();
                    report_start(started);
                    lane_thread::run(lane.writer, slot, &slots, &clock);
                })?;
        }
        drop(started);
        let refused = ready.iter().filter_map(Result::err).collect();
        let heart = |thread| Heart {
            slots: Arc::clone(&slots),
            clock: clock.clone(),
            thread,
        };
        let hearts = Hearts {
            runtime: heart(Watched::Runtime),
            windows: heart(Watched::Windows),
        };
        let watch_end = WatchEnd(Arc::clone(&slots));
        let trigger = Trigger { slots, clock };
        Ok(StartedPath {
            path,
            trigger,
            hearts,
            refused,
            watch_end,
            end,
        })
    }
}

/// Raises the priority of this thread and tells the start, which waits until every thread has
/// given its end of the channel back.
fn report_start(started: Sender<Result<(), thread_priority::Error>>) {
    // The start is gone when another thread could not start.
    let _received = started.send(priority::raise());
    drop(started);
}

impl StopDesk for StopPath {
    fn state(&mut self) -> &LatchState {
        self.state.get()
    }

    fn release(&mut self, number: StopNumber) {
        self.slots.release(number);
    }
}

impl AlarmSink for LatchAlarms {
    fn raise(&self, alarm: Alarm) {
        self.0.raise(alarm);
    }
}

impl Drop for PathEnd {
    fn drop(&mut self) {
        self.0.begin_end();
    }
}

impl Drop for WatchEnd {
    fn drop(&mut self) {
        self.0.end_watch();
    }
}

impl Drop for LatchEnd<'_> {
    fn drop(&mut self) {
        self.0.end();
    }
}

impl<C: Clock> StopTrigger for Trigger<C> {
    fn trigger(&self, input: StopInput) {
        // Whoever only triggers does not follow what becomes of it.
        let _request = self.slots.trigger(input, self.clock.now());
    }
}

impl<C: Clock> Trigger<C> {
    /// Triggers the stop and waits until it has settled, but no longer than `limit` or the path
    /// itself. A stop that stood there before does not count.
    ///
    /// Only the caller waits; the path does not notice.
    pub(crate) fn trigger_and_wait(&self, input: StopInput, limit: Duration) -> StopOutcome {
        let end = self.clock.now().after(limit);
        let request = self.slots.trigger(input, self.clock.now());
        while !self.slots.is_stopped(request) {
            if self.clock.now() >= end || self.slots.is_ended() {
                return StopOutcome::Unsettled;
            }
            thread::sleep(SETTLED_POLL);
        }
        StopOutcome::Settled
    }
}

impl<C: Clock> Heart<C> {
    pub(crate) fn beat(&self) {
        self.slots.beat(self.thread, self.clock.now());
    }
}

#[cfg(test)]
mod tests;
