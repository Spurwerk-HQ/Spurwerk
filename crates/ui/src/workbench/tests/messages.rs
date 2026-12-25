// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;
use std::sync::Mutex;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::Message;
use spwk_hal::api::MessageSink;

use crate::message_desk::MessageDesk;
use crate::message_desk::MonitorEntry;
use crate::message_desk::NotedMessage;
use crate::message_desk::Watching;

/// The messages of a test, which stay readable while the window holds their desk.
#[derive(Clone, Debug, Default)]
pub(super) struct Messages(Arc<Mutex<Kept>>);

#[derive(Debug, Default)]
struct Kept {
    watching: Watching,
    entries: Vec<MonitorEntry>,
}

#[derive(Debug)]
struct Sink {
    connection: ConnectionId,
    messages: Messages,
}

impl Messages {
    pub(super) fn sink(&self, connection: ConnectionId) -> Box<dyn MessageSink> {
        let messages = self.clone();
        Box::new(Sink {
            connection,
            messages,
        })
    }

    pub(super) fn watching(&self) -> Watching {
        self.0.lock().unwrap().watching
    }

    /// Adds an entry as if a backend had caused it.
    pub(super) fn add(&self, entry: MonitorEntry) {
        self.0.lock().unwrap().entries.push(entry);
    }
}

impl MessageDesk for Messages {
    fn watch(&mut self, watching: Watching) {
        self.0.lock().unwrap().watching = watching;
    }

    fn take(&mut self) -> Vec<MonitorEntry> {
        std::mem::take(&mut self.0.lock().unwrap().entries)
    }
}

impl MessageSink for Sink {
    fn note(&self, message: Message<'_>) {
        if self.messages.watching() == Watching::On {
            self.messages.add(MonitorEntry::Message(NotedMessage {
                connection: self.connection,
                at: message.at,
                direction: message.direction,
                text: message.text.to_string(),
            }));
        }
    }
}
