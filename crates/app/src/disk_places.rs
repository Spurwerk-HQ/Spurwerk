// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Looking at places on the disk, each on a thread of its own, because a network folder may take
//! its time.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;
use std::thread;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;
use spwk_ui::api::Places;

type Found = Result<Place, FileError>;

/// Looks with a file service.
pub(crate) struct DiskPlaces {
    files: &'static dyn FileService,
    home: Option<FileLocation>,
    /// The answer about the last place.
    result: Option<Receiver<Found>>,
}

impl std::fmt::Debug for DiskPlaces {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("DiskPlaces").finish_non_exhaustive()
    }
}

impl DiskPlaces {
    pub(crate) const fn new(files: &'static dyn FileService, home: Option<FileLocation>) -> Self {
        Self {
            files,
            home,
            result: None,
        }
    }
}

impl Places for DiskPlaces {
    fn home(&self) -> Option<FileLocation> {
        self.home.clone()
    }

    fn look(&mut self, place: FileLocation) {
        let (sender, result) = mpsc::channel();
        self.result = Some(result);
        let files = self.files;
        // Without a thread the channel closes, which counts as a place out of reach.
        let _started = thread::Builder::new()
            .name("file place".to_owned())
            .spawn(move || {
                // Another place may have been asked for since.
                let _received = sender.send(files.find(&place));
            });
    }

    fn found(&mut self) -> Option<Found> {
        let found = match self.result.as_ref()?.try_recv() {
            Ok(found) => found,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(FileError::Platform(std::io::ErrorKind::Other)),
        };
        self.result = None;
        Some(found)
    }
}

#[cfg(test)]
mod tests {
    use spwk_platform_native::api::NativeFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;

    #[test]
    fn the_last_place_is_told_once() {
        let folder = TestFolder::new();
        let mut places = DiskPlaces::new(&NativeFileService, None);
        assert_eq!(places.found(), None);
        places.look(folder.location("missing/a.spwk"));
        places.look(folder.location("a.spwk"));
        let found = loop {
            if let Some(found) = places.found() {
                break found;
            }
            thread::yield_now();
        };
        assert_eq!(found, Ok(Place::Free));
        assert_eq!(places.found(), None);
    }
}
