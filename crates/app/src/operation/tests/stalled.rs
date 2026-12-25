// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The end of the program while a file cannot be written.

use std::sync::Mutex;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_format_project::api::ProjectFile;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::WriteContent;
use spwk_testkit::api::DiskFileService;
use spwk_testkit::api::TestFolder;
use spwk_ui::api::MessageRecord;
use spwk_ui::api::ProjectDesk as _;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::RecordStore as _;

use super::*;
use crate::log::logger::Logger;
use crate::model_thread::ModelThread;
use crate::record_writer::RecordWriter;

/// Longer than a watched thread may be silent.
const STALL: Duration = Duration::from_millis(3500);

/// A disk that saves nothing until the other end of the channel is gone.
#[derive(Debug)]
struct StalledFiles {
    begun: Sender<()>,
    blocked: Mutex<Receiver<()>>,
}

impl StalledFiles {
    fn new() -> (Self, Stall) {
        let (begun, has_begun) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let files = Self {
            begun,
            blocked: Mutex::new(blocked),
        };
        (
            files,
            Stall {
                has_begun,
                _release: release,
            },
        )
    }
}

impl FileService for StalledFiles {
    fn read(&self, file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
        DiskFileService.read(file, limit)
    }

    fn save(&self, file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError> {
        self.begun.send(()).unwrap();
        // It ends with an error once the stall is over.
        let _is_over = self.blocked.lock().unwrap().recv();
        DiskFileService.save(file, write)
    }

    fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
        DiskFileService.is_same_file(one, other)
    }

    fn find(&self, place: &FileLocation) -> Result<Place, FileError> {
        DiskFileService.find(place)
    }
}

/// Holds the disk up until it is dropped, also when a test fails.
#[derive(Debug)]
struct Stall {
    has_begun: Receiver<()>,
    _release: Sender<()>,
}

/// Something of the program that saves a file at the end.
#[derive(Clone, Copy, Debug)]
enum Work {
    Project,
    Record,
}

impl Work {
    fn begin<'scope>(
        self,
        scope: &'scope Scope<'scope, '_>,
        files: &'scope StalledFiles,
        log: &'scope Logger,
        file: FileLocation,
    ) {
        match self {
            Self::Project => {
                let storage = Box::new(ProjectFile::new("1.0.0"));
                let mut desk = ModelThread::start(scope, files, storage, log).unwrap();
                desk.ask(ProjectRequest::SaveAs(file));
            }
            Self::Record => {
                let mut records = RecordWriter::start(scope, files, log).unwrap();
                records.save(file, MessageRecord::default());
            }
        }
    }
}

/// Ends the program with a layout whose track has `power` while `work` stalls, and runs `check`
/// meanwhile.
fn end_with(
    work: Work,
    station: &FakeStation,
    power: TrackPower,
    check: impl FnOnce() + Send,
) -> TestFolder {
    let folder = TestFolder::new();
    let file = folder.location("file");
    let log = Logger::silent();
    let (files, stall) = StalledFiles::new();
    let clock = SystemClock::new();
    thread::scope(|outside| {
        outside.spawn(move || {
            stall.has_begun.recv().unwrap();
            check();
            drop(stall);
        });
        run(clock, vec![plug(station, clock)], |scope, mut operation| {
            set_power(&mut operation, power);
            work.begin(scope, &files, &log, file.clone());
        })
        .unwrap();
    });
    folder
}

#[test]
fn a_file_that_cannot_be_written_holds_up_neither_the_stop_nor_its_path() {
    for work in [Work::Project, Work::Record] {
        let station = FakeStation::new(TrackPower::Off);
        let folder = end_with(work, &station, TrackPower::On, || {
            await_stops(&station, 1);
            // The lane still serves a command station that comes back.
            station.cut();
            station.restore();
            await_stops(&station, 2);
        });
        assert_eq!(station.track_power(), TrackPower::Off, "{work:?}");
        assert_eq!(folder.names().unwrap(), ["file"], "{work:?}");
    }
}

#[test]
fn a_program_that_waits_for_its_files_does_not_count_as_silent() {
    let station = FakeStation::new(TrackPower::Off);
    let check = || thread::sleep(STALL);
    end_with(Work::Record, &station, TrackPower::Off, check);
    assert_eq!(stops(&station), 0);
}

fn await_stops(station: &FakeStation, count: usize) {
    let end = Instant::now() + PATIENCE;
    while stops(station) < count {
        assert!(Instant::now() < end, "{:?}", station.frames());
        thread::sleep(Duration::from_millis(1));
    }
}
