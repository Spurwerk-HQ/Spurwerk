// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;
use std::path::Path;

use spwk_collection::api::Collection;
use spwk_collection::api::CollectionCommand;
use spwk_collection::api::CollectionEditor;
use spwk_data_root::api::DataRoot;
use spwk_data_root::api::Exchanged;
use spwk_data_root::api::ProgramVersion;
use spwk_data_root::api::Section;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileLocation;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_store_collection::api::CollectionStore;
use spwk_testkit::api::TestFolder;
use spwk_ui::api::BackupContents;
use spwk_ui::api::BackupJob;
use spwk_ui::api::DataPart;
use spwk_ui::api::DataRestore;
use spwk_ui::api::ExistingProjects;
use spwk_ui::api::ProjectRestore;
use spwk_ui::api::RestoreJob;
use spwk_ui::api::RestoreState;

use super::*;

mod moves;

const VERSION: &str = "1.2.0";
/// A file in every part, with a content of its own in each data root.
const FILES: [&str; DataPart::ALL.len()] = [
    "settings/settings.toml",
    "collection/collection.zip",
    "catalogue/mine/set.json",
    "prices/prices.json",
    "languages/nl-NL/language.toml",
    "themes/night/profile.theme.toml",
];

/// One computer with its data root.
struct Computer {
    folder: TestFolder,
    data_root: DataRoot,
}

impl Computer {
    /// Every part holds `word`.
    fn new(word: &str) -> Self {
        let folder = TestFolder::new();
        let data_root = open(&folder);
        for file in FILES {
            let file = folder.path().join("root").join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, word).unwrap();
        }
        Self { folder, data_root }
    }

    fn keeper(&self) -> BackupKeeper {
        let (places, problems) = BackupPlaces::new(&self.data_root, VERSION);
        assert_eq!(problems, []);
        BackupKeeper::new(places)
    }

    fn restart(self) -> (Self, Exchanged) {
        let Self { folder, data_root } = self;
        drop(data_root);
        let data_root = open(&folder);
        let exchanged = data_root.exchanged();
        (Self { folder, data_root }, exchanged)
    }

    fn words(&self) -> [String; FILES.len()] {
        FILES.map(|file| fs::read_to_string(self.folder.path().join("root").join(file)).unwrap())
    }
}

fn open(folder: &TestFolder) -> DataRoot {
    let place = folder.location("root");
    DataRoot::open(&NativeFileService, &place, ProgramVersion::new(VERSION)).unwrap()
}

fn ask(keeper: &mut BackupKeeper, request: BackupRequest) -> BackupAnswer {
    keeper.ask(request);
    loop {
        if let Some(answer) = keeper.take_answer() {
            assert!(keeper.take_answer().is_none());
            return answer;
        }
        thread::yield_now();
    }
}

fn opened(keeper: &mut BackupKeeper, file: &FileLocation) -> BackupContents {
    let answer = ask(keeper, BackupRequest::Open(file.clone()));
    let BackupAnswer::Opened(contents) = answer else {
        panic!("{answer:?}");
    };
    contents
}

fn save(keeper: &mut BackupKeeper, target: &FileLocation, projects: Vec<FileLocation>) {
    let job = BackupJob {
        source: None,
        target: target.clone(),
        parts: DataPart::ALL.into(),
        projects,
    };
    let expected = BackupAnswer::Saved {
        file: target.name(),
        left_out: Vec::new(),
    };
    assert_eq!(ask(keeper, BackupRequest::Save(job)), expected);
}

fn data_only(parts: &[DataPart]) -> BackupRequest {
    BackupRequest::Restore(RestoreJob {
        parts: parts.to_vec(),
        projects: None,
    })
}

const AT_NEXT_START: BackupAnswer = BackupAnswer::Restored {
    projects: 0,
    data: DataRestore::AtNextStart,
};

