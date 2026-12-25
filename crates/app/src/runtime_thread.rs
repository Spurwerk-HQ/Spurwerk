// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread of the operation runtime, and the window's end of its channels (04 §5.4).

use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::SyncSender;
use std::thread;
use std::thread::Scope;
use std::time::Duration;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::Turn;
use spwk_hal::api::Turns;
use spwk_runtime::api::Connection;
use spwk_runtime::api::Request;
use spwk_runtime::api::Runtime;
use spwk_runtime::api::Snapshot;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::OperationBusy;
use spwk_ui::api::OperationDesk;

use crate::latest_value::Latest;
use crate::latest_value::Publisher;
use crate::latest_value::latest_value;
use crate::runtime_thread::layout_watch::Knowledge;
pub(crate) use crate::runtime_thread::layout_watch::LayoutState;
use crate::stop_path::Heart;

mod layout_watch;

/// How many requests and events can wait for the runtime.
const INBOX_SIZE: usize = 1024;

/// How long the runtime waits at most before it gives a sign of life, while it has a command
/// station: often enough that one late sign does not reach the limit of its watchdog.
const LIFE_PAUSE: Duration = Duration::from_millis(250);

#[derive(Debug)]
enum Message {
    Work(Work),
    End,
}

/// What the runtime has to handle.
#[derive(Debug)]
enum Work {
    /// What the user asked for in a turn.
    Request(Request, Turn),
    Event(ConnectionId, Event),
}

/// What the runtime has to learn also when its inbox is full.
#[derive(Debug, Default)]
struct Flags {
    /// How many events were lost that the runtime has not made up for.
    lost_events: AtomicU64,
    is_ended: AtomicBool,
    layout: Knowledge,
}

/// The way into the runtime, which exists before the runtime does.
#[derive(Debug)]
pub(crate) struct RuntimeInbox {
    messages: SyncSender<Message>,
    waiting: Receiver<Message>,
    flags: Arc<Flags>,
    turns: Arc<Turns>,
}

/// Tells how the runtime last saw the layout, without waiting for it.
#[derive(Clone, Debug)]
pub(crate) struct LayoutWatch(Arc<Flags>);

/// The window's end; the thread ends once it is dropped.
#[derive(Debug)]
pub(crate) struct RuntimeThread {
    inbox: SyncSender<Message>,
    flags: Arc<Flags>,
    turns: Arc<Turns>,
    snapshot: Latest<Snapshot>,
}

impl RuntimeInbox {
    /// The way into a runtime that follows `turns`.
    pub(crate) fn new(turns: Arc<Turns>) -> Self {
        let (messages, waiting) = mpsc::sync_channel(INBOX_SIZE);
        Self {
            messages,
            waiting,
            flags: Arc::default(),
            turns,
        }
    }

    /// The way for the events of `connection`.
    pub(crate) fn sink(&self, connection: ConnectionId) -> Box<dyn EventSink> {
        Box::new(ConnectionSink {
            connection,
            messages: self.messages.clone(),
            flags: Arc::clone(&self.flags),
        })
    }
}

impl RuntimeThread {
    /// Starts the runtime with `connections`, which report into `inbox`; the second result tells how
    /// it ends.
    pub(crate) fn start<'scope, C: Clock + 'scope>(
        scope: &'scope Scope<'scope, '_>,
        (clock, heart): (C, Heart<C>),
        inbox: RuntimeInbox,
        connections: Vec<Connection>,
    ) -> io::Result<(Self, Receiver<LayoutState>)> {
        let RuntimeInbox {
            messages,
            waiting,
            flags,
            turns,
        } = inbox;
        let (publisher, snapshot) = latest_value(Snapshot::default());
        let (ended, end) = mpsc::channel();
        let seen = Arc::clone(&flags);
        let followed = Arc::clone(&turns);
        thread::Builder::new()
            .name("runtime".to_owned())
            .spawn_scoped(scope, move || {
                let life = Life {
                    pause: (!connections.is_empty()).then_some(LIFE_PAUSE),
                    heart,
                };
                let mut runtime = Runtime::new(connections, followed, clock.now());
                run(&mut runtime, (&clock, &life), &waiting, &seen, publisher);
                // Nobody listens when the program could not start as a whole.
                let _received = ended.send(LayoutState::of(&runtime.snapshot()));
            })?;
        let thread = Self {
            inbox: messages,
            flags,
            turns,
            snapshot,
        };
        Ok((thread, end))
    }

