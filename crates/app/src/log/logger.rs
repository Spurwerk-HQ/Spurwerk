// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the log on a thread of its own, so that no other thread waits for the disk.

use std::io;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::mpsc::SyncSender;
use std::thread;
use std::thread::JoinHandle;

use spwk_ports_platform::api::FileLocation;

use crate::log::event::Event;
use crate::log::log_file::LogFile;
use crate::log::log_file::LogLimits;

const LIMITS: LogLimits = LogLimits {
    file_bytes: 1024 * 1024,
    closed_files: 4,
};
/// How many events can wait for the disk before new ones are dropped.
const QUEUE: usize = 1024;

/// Takes events; dropping it writes what is waiting and ends the thread.
#[derive(Debug)]
pub(crate) struct Logger {
    /// `None` when the log cannot be written.
    writer: Option<Writer>,
    /// Events dropped since the last one that found room.
    lost: AtomicU64,
}

#[derive(Debug)]
struct Writer {
    events: SyncSender<Event>,
    thread: JoinHandle<()>,
}

impl Logger {
    /// Begins to write into `folder`.
    pub(crate) fn start(folder: FileLocation) -> io::Result<Self> {
        let mut file = LogFile::open(folder, LIMITS)?;
        let (events, waiting) = mpsc::sync_channel::<Event>(QUEUE);
        let thread = thread::Builder::new()
            .name("log".to_owned())
            .spawn(move || {
                for event in waiting {
                    // A full disk costs the event; the program goes on without it.
                    let _written = file.append(&event.line());
                }
            })?;
        Ok(Self::new(Some(Writer { events, thread })))
    }

    /// A logger that drops every event, for a data root whose log cannot be written.
    pub(crate) fn silent() -> Self {
        Self::new(None)
    }

    fn new(writer: Option<Writer>) -> Self {
        Self {
            writer,
            lost: AtomicU64::new(0),
        }
    }

    /// Hands `event` to the thread without waiting, or drops and counts it when too many wait.
    pub(crate) fn record(&self, event: Event) {
        let Some(writer) = &self.writer else {
            return;
        };
        let lost = self.lost.swap(0, Ordering::Relaxed);
        if lost > 0 {
            let report = Event::warning("log", "events were dropped").with_number("count", lost);
            if writer.events.try_send(report).is_err() {
                self.lost.fetch_add(lost, Ordering::Relaxed);
            }
        }
        if writer.events.try_send(event).is_err() {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl Drop for Logger {
    fn drop(&mut self) {
        if let Some(Writer { events, thread }) = self.writer.take() {
            drop(events);
            // A panic of the thread has been reported by its hook.
            let _ended = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_testkit::api::TestFolder;

    use super::*;

    #[test]
    fn writes_every_waiting_event_before_it_ends() {
        let folder = TestFolder::new();
        let logger = Logger::start(folder.location("")).unwrap();
        for number in 0..100 {
            logger.record(Event::info("test", "event").with_number("number", number));
        }
        drop(logger);
        let text = fs::read_to_string(folder.location("spurwerk.log").as_path()).unwrap();
        assert_eq!(text.lines().count(), 100);
        assert!(text.ends_with("INFO test: event number=\"99\"\n"));
    }

    #[test]
    fn counts_the_events_that_found_no_room() {
        let (events, waiting) = mpsc::sync_channel(2);
        let thread = thread::spawn(|| {});
        let logger = Logger::new(Some(Writer { events, thread }));
        for _ in 0..5 {
            logger.record(Event::info("test", "event"));
        }
        let first: Vec<Event> = waiting.try_iter().collect();
        assert_eq!(first.len(), 2);
        logger.record(Event::info("test", "event"));
        let report = waiting.try_recv().unwrap().line();
        assert!(
            report.contains("events were dropped count=\"3\""),
            "{report}"
        );
    }
}