#[test]
fn all_data_moves_to_another_computer_and_back() {
    let (old, new) = (Computer::new("old"), Computer::new("new"));
    let project = old.folder.location("harbour.spwk");
    fs::write(project.as_path(), "a harbour").unwrap();
    let backup = old.folder.location("backup.zip");
    save(&mut old.keeper(), &backup, vec![project]);

    let mut keeper = new.keeper();
    let contents = opened(&mut keeper, &backup);
    assert_eq!(contents.version, VERSION);
    assert_eq!(contents.parts, DataPart::ALL.map(|part| (part, 1)));
    assert!(contents.date.is_some());
    let names: Vec<_> = contents.projects.into_iter().map(|one| one.name).collect();
    assert_eq!(names, ["harbour.spwk"]);
    let job = RestoreJob {
        parts: DataPart::ALL.into(),
        projects: Some(ProjectRestore {
            names,
            folder: new.folder.location(""),
            existing: None,
        }),
    };
    let restored = BackupAnswer::Restored {
        projects: 1,
        data: DataRestore::AtNextStart,
    };
    assert_eq!(ask(&mut keeper, BackupRequest::Restore(job)), restored);
    let project = fs::read_to_string(new.folder.path().join("harbour.spwk"));
    assert_eq!(project.unwrap(), "a harbour");
    assert_eq!(new.words(), ["new"; FILES.len()]);

    let (new, exchanged) = new.restart();
    assert_eq!(exchanged, Exchanged::Done);
    assert_eq!(new.words(), ["old"; FILES.len()]);
    let mut keeper = new.keeper();
    let state = RestoreState {
        is_due: false,
        can_undo: true,
    };
    let look = ask(&mut keeper, BackupRequest::Look);
    assert_eq!(look, BackupAnswer::State(state));
    assert_eq!(ask(&mut keeper, BackupRequest::Undo), AT_NEXT_START);
    let (new, _) = new.restart();
    assert_eq!(new.words(), ["new"; FILES.len()]);
}

#[test]
fn a_part_comes_back_without_the_others_and_can_be_called_off() {
    let computer = Computer::new("old");
    let backup = computer.folder.location("backup.zip");
    let mut keeper = computer.keeper();
    save(&mut keeper, &backup, Vec::new());
    for file in FILES {
        fs::write(computer.folder.path().join("root").join(file), "new").unwrap();
    }
    opened(&mut keeper, &backup);
    let prices = data_only(&[DataPart::Prices]);
    assert_eq!(ask(&mut keeper, prices.clone()), AT_NEXT_START);
    let called_off = ask(&mut keeper, BackupRequest::CallOff);
    assert_eq!(called_off, BackupAnswer::CalledOff);
    let (computer, exchanged) = computer.restart();
    assert_eq!(exchanged, Exchanged::Nothing);

    let mut keeper = computer.keeper();
    opened(&mut keeper, &backup);
    assert_eq!(ask(&mut keeper, prices), AT_NEXT_START);
    let (computer, _) = computer.restart();
    assert_eq!(computer.words(), ["new", "new", "new", "old", "new", "new"]);
}

#[test]
fn a_backup_never_lies_among_the_data() {
    let computer = Computer::new("old");
    let target = computer.data_root.section(Section::Logs);
    let request = BackupRequest::Save(BackupJob {
        source: None,
        target: target.unwrap().join("backup.zip"),
        parts: DataPart::ALL.into(),
        projects: Vec::new(),
    });
    let refused = BackupAnswer::Failed(BackupFailure::InsideData);
    assert_eq!(ask(&mut computer.keeper(), request), refused);
}

#[test]
fn a_damaged_backup_restores_nothing() {
    let computer = Computer::new("old");
    let backup = computer.folder.location("backup.zip");
    let mut keeper = computer.keeper();
    save(&mut keeper, &backup, Vec::new());
    let mut bytes = fs::read(backup.as_path()).unwrap();
    bytes.truncate(bytes.len() / 2);
    fs::write(backup.as_path(), bytes).unwrap();
    let answer = ask(&mut keeper, BackupRequest::Open(backup));
    assert_eq!(answer, BackupAnswer::Failed(BackupFailure::NoBackup));
    let answer = ask(&mut keeper, data_only(&DataPart::ALL));
    assert_eq!(answer, BackupAnswer::Failed(BackupFailure::Missing));
    let state = BackupAnswer::State(RestoreState::default());
    assert_eq!(ask(&mut keeper, BackupRequest::Look), state);
}