    pub(crate) fn layout(&self) -> LayoutWatch {
        LayoutWatch(Arc::clone(&self.flags))
    }
}

impl LayoutWatch {
    /// The layout may run on until the runtime knows better.
    pub(crate) fn state(&self) -> LayoutState {
        self.0.layout.state()
    }
}

impl OperationDesk for RuntimeThread {
    fn snapshot(&mut self) -> &Snapshot {
        self.snapshot.get()
    }

    fn may_run_on(&self) -> bool {
        self.layout().state() == LayoutState::MayRunOn
    }

    fn ask(&mut self, request: Request) -> Result<(), OperationBusy> {
        // Whatever happens until the runtime gets to it belongs to a later turn.
        let work = Work::Request(request, self.turns.now());
        self.flags.layout.receive();
        self.inbox.try_send(Message::Work(work)).map_err(|_unsent| {
            self.flags.layout.withdraw();
            OperationBusy
        })
    }
}

impl Drop for RuntimeThread {
    fn drop(&mut self) {
        self.flags.is_ended.store(true, Ordering::SeqCst);
        // A full inbox means that the thread is awake and sees the flag.
        let _received = self.inbox.try_send(Message::End);
    }
}

/// The way of a backend's events into the runtime.
#[derive(Debug)]
struct ConnectionSink {
    connection: ConnectionId,
    messages: SyncSender<Message>,
    flags: Arc<Flags>,
}

impl EventSink for ConnectionSink {
    fn report(&self, event: Event) {
        let message = Message::Work(Work::Event(self.connection, event));
        self.flags.layout.receive();
        if self.messages.try_send(message).is_err() {
            self.flags.lost_events.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// The signs of life of the thread.
#[derive(Debug)]
struct Life<C> {
    heart: Heart<C>,
    /// How long the thread may wait between two of them.
    pause: Option<Duration>,
}

/// Handles messages in their order and the time between them.
fn run<C: Clock>(
    runtime: &mut Runtime,
    (clock, life): (&C, &Life<C>),
    waiting: &Receiver<Message>,
    flags: &Flags,
    mut publisher: Publisher<Snapshot>,
) {
    let mut handled = 0;
    while !flags.is_ended.load(Ordering::SeqCst) {
        life.heart.beat();
        let snapshot = runtime.snapshot();
        flags.layout.end_work(LayoutState::of(&snapshot), handled);
        let offer = publisher.offer(&snapshot);
        let deadline = runtime.deadline().map(|end| end.since(clock.now()));
        let wait = offer.into_iter().chain(deadline).chain(life.pause).min();
        let has_lost_events = flags.lost_events.load(Ordering::SeqCst) > 0;
        let wait = if has_lost_events {
            Duration::ZERO
        } else {
            wait.unwrap_or(Duration::MAX)
        };
        let work = match waiting.recv_timeout(wait) {
            Ok(Message::Work(work)) => Some(work),
            Err(RecvTimeoutError::Timeout) => None,
            Ok(Message::End) | Err(RecvTimeoutError::Disconnected) => return,
        };
        // A thread that slept meanwhile, perhaps with the whole computer, commands nothing now.
        life.heart.beat();
        let is_caught_up = work.is_none();
        flags.layout.begin_work();
        handled += u64::from(work.is_some());
        match work {
            Some(Work::Request(request, asked)) => runtime.request(request, asked, clock.now()),
            Some(Work::Event(connection, event)) => runtime.hear(connection, event, clock.now()),
            None => {}
        }
        // The answers need room in the inbox, or they get lost as well.
        let lost = if is_caught_up {
            flags.lost_events.swap(0, Ordering::SeqCst)
        } else {
            0
        };
        if lost > 0 {
            handled += lost;
            runtime.recover(clock.now());
        }
        runtime.pass_time(clock.now());
    }
}

#[cfg(test)]
mod tests;
