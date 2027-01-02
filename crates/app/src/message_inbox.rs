// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way of the messages from the backends to the protocol monitor (04 §5.4).

use std::fmt;
use std::fmt::Write;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::SyncSender;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::Message;
use spwk_hal::api::MessageSink;
use spwk_ui::api::MessageDesk;
use spwk_ui::api::MonitorEntry;
use spwk_ui::api::NotedMessage;
use spwk_ui::api::Watching;

/// How many messages can wait for the window.
const INBOX_SIZE: usize = 4096;

/// How many bytes of a message are kept, because a peer can send any amount.
const TEXT_LIMIT: usize = 4096;

/// Shows that the end of a message is missing.
const CUT_MARK: char = '…';

/// The window's end; a message that finds no room is counted and dropped.
#[derive(Debug)]
pub(crate) struct MessageInbox {
    messages: SyncSender<NotedMessage>,
    waiting: Receiver<NotedMessage>,
    state: Arc<State>,
}

#[derive(Debug, Default)]
struct State {
    is_watched: AtomicBool,
    missed: AtomicU64,
}

#[derive(Debug)]
struct ConnectionMessages {
    connection: ConnectionId,
    messages: SyncSender<NotedMessage>,
    state: Arc<State>,
}

/// A text that takes no more than [`TEXT_LIMIT`] bytes.
#[derive(Default)]
struct LimitedText(String);

impl MessageInbox {
    pub(crate) fn new() -> Self {
        let (messages, waiting) = mpsc::sync_channel(INBOX_SIZE);
        Self {
            messages,
            waiting,
            state: Arc::default(),
        }
    }

    /// The way for the messages of `connection`.
    pub(crate) fn sink(&self, connection: ConnectionId) -> Box<dyn MessageSink> {
        Box::new(ConnectionMessages {
            connection,
            messages: self.messages.clone(),
            state: Arc::clone(&self.state),
        })
    }
}

impl MessageDesk for MessageInbox {
    fn watch(&mut self, watching: Watching) {
        let is_watched = watching == Watching::On;
        self.state.is_watched.store(is_watched, Ordering::Relaxed);
    }

    fn take(&mut self) -> Vec<MonitorEntry> {
        // A busy connection could fill the channel as fast as it is emptied.
        let waiting = self.waiting.try_iter().take(INBOX_SIZE);
        let mut entries: Vec<_> = waiting.map(MonitorEntry::Message).collect();
        let missed = self.state.missed.swap(0, Ordering::Relaxed);
        if missed > 0 {
            entries.push(MonitorEntry::Missed(missed));
        }
        entries
    }
}

impl MessageSink for ConnectionMessages {
    fn note(&self, message: Message<'_>) {
        if !self.state.is_watched.load(Ordering::Relaxed) {
            return;
        }
        let mut text = LimitedText::default();
        if text.write_fmt(message.text).is_err() {
            text.0.push(CUT_MARK);
        }
        let noted = NotedMessage {
            connection: self.connection,
            at: message.at,
            direction: message.direction,
            text: text.0,
        };
        if self.messages.try_send(noted).is_err() {
            self.state.missed.fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl Write for LimitedText {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        let room = TEXT_LIMIT.saturating_sub(self.0.len());
        let end = part.floor_char_boundary(room);
        self.0.push_str(part.get(..end).unwrap_or_default());
        if end < part.len() {
            Err(fmt::Error)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use spwk_hal::api::MessageDirection;
    use spwk_shared_kernel::api::Timestamp;

    use super::*;

    const ID: ConnectionId = ConnectionId::new(1);

    fn note(sink: &dyn MessageSink, text: fmt::Arguments<'_>) {
        sink.note(Message {
            at: Timestamp::default(),
            direction: MessageDirection::Sent,
            text,
        });
    }

    fn texts(entries: &[MonitorEntry]) -> Vec<&str> {
        let text = entries.iter().filter_map(|entry| match entry {
            MonitorEntry::Message(message) => Some(message.text.as_str()),
            MonitorEntry::Missed(_) => None,
        });
        text.collect()
    }

    /// Fails its test when it is written.
    struct Unwritten;

    impl fmt::Display for Unwritten {
        fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            panic!("nobody watches");
        }
    }

    #[test]
    fn messages_are_written_and_kept_only_while_someone_watches() {
        let mut inbox = MessageInbox::new();
        let sink = inbox.sink(ID);
        note(&*sink, format_args!("{Unwritten}"));
        inbox.watch(Watching::On);
        note(&*sink, format_args!("seen"));
        inbox.watch(Watching::Off);
        note(&*sink, format_args!("{Unwritten}"));
        assert_eq!(texts(&inbox.take()), ["seen"]);
        assert_eq!(inbox.take(), []);
    }

    #[test]
    fn a_backend_never_waits_and_the_gap_is_told() {
        let mut inbox = MessageInbox::new();
        inbox.watch(Watching::On);
        let sink = inbox.sink(ID);
        for number in 0..INBOX_SIZE + 3 {
            note(&*sink, format_args!("{number}"));
        }
        let entries = inbox.take();
        assert_eq!(entries.len(), INBOX_SIZE + 1);
        assert_eq!(entries.last(), Some(&MonitorEntry::Missed(3)));
        note(&*sink, format_args!("after"));
        assert_eq!(texts(&inbox.take()), ["after"]);
    }

    #[test]
    fn a_huge_message_is_cut_between_two_characters() {
        let mut inbox = MessageInbox::new();
        inbox.watch(Watching::On);
        let huge = "ä".repeat(TEXT_LIMIT);
        note(&*inbox.sink(ID), format_args!("x{huge}"));
        let entries = inbox.take();
        let [text] = texts(&entries)[..] else {
            panic!("{entries:?}");
        };
        assert!(text.ends_with("ä…"));
        assert!(text.len() <= TEXT_LIMIT + CUT_MARK.len_utf8());
    }
}
