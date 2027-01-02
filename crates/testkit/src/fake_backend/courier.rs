// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The threads that tell the sinks what a command station in memory says.
//!
//! As in a real backend, the alarms have a thread of their own, which also notices when the
//! command station falls silent. So a sink that does not return holds up neither the alarms nor
//! the priority lane.
//!
//! The command station itself has a thread too. It is a device of its own, so what arrives there
//! does not wait for a processor of a busy computer. No code of the program runs on that thread.

use std::sync::Arc;
use std::sync::Weak;
use std::sync::atomic::AtomicUsize;
use std::thread;
use std::thread::Thread;
use std::time::Duration;

use spwk_hal::api::AlarmSink;
use spwk_hal::api::EventSink;
use spwk_hal::api::Message;
use spwk_hal::api::MessageSink;
use spwk_hal::api::Sinks;
use thread_priority::ThreadPriority;

use crate::fake_backend::fake_station::FakeStation;
use crate::fake_backend::fake_station::WeakStation;
use crate::fake_backend::post::News;
use crate::fake_backend::post::Post;

/// How often the command station is asked for a sign of life.
const POLL: Duration = Duration::from_millis(5);

/// Starts the thread of `station` and both its couriers. They end with it, or with the connection
/// that keeps `under_way`, in which the couriers count what they are delivering.
pub(super) fn start(
    station: &FakeStation,
    under_way: &Arc<AtomicUsize>,
    sinks: Sinks,
) -> Vec<Thread> {
    let Sinks {
        events,
        alarms,
        messages,
    } = sinks;
    let round = Round {
        station: station.downgrade(),
        under_way: Arc::downgrade(under_way),
    };
    let (news, intake) = (round.clone(), round.clone());
    let threads = [
        thread::spawn(move || round.carry_alarms(alarms.as_ref())),
        thread::spawn(move || news.carry_news(events.as_ref(), messages.as_ref())),
        thread::spawn(move || intake.take_in()),
    ];
    threads.iter().map(|one| one.thread().clone()).collect()
}

/// What a thread serves, without keeping it alive.
#[derive(Clone, Debug)]
struct Round {
    station: WeakStation,
    under_way: Weak<AtomicUsize>,
}

impl Round {
    fn connection(&self) -> Option<(FakeStation, Arc<AtomicUsize>)> {
        Some((self.station.upgrade()?, self.under_way.upgrade()?))
    }

    /// Takes in what the priority lane writes, ahead of other work where the platform allows it.
    fn take_in(&self) {
        let _is_raised = thread_priority::set_current_thread_priority(ThreadPriority::Max).is_ok();
        while let Some((station, under_way)) = self.connection() {
            drop(station.lock());
            drop((station, under_way));
            thread::park_timeout(POLL);
        }
    }

    fn carry_alarms(&self, sink: &dyn AlarmSink) {
        while let Some((station, under_way)) = self.connection() {
            station.lock().poll();
            station.deliver(&under_way, Post::take_alarms, |alarm| sink.raise(alarm));
            station.lock().open();
            drop((station, under_way));
            thread::park_timeout(POLL);
        }
    }

    fn carry_news(&self, events: &dyn EventSink, messages: &dyn MessageSink) {
        while let Some((station, under_way)) = self.connection() {
            station.deliver(&under_way, Post::take_news, |news| match news {
                News::Event(event) => events.report(event),
                News::Message(at, direction, text) => messages.note(Message {
                    at,
                    direction,
                    text: format_args!("{text}"),
                }),
            });
            drop((station, under_way));
            thread::park_timeout(POLL);
        }
    }
}
