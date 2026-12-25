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
use std::sync::mpsc::TrySendError;
use std::thread;
use std::thread::Scope;
use std::time::Duration;

use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_runtime::api::Connection;
use spwk_runtime::api::ConnectionId;
use spwk_runtime::api::Request;
use spwk_runtime::api::Runtime;
use spwk_runtime::api::Snapshot;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::OperationBusy;
use spwk_ui::api::OperationDesk;

/// How many requests and events can wait for the runtime.
const INBOX_SIZE: usize = 1024;

/// How soon a snapshot is offered again after the window has not taken the one before.
const OFFER_PAUSE: Duration = Duration::from_millis(20);

/// Gives a connection the way for its events.
pub(crate) type EventSinks<'a> = &'a dyn Fn(ConnectionId) -> Box<dyn EventSink>;

#[derive(Debug)]
enum Message {
    Request(Request),
    Event(ConnectionId, Event),
    End,
}

/// What the runtime has to learn also when its inbox is full.
#[derive(Debug, Default)]
struct Flags {
    has_lost_events: AtomicBool,
    is_ended: AtomicBool,
}

/// The window's end; the thread ends once it is dropped.
#[derive(Debug)]
pub(crate) struct RuntimeThread {
    inbox: SyncSender<Message>,
    flags: Arc<Flags>,
    published: Receiver<Snapshot>,
    snapshot: Snapshot,
}

impl RuntimeThread {
    /// Starts the runtime with the backends that `connect` makes.
    pub(crate) fn start<'scope>(
        scope: &'scope Scope<'scope, '_>,
        clock: impl Clock + 'scope,
        connect: impl FnOnce(EventSinks<'_>) -> Vec<Connection>,
    ) -> io::Result<Self> {
        let (inbox, waiting) = mpsc::sync_channel(INBOX_SIZE);
        let (window, published) = mpsc::sync_channel(1);
        let flags = Arc::new(Flags::default());
        let connections = connect(&|connection| {
            Box::new(Inbox {
                connection,
                messages: inbox.clone(),
                flags: Arc::clone(&flags),
            })
        });
        let seen = Arc::clone(&flags);
        thread::Builder::new()
            .name("runtime".to_owned())
            .spawn_scoped(scope, move || {
                let runtime = Runtime::new(connections, clock.now());
                run(runtime, &clock, &waiting, &seen, Publisher::new(window));
            })?;
        Ok(Self {
            inbox,
            flags,
            published,
            snapshot: Snapshot::default(),
        })
    }
}

impl OperationDesk for RuntimeThread {
    fn snapshot(&mut self) -> &Snapshot {
        if let Some(newest) = self.published.try_iter().last() {
            self.snapshot = newest;
        }
        &self.snapshot
    }

    fn ask(&mut self, request: Request) -> Result<(), OperationBusy> {
        let sent = self.inbox.try_send(Message::Request(request));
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
struct Inbox {
    connection: ConnectionId,
    messages: SyncSender<Message>,
    flags: Arc<Flags>,
}

impl EventSink for Inbox {
    fn report(&self, event: Event) {
        let message = Message::Event(self.connection, event);
        if self.messages.try_send(message).is_err() {
            self.flags.has_lost_events.store(true, Ordering::SeqCst);
        }
    }
}

/// Offers the newest snapshot to the window without waiting for it.
#[derive(Debug)]
struct Publisher {
    window: SyncSender<Snapshot>,
    newest: Option<Snapshot>,
    is_offered: bool,
}

impl Publisher {
    const fn new(window: SyncSender<Snapshot>) -> Self {
        Self {
            window,
            newest: None,
            is_offered: false,
        }
    }

    /// Returns how soon it has to be offered again, if the window has not taken the last one.
    fn offer(&mut self, snapshot: Snapshot) -> Option<Duration> {
        if self.newest.as_ref() != Some(&snapshot) {
            self.newest = Some(snapshot);
            self.is_offered = false;
        }
        if self.is_offered {
            return None;
        }
        let newest = self.newest.clone()?;
        match self.window.try_send(newest) {
            Err(TrySendError::Full(_)) => Some(OFFER_PAUSE),
            Ok(()) | Err(TrySendError::Disconnected(_)) => {
                self.is_offered = true;
                None
            }
        }
    }
}

/// Handles messages in their order and the time between them.
fn run(
    mut runtime: Runtime,
    clock: &impl Clock,
    waiting: &Receiver<Message>,
    flags: &Flags,
    mut publisher: Publisher,
) {
    while !flags.is_ended.load(Ordering::SeqCst) {
        let offer = publisher.offer(runtime.snapshot());
        let deadline = runtime.deadline().map(|end| end.since(clock.now()));
        let wait = offer.into_iter().chain(deadline).min();
        match waiting.recv_timeout(wait.unwrap_or(Duration::MAX)) {
            Ok(Message::Request(request)) => runtime.request(request, clock.now()),
            Ok(Message::Event(connection, event)) => runtime.hear(connection, event),
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Message::End) | Err(RecvTimeoutError::Disconnected) => return,
        }
        if flags.has_lost_events.swap(false, Ordering::SeqCst) {
            runtime.recover();
        }
        runtime.pass_time(clock.now());
    }
}

#[cfg(test)]
mod tests;
