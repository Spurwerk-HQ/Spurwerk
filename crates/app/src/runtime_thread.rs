// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread of the operation runtime, and the window's end of its channels (04 §5.4).

use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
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
use crate::stop_path::Heart;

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
    Request(Request),
    Event(ConnectionId, Event),
}

/// What the runtime has to learn also when its inbox is full.
#[derive(Debug, Default)]
struct Flags {
    has_lost_events: AtomicBool,
    is_ended: AtomicBool,
    /// Whether the runtime waits and knows that no track has power. While it works, a command that
    /// switches the power on may be under way, also when it hangs.
    is_layout_off: AtomicBool,
}

/// The way into the runtime, which exists before the runtime does.
#[derive(Debug)]
pub(crate) struct RuntimeInbox {
    messages: SyncSender<Message>,
    waiting: Receiver<Message>,
    flags: Arc<Flags>,
}

/// Whether trains may go on without the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayoutState {
    /// No track has power.
    Off,
    /// Some track has power or may have it.
    MayRunOn,
}

/// Tells how the runtime last saw the layout, without waiting for it.
#[derive(Clone, Debug)]
pub(crate) struct LayoutWatch(Arc<Flags>);

/// The window's end; the thread ends once it is dropped.
#[derive(Debug)]
pub(crate) struct RuntimeThread {
    inbox: SyncSender<Message>,
    flags: Arc<Flags>,
    snapshot: Latest<Snapshot>,
}

impl RuntimeInbox {
    pub(crate) fn new() -> Self {
        let (messages, waiting) = mpsc::sync_channel(INBOX_SIZE);
        Self {
            messages,
            waiting,
            flags: Arc::new(Flags::default()),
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
        } = inbox;
        let (publisher, snapshot) = latest_value(Snapshot::default());
        let (ended, end) = mpsc::channel();
        let seen = Arc::clone(&flags);
        thread::Builder::new()
            .name("runtime".to_owned())
            .spawn_scoped(scope, move || {
                let life = Life {
                    pause: (!connections.is_empty()).then_some(LIFE_PAUSE),
                    heart,
                };
                let mut runtime = Runtime::new(connections, clock.now());
                run(&mut runtime, (&clock, &life), &waiting, &seen, publisher);
                // Nobody listens when the program could not start as a whole.
                let _received = ended.send(LayoutState::of(&runtime.snapshot()));
            })?;
        let thread = Self {
            inbox: messages,
            flags,
            snapshot,
        };
        Ok((thread, end))
    }

    pub(crate) fn layout(&self) -> LayoutWatch {
        LayoutWatch(Arc::clone(&self.flags))
    }
}

impl LayoutState {
    fn of(snapshot: &Snapshot) -> Self {
        if snapshot.may_run_on() {
            Self::MayRunOn
        } else {
            Self::Off
        }
    }
}

impl LayoutWatch {
    /// The layout may run on until the runtime knows better.
    pub(crate) fn state(&self) -> LayoutState {
        if self.0.is_layout_off.load(Ordering::SeqCst) {
            LayoutState::Off
        } else {
            LayoutState::MayRunOn
        }
    }
}

impl OperationDesk for RuntimeThread {
    fn snapshot(&mut self) -> &Snapshot {
        self.snapshot.get()
    }

    fn ask(&mut self, request: Request) -> Result<(), OperationBusy> {
        let sent = self.inbox.try_send(Message::Work(Work::Request(request)));
        sent.map_err(|_unsent| OperationBusy)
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
        if self.messages.try_send(message).is_err() {
            self.flags.has_lost_events.store(true, Ordering::SeqCst);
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
    while !flags.is_ended.load(Ordering::SeqCst) {
        life.heart.beat();
        let snapshot = runtime.snapshot();
        let is_off = LayoutState::of(&snapshot) == LayoutState::Off;
        flags.is_layout_off.store(is_off, Ordering::SeqCst);
        let offer = publisher.offer(&snapshot);
        let deadline = runtime.deadline().map(|end| end.since(clock.now()));
        let wait = offer.into_iter().chain(deadline).chain(life.pause).min();
        let work = match waiting.recv_timeout(wait.unwrap_or(Duration::MAX)) {
            Ok(Message::Work(work)) => Some(work),
            Err(RecvTimeoutError::Timeout) => None,
            Ok(Message::End) | Err(RecvTimeoutError::Disconnected) => return,
        };
        flags.is_layout_off.store(false, Ordering::SeqCst);
        match work {
            Some(Work::Request(request)) => runtime.request(request, clock.now()),
            Some(Work::Event(connection, event)) => runtime.hear(connection, event),
            None => {}
        }
        if flags.has_lost_events.swap(false, Ordering::SeqCst) {
            runtime.recover(clock.now());
        }
        runtime.pass_time(clock.now());
    }
}

#[cfg(test)]
mod tests;
