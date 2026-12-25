// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the record of the protocol monitor on a thread of its own, so that the window never
//! waits for the disk.

use std::io;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::Scope;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ui::api::MessageRecord;
use spwk_ui::api::RecordProblem;
use spwk_ui::api::RecordStore;

use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::record_csv;

impl Loggable for FileError {}

type Written = Result<(), RecordProblem>;

/// Hands records to the thread, which ends once this is dropped and everything is written.
#[derive(Debug)]
pub(crate) struct RecordWriter {
    records: Sender<(FileLocation, MessageRecord)>,
    results: Receiver<Written>,
}

impl RecordWriter {
    /// Begins to wait for records; `scope` ends only after the last one is written.
    pub(crate) fn start<'scope>(
        scope: &'scope Scope<'scope, '_>,
        files: &'scope (dyn FileService + Sync),
        log: &'scope Logger,
    ) -> io::Result<Self> {
        let (records, waiting) = mpsc::channel();
        let (written, results) = mpsc::channel();
        thread::Builder::new()
            .name("record".to_owned())
            .spawn_scoped(scope, move || write(files, log, &waiting, &written))?;
        Ok(Self { records, results })
    }
}

impl RecordStore for RecordWriter {
    fn save(&mut self, file: FileLocation, record: MessageRecord) {
        // Without the thread, `saved` says that nothing was written.
        let _sent = self.records.send((file, record));
    }

    fn saved(&mut self) -> Option<Written> {
        match self.results.try_recv() {
            Ok(written) => Some(written),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(RecordProblem::NotWritten)),
        }
    }
}

fn write(
    files: &dyn FileService,
    log: &Logger,
    waiting: &Receiver<(FileLocation, MessageRecord)>,
    results: &Sender<Written>,
) {
    for (file, record) in waiting {
        let content = record_csv::write(&record);
        let written = files.save(&file, &mut |out| out.write_all(content.as_bytes()));
        if let Err(error) = &written {
            log.record(Event::warning("protocol-monitor", "record not saved").with_cause(error));
        }
        // The window may be closed.
        let _received = results.send(written.map_err(to_problem));
    }
}

const fn to_problem(error: FileError) -> RecordProblem {
    match error {
        FileError::NotFound => RecordProblem::NoFolder,
        FileError::Denied => RecordProblem::Denied,
        FileError::NoSpace => RecordProblem::NoSpace,
        FileError::TooLarge | FileError::Platform(_) | _ => RecordProblem::NotWritten,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_platform_native::api::NativeFileService;
    use spwk_testkit::api::TestFolder;
    use spwk_ui::api::MonitorEntry;

    use super::*;

    fn wait(writer: &mut RecordWriter) -> Written {
        loop {
            if let Some(written) = writer.saved() {
                return written;
            }
            thread::yield_now();
        }
    }

    #[test]
    fn a_record_is_written_where_the_user_chose_and_nowhere_else() {
        let folder = TestFolder::new();
        let log = Logger::silent();
        let record = MessageRecord {
            entries: vec![MonitorEntry::Missed(2)],
            ..MessageRecord::default()
        };
        thread::scope(|scope| {
            let mut writer = RecordWriter::start(scope, &NativeFileService, &log).unwrap();
            assert_eq!(writer.saved(), None);
            writer.save(folder.location("one.csv"), record.clone());
            assert_eq!(wait(&mut writer), Ok(()));
            writer.save(folder.location("missing").join("two.csv"), record.clone());
            assert_eq!(wait(&mut writer), Err(RecordProblem::NoFolder));
        });
        let written = fs::read_to_string(folder.location("one.csv").as_path()).unwrap();
        assert_eq!(written, record_csv::write(&record));
        let files = fs::read_dir(folder.location("").as_path()).unwrap();
        assert_eq!(files.count(), 1);
    }
}
