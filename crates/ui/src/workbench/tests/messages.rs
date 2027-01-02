// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;
use std::sync::Mutex;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::Message;
use spwk_hal::api::MessageSink;
use spwk_ports_platform::api::FileLocation;

use crate::message_desk::MessageDesk;
use crate::message_desk::MonitorEntry;
use crate::message_desk::NotedMessage;
use crate::message_desk::Watching;
use crate::record_store::MessageRecord;
use crate::record_store::RecordProblem;
use crate::record_store::RecordStore;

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

/// Keeps the records that the window saves.
#[derive(Clone, Debug)]
pub(super) struct Records(Arc<Mutex<KeptRecords>>);

#[derive(Debug)]
struct KeptRecords {
    saved: Vec<(FileLocation, MessageRecord)>,
    /// What becomes of the next record.
    outcome: Result<(), RecordProblem>,
    is_told: bool,
}

impl Default for Records {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(KeptRecords {
            saved: Vec::new(),
            outcome: Ok(()),
            is_told: true,
        })))
    }
}

impl Records {
    pub(super) fn saved(&self) -> Vec<(FileLocation, MessageRecord)> {
        self.0.lock().unwrap().saved.clone()
    }

    pub(super) fn fail(&self, problem: RecordProblem) {
        self.0.lock().unwrap().outcome = Err(problem);
    }
}

impl RecordStore for Records {
    fn save(&mut self, file: FileLocation, record: MessageRecord) {
        let mut kept = self.0.lock().unwrap();
        kept.saved.push((file, record));
        kept.is_told = false;
    }

    fn saved(&mut self) -> Option<Result<(), RecordProblem>> {
        let mut kept = self.0.lock().unwrap();
        let is_told = std::mem::replace(&mut kept.is_told, true);
        (!is_told).then_some(kept.outcome)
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