#[test]
fn a_project_of_the_same_name_asks_first_and_is_never_lost() {
    let computer = Computer::new("old");
    let folder = computer.folder.path().to_owned();
    let project = computer.folder.location("harbour.spwk");
    fs::write(project.as_path(), "saved").unwrap();
    let backup = computer.folder.location("backup.zip");
    let mut keeper = computer.keeper();
    save(&mut keeper, &backup, vec![project.clone()]);
    fs::write(project.as_path(), "present").unwrap();
    opened(&mut keeper, &backup);
    let restore = |existing| {
        BackupRequest::Restore(RestoreJob {
            parts: Vec::new(),
            projects: Some(ProjectRestore {
                names: vec!["harbour.spwk".to_owned()],
                folder: computer.folder.location(""),
                existing,
            }),
        })
    };
    let taken = BackupAnswer::Taken(vec!["harbour.spwk".to_owned()]);
    assert_eq!(ask(&mut keeper, restore(None)), taken);
    let restored = |projects| BackupAnswer::Restored {
        projects,
        data: DataRestore::None,
    };
    let read = |name: &str| fs::read_to_string(folder.join(Path::new(name))).unwrap();
    let kept = ask(&mut keeper, restore(Some(ExistingProjects::Keep)));
    assert_eq!(kept, restored(0));
    assert_eq!(read("harbour.spwk"), "present");
    let renamed = ask(&mut keeper, restore(Some(ExistingProjects::Rename)));
    assert_eq!(renamed, restored(1));
    assert_eq!(read("harbour.spwk"), "saved");
    assert_eq!(read("harbour 2.spwk"), "present");
}

#[test]
fn projects_are_found_by_file_and_by_folder() {
    let computer = Computer::new("old");
    for name in ["b.spwk", "a.spwk", "notes.txt"] {
        fs::write(computer.folder.path().join(name), "").unwrap();
    }
    let places = ["", "b.spwk", "missing.spwk"].map(|name| computer.folder.location(name));
    let mut keeper = computer.keeper();
    let answer = ask(&mut keeper, BackupRequest::FindProjects(places.into()));
    let BackupAnswer::Found(files) = answer else {
        panic!("{answer:?}");
    };
    let names: Vec<_> = files.iter().map(FileLocation::name).collect();
    assert_eq!(names, ["a.spwk", "b.spwk", "b.spwk"]);
}

/// Keeps one vehicle in the Collection of `data_root` and returns the Collection.
fn own_vehicle(data_root: &DataRoot, name: &str) -> Collection {
    let vehicle = NewVehicle::new(VehicleData {
        name: name.to_owned(),
        ..VehicleData::default()
    });
    let mut editor = CollectionEditor::default();
    let added = CollectionCommand::AddVehicles(vec![vehicle.unwrap()]);
    editor.execute(added).unwrap();
    let folder = data_root.section(Section::Collection).unwrap();
    let mut store = CollectionStore::open(&NativeFileService, &folder, VERSION).store;
    store.save(&NativeFileService, editor.collection()).unwrap();
    Collection::clone(editor.collection())
}

fn collection_of(data_root: &DataRoot) -> Collection {
    let folder = data_root.section(Section::Collection).unwrap();
    let opened = CollectionStore::open(&NativeFileService, &folder, VERSION);
    assert!(opened.problem.is_none(), "{:?}", opened.problem);
    opened.collection
}

#[test]
fn the_collection_alone_comes_back_and_the_restore_can_be_undone() {
    let folder = TestFolder::new();
    let data_root = open(&folder);
    let saved = own_vehicle(&data_root, "Shunter");
    let computer = Computer { folder, data_root };
    let backup = computer.folder.location("backup.zip");
    let mut keeper = computer.keeper();
    save(&mut keeper, &backup, Vec::new());
    let present = own_vehicle(&computer.data_root, "Railcar");
    let contents = opened(&mut keeper, &backup);
    assert!(contents.parts.contains(&(DataPart::Collection, 1)));
    let restore = data_only(&[DataPart::Collection]);
    assert_eq!(ask(&mut keeper, restore), AT_NEXT_START);
    assert_eq!(collection_of(&computer.data_root), present);

    let (computer, _) = computer.restart();
    assert_eq!(collection_of(&computer.data_root), saved);
    let undone = ask(&mut computer.keeper(), BackupRequest::Undo);
    assert_eq!(undone, AT_NEXT_START);
    let (computer, _) = computer.restart();
    assert_eq!(collection_of(&computer.data_root), present);
}

#[test]
fn a_backup_before_the_removal_holds_every_part() {
    let computer = Computer::new("old");
    let backup = computer.folder.location("backup.zip");
    let places = BackupPlaces::for_removal(computer.data_root.kept_data(), VERSION);
    let request = BackupRequest::Save(BackupJob {
        source: Some(computer.folder.location("root")),
        target: backup.clone(),
        parts: DataPart::ALL.into(),
        projects: Vec::new(),
    });
    let answer = ask(&mut BackupKeeper::new(places), request);
    assert!(matches!(answer, BackupAnswer::Saved { .. }), "{answer:?}");
    let contents = opened(&mut computer.keeper(), &backup);
    assert_eq!(contents.parts, DataPart::ALL.map(|part| (part, 1)));
}
