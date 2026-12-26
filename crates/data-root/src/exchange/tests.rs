// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_testkit::api::DiskFileService;
use spwk_testkit::api::TestFolder;

use super::*;
use crate::data_root::DataRoot;
use crate::program_version::ProgramVersion;

const VERSION: ProgramVersion = ProgramVersion::new("1.0.0");

fn open(folder: &TestFolder) -> DataRoot {
    DataRoot::open(&DiskFileService, &folder.location("root"), VERSION).unwrap()
}

fn write(place: &FileLocation, content: &str) {
    fs::create_dir_all(place.as_path().parent().unwrap()).unwrap();
    fs::write(place.as_path(), content).unwrap();
}

fn read(folder: &TestFolder, name: &str) -> String {
    let place = folder.location("root").join(name);
    fs::read_to_string(place.as_path()).unwrap_or_else(|_| "none".to_owned())
}

/// The present settings and prices; the themes are missing.
fn present(folder: &TestFolder) -> DataRoot {
    let root = open(folder);
    for (section, content) in [(Section::Settings, "old"), (Section::Prices, "old prices")] {
        write(&root.section(section).unwrap().join("file"), content);
    }
    root
}

/// Has the next start put new settings and themes in place.
fn schedule(root: &DataRoot) {
    let mut incoming = root.exchanges().begin().unwrap();
    for (section, content) in [(Section::Settings, "new"), (Section::Themes, "new themes")] {
        write(&incoming.section(section).unwrap().join("file"), content);
    }
    incoming.schedule(&DiskFileService).unwrap();
}

fn contents(folder: &TestFolder) -> [String; 3] {
    ["settings/file", "prices/file", "themes/file"].map(|name| read(folder, name))
}

const OLD: [&str; 3] = ["old", "old prices", "none"];
const NEW: [&str; 3] = ["new", "old prices", "new themes"];

#[test]
fn the_next_start_exchanges_the_sections_and_can_go_back() {
    let folder = TestFolder::new();
    let root = present(&folder);
    assert!(!root.exchanges().has_safety_copy());
    schedule(&root);
    assert!(root.exchanges().is_due());
    assert_eq!(contents(&folder), OLD);
    drop(root);

    let root = open(&folder);
    assert_eq!(root.exchanged(), Exchanged::Done);
    assert_eq!(contents(&folder), NEW);
    assert!(root.exchanges().has_safety_copy());
    drop(root);
    let root = open(&folder);
    assert_eq!(root.exchanged(), Exchanged::Nothing);
    root.exchanges().go_back(&DiskFileService).unwrap();
    drop(root);

    let root = open(&folder);
    assert_eq!(root.exchanged(), Exchanged::Done);
    assert_eq!(contents(&folder), OLD);
    root.exchanges().go_back(&DiskFileService).unwrap();
    drop(root);
    open(&folder);
    assert_eq!(contents(&folder), NEW);
    assert_eq!(safety_copies(&folder.location("root")).len(), 1);
}

#[test]
fn an_exchange_that_is_not_scheduled_or_called_off_changes_nothing() {
    let folder = TestFolder::new();
    let root = present(&folder);
    let mut incoming = root.exchanges().begin().unwrap();
    write(
        &incoming.section(Section::Settings).unwrap().join("file"),
        "new",
    );
    drop((incoming, root));
    let root = open(&folder);
    assert_eq!(root.exchanged(), Exchanged::Nothing);
    schedule(&root);
    root.exchanges().call_off().unwrap();
    drop(root);
    assert_eq!(open(&folder).exchanged(), Exchanged::Nothing);
    assert_eq!(contents(&folder), OLD);
}

