// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user learns once the file thread has ended by a fault.

use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::WriteError;
use spwk_ui::api::ProjectMessage;

use super::*;

/// A storage with a fault in its reader.
#[derive(Debug)]
struct Faulty;

impl Storage for Faulty {
    type Scope = Project;

    fn size_limit(&self) -> u64 {
        1_000
    }

    fn read(&mut self, _file: &[u8]) -> Result<Opened<Project>, ReadError> {
        panic!("a fault that the test wants");
    }

    fn write(&mut self, _scope: &Project) -> Result<Vec<u8>, WriteError> {
        Ok(Vec::new())
    }
}

#[test]
fn the_window_goes_on_and_says_that_nothing_can_be_saved() {
    let folder = TestFolder::new();
    let file = folder.location("Layout.spwk");
    fs::write(file.as_path(), b"anything").unwrap();
    let (told, heard) = mpsc::channel();
    // The scope of the threads passes the fault on, so it ends in a thread of its own.
    let run = thread::spawn(move || {
        with_storage(Box::new(Faulty), Folders::default(), |desk| {
            ask(desk, ProjectRequest::Open(file.clone()));
            told.send(desk.take_message()).unwrap();
            let edited = ask(desk, add_layer("Upper level"));
            told.send(desk.take_message()).unwrap();
            assert_eq!(edited.changes, Changes::Unsaved);
            let unsaved = ask(desk, ProjectRequest::SaveAs(file));
            told.send(desk.take_message()).unwrap();
            assert_eq!(unsaved.changes, Changes::Unsaved);
            ask(desk, ProjectRequest::Close);
            told.send(desk.take_message()).unwrap();
        });
    });
    assert!(run.join().is_err(), "the fault is not hidden");
    let lost = || Some(ProjectMessage::Notice(ProjectNotice::FilesLost));
    let heard: Vec<_> = heard.iter().collect();
    assert_eq!(heard, [lost(), None, lost(), None]);
}
