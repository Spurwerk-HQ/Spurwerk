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

use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::StopLane;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::StopDesk;
use spwk_ui::api::StopTrigger;

use crate::latest_value::Latest;
use crate::latest_value::latest_value;
use crate::stop_path::slots::Slots;

mod lane_thread;
mod latch_thread;
mod priority;
mod slots;

/// The priority lane of one connection.
#[derive(Debug)]
pub(crate) struct Lane {
    pub(crate) id: ConnectionId,
    /// The name that the user gave the connection.
    pub(crate) name: String,
    pub(crate) writer: Box<dyn StopLane>,
}

/// The window's end; the threads end once it is dropped.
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
    /// Why threads run at normal priority, where the platform allows no more.
    pub(crate) refused: Vec<thread_priority::Error>,
}

/// Triggers the stop from any thread.
#[derive(Debug)]
pub(crate) struct Trigger<C> {
    slots: Arc<Slots>,
    clock: C,
}

impl StopPath {
    /// Starts the latch and one thread per lane; they are ready when this returns.
    pub(crate) fn start<'scope, C: Clock + Clone + 'scope>(
        scope: &'scope Scope<'scope, '_>,
        clock: C,
        lanes: Vec<Lane>,
    ) -> io::Result<StartedPath<C>> {
        let backends = lanes.iter().map(|lane| (lane.id, lane.name.clone()));
        let latch = Latch::new(backends);
        let slots = Arc::new(Slots::new(lanes.iter().map(|lane| lane.id)));
        let (publisher, state) = latest_value(latch.state().clone());
        // The path ends its threads also when one of them cannot start.
        let path = Self {
            slots: Arc::clone(&slots),
            state,
        };
        let (started, ready) = mpsc::channel();

        let latch_slots = Arc::clone(&slots);
        let latch_started = started.clone();
        thread::Builder::new()
            .name("emergency-stop".to_owned())
            .spawn_scoped(scope, move || {
                latch_slots.latch.register();
                report_start(latch_started);
                latch_thread::run(latch, &latch_slots, publisher);
            })?;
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
        let trigger = Trigger { slots, clock };
        Ok(StartedPath {
            path,
            trigger,
            refused,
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

impl Drop for StopPath {
    fn drop(&mut self) {
        self.slots.end();
    }
}

impl<C: Clock> StopTrigger for Trigger<C> {
    fn trigger(&self, input: StopInput) {
        self.slots.trigger(input, self.clock.now());
    }
}

#[cfg(test)]
mod tests;