/// A crash after any number of steps leaves an exchange that the next start completes.
#[test]
fn a_crash_in_between_is_made_good() {
    for steps in 0..=3 {
        let folder = TestFolder::new();
        let root = present(&folder);
        schedule(&root);
        drop(root);
        let root = folder.location("root");
        let copy = safety_copy(&root, 1);
        let rename = |one: &FileLocation, other: &FileLocation| {
            fs::rename(one.as_path(), other.as_path()).unwrap();
        };
        fs::create_dir_all(copy.as_path()).unwrap();
        if steps > 0 {
            rename(&root.join("settings"), &copy.join("settings"));
        }
        if steps > 1 {
            rename(
                &root.join(INCOMING).join("settings"),
                &root.join("settings"),
            );
        }
        if steps > 2 {
            fs::create_dir(copy.join("themes").as_path()).unwrap();
        }
        assert_eq!(open(&folder).exchanged(), Exchanged::Done, "{steps}");
        assert_eq!(contents(&folder), NEW, "{steps}");
        assert_eq!(read(&folder, "safety-copies/1/settings/file"), "old");
    }
}

#[test]
fn a_failure_half_way_leaves_everything_as_it_was() {
    let folder = TestFolder::new();
    let root = present(&folder);
    schedule(&root);
    drop(root);
    // The themes come after the settings, and a file in their place cannot be exchanged.
    write(
        &folder.location("root/safety-copies/1/themes"),
        "in the way",
    );
    assert_eq!(open(&folder).exchanged(), Exchanged::Failed);
    assert_eq!(contents(&folder), OLD);
    assert_eq!(open(&folder).exchanged(), Exchanged::Nothing);
}

/// Neither the new settings nor the old ones can go where files are in their way.
#[test]
fn the_only_copy_of_a_section_is_never_deleted() {
    let folder = TestFolder::new();
    let root = present(&folder);
    schedule(&root);
    drop(root);
    write(
        &folder.location("root/safety-copies/1/settings/file"),
        "only copy",
    );
    let opened = DataRoot::open(&DiskFileService, &folder.location("root"), VERSION);
    assert_eq!(opened.unwrap_err().problem, Problem::Unfinished);
    assert_eq!(read(&folder, "safety-copies/1/settings/file"), "only copy");
    assert_eq!(read(&folder, "settings/file"), "old");

    // The next start goes on where this one ended.
    fs::remove_dir_all(folder.location("root/settings").as_path()).unwrap();
    assert_eq!(open(&folder).exchanged(), Exchanged::Done);
    assert_eq!(contents(&folder), NEW);
    assert_eq!(read(&folder, "safety-copies/1/settings/file"), "only copy");
}

/// An order that the disk does not give out may have begun, so it stays.
#[test]
fn an_order_that_cannot_be_read_stays() {
    let folder = TestFolder::new();
    drop(present(&folder));
    fs::create_dir(folder.location("root/restore.toml").as_path()).unwrap();
    let opened = DataRoot::open(&DiskFileService, &folder.location("root"), VERSION);
    assert!(matches!(opened.unwrap_err().problem, Problem::File(_)));
    assert!(folder.location("root/restore.toml").as_path().exists());
}

#[test]
fn an_order_that_no_program_writes_deletes_no_safety_copy() {
    for order in [
        "safety_copy = 1\nnext_safety_copy = 1\nsections = [\"settings\"]\n",
        "safety_copy = 7\nnext_safety_copy = 8\nsections = [\"settings\"]\n",
        "next_safety_copy = 1\nsections = [\"elsewhere\"]\n",
    ] {
        let folder = TestFolder::new();
        drop(present(&folder));
        write(
            &folder.location("root/safety-copies/1/settings/file"),
            "kept",
        );
        write(&folder.location("root/restore.toml"), order);
        assert_eq!(open(&folder).exchanged(), Exchanged::Failed, "{order}");
        assert_eq!(contents(&folder), OLD, "{order}");
        assert_eq!(read(&folder, "safety-copies/1/settings/file"), "kept");
        assert!(!open(&folder).exchanges().is_due());
    }
}

#[test]
fn what_is_called_off_leaves_no_files() {
    let folder = TestFolder::new();
    let root = present(&folder);
    schedule(&root);
    root.exchanges().call_off().unwrap();
    assert!(!folder.location("root/restore").as_path().exists());
    assert_eq!(contents(&folder), OLD);
}

#[test]
fn a_damaged_order_changes_nothing() {
    let folder = TestFolder::new();
    drop(present(&folder));
    write(&folder.location("root/restore.toml"), "sections = 1");
    assert_eq!(open(&folder).exchanged(), Exchanged::Failed);
    assert_eq!(contents(&folder), OLD);
}
