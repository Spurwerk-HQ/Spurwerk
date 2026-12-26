// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backups that move between platforms and between the installed and the portable version.
//!
//! With `SPWK_BACKUPS_TO` set to a folder the backups are left there, and with `SPWK_BACKUPS_FROM`
//! those of other platforms in that folder are restored too.

use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;

use super::*;

const TO: &str = "SPWK_BACKUPS_TO";
const FROM: &str = "SPWK_BACKUPS_FROM";
/// The folders of the data of two programs, which may lie anywhere.
const KINDS: [&str; 2] = ["installed", "portable"];
const PROJECT: &str = "Übersicht 2.spwk";
const PROJECT_CONTENT: &[u8] =
    include_bytes!("../../../../../docs/spec/project/1/examples/small-layout/project.json");

/// What the filled data root holds: a file and its content.
const DATA: [(&str, &str); 10] = [
    (
        "settings/settings.toml",
        "schema = 1\nlanguage = \"de-AT\"\ntheme = \"night\"\n",
    ),
    (
        "catalogue/own.json",
        include_str!("../../../../../docs/spec/catalogue/1/examples/published.json"),
    ),
    (
        "catalogue/imported.json",
        include_str!("../../../../../docs/spec/catalogue/1/examples/imported.json"),
    ),
    ("collection/collection.zip", "vehicles"),
    ("prices/prices.json", "{}\n"),
    (
        "languages/de-AT/language.toml",
        include_str!("../../../../../docs/spec/language-pack/1/examples/de-AT/language.toml"),
    ),
    (
        "languages/de-AT/texts.ftl",
        include_str!("../../../../../docs/spec/language-pack/1/examples/de-AT/texts.ftl"),
    ),
    (
        "themes/night/theme.toml",
        include_str!("../../../../../docs/spec/theme-pack/1/examples/night/theme.toml"),
    ),
    (
        "themes/night/colours.toml",
        include_str!("../../../../../docs/spec/theme-pack/1/examples/night/colours.toml"),
    ),
    (
        "themes/night/Lies mich.txt",
        "Größe, Ähnlichkeit, Übergang\r\n",
    ),
];

/// A program that keeps its data in a folder called `kind`.
struct Program {
    folder: TestFolder,
    kind: &'static str,
    data_root: DataRoot,
}

impl Program {
    fn start(folder: TestFolder, kind: &'static str) -> Self {
        let version = ProgramVersion::new(VERSION);
        let data_root = DataRoot::open(&NativeFileService, &folder.location(kind), version);
        Self {
            folder,
            kind,
            data_root: data_root.unwrap(),
        }
    }

    fn filled(kind: &'static str) -> Self {
        let program = Self::start(TestFolder::new(), kind);
        for (file, content) in DATA {
            let file = program.folder.path().join(kind).join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
        }
        program
    }

    fn keeper(&self) -> BackupKeeper {
        let (places, problems) = BackupPlaces::new(&self.data_root, VERSION);
        assert_eq!(problems, []);
        BackupKeeper::new(places)
    }

    fn restart(self) -> Self {
        let Self {
            folder,
            kind,
            data_root,
        } = self;
        drop(data_root);
        Self::start(folder, kind)
    }

    /// The data of the user by file, without what the data root keeps for itself.
    fn data(&self) -> BTreeMap<String, Vec<u8>> {
        let root = self.folder.path().join(self.kind);
        let sections = [
            "settings",
            "collection",
            "catalogue",
            "prices",
            "languages",
            "themes",
        ];
        let mut found = BTreeMap::new();
        let mut folders: Vec<PathBuf> = sections.map(|section| root.join(section)).into();
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let name = path.strip_prefix(&root).unwrap().to_string_lossy();
                    found.insert(name.replace('\\', "/"), fs::read(&path).unwrap());
                }
            }
        }
        found
    }

    /// The names of everything beside the data folder and in it.
    fn listing(&self) -> Vec<String> {
        let folder = self.folder.path();
        let mut names = [folder.to_owned(), folder.join(self.kind)]
            .iter()
            .flat_map(|folder| fs::read_dir(folder).unwrap())
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        names
    }
}

fn filled_data() -> BTreeMap<String, Vec<u8>> {
    let data = DATA.map(|(file, content)| (file.to_owned(), content.as_bytes().to_vec()));
    data.into()
}

fn folder_from(variable: &str) -> Option<PathBuf> {
    env::var_os(variable).map(PathBuf::from)
}

/// Saves a backup of a filled data root of every kind into `folder`.
fn save_all(folder: &Path) {
    for kind in KINDS {
        let program = Program::filled(kind);
        let project = program.folder.location(PROJECT);
        fs::write(project.as_path(), PROJECT_CONTENT).unwrap();
        let before = program.listing();
        let name = format!("{}-{}-{kind}.zip", env::consts::OS, env::consts::ARCH);
        let target = FileLocation::new(folder.join(name));
        save(&mut program.keeper(), &target, vec![project]);
        assert_eq!(program.listing(), before, "a backup leaves nothing behind");
    }
}

fn restore(backup: &FileLocation, kind: &'static str) {
    let program = Program::start(TestFolder::new(), kind);
    let mut keeper = program.keeper();
    let names: Vec<_> = opened(&mut keeper, backup)
        .projects
        .into_iter()
        .map(|project| project.name)
        .collect();
    assert_eq!(names, [PROJECT]);
    let job = RestoreJob {
        parts: DataPart::ALL.into(),
        projects: Some(ProjectRestore {
            names,
            folder: program.folder.location(""),
            existing: None,
        }),
    };
    let restored = BackupAnswer::Restored {
        projects: 1,
        data: DataRestore::AtNextStart,
    };
    assert_eq!(ask(&mut keeper, BackupRequest::Restore(job)), restored);
    let project = fs::read(program.folder.path().join(PROJECT)).unwrap();
    assert_eq!(project, PROJECT_CONTENT);
    let program = program.restart();
    assert_eq!(program.data_root.exchanged(), Exchanged::Done);
    assert_eq!(program.data(), filled_data());
    let mut beside = fs::read_dir(program.folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    beside.sort();
    assert_eq!(beside, [kind, PROJECT], "a restore leaves nothing behind");
}

/// Damages one byte of the content of `backup` and looks whether the data stays as it is.
fn refuse_damaged(backup: &FileLocation, kind: &'static str) {
    let program = Program::filled(kind);
    let mut bytes = fs::read(backup.as_path()).unwrap();
    let place = bytes
        .windows(PROJECT_CONTENT.len())
        .position(|part| part == PROJECT_CONTENT)
        .unwrap();
    if let Some(byte) = bytes.get_mut(place) {
        *byte ^= 1;
    }
    let damaged = program.folder.location("damaged.zip");
    fs::write(damaged.as_path(), bytes).unwrap();
    let before = program.listing();
    let answer = ask(&mut program.keeper(), BackupRequest::Open(damaged));
    let failure = BackupFailure::Damaged(vec![format!("projects/{PROJECT}")]);
    assert_eq!(answer, BackupAnswer::Failed(failure));
    assert_eq!(program.listing(), before);
    let program = program.restart();
    assert_eq!(program.data_root.exchanged(), Exchanged::Nothing);
    assert_eq!(program.data(), filled_data());
}

#[test]
fn every_kind_of_program_restores_the_backups_of_the_others() {
    let temporary = TestFolder::new();
    let to = folder_from(TO).unwrap_or_else(|| temporary.path().to_owned());
    fs::create_dir_all(&to).unwrap();
    save_all(&to);
    let folders = [Some(to), folder_from(FROM)];
    let mut backups = Vec::new();
    for folder in folders.into_iter().flatten() {
        let found = fs::read_dir(folder).unwrap();
        backups.extend(found.map(|entry| FileLocation::new(entry.unwrap().path())));
    }
    assert!(backups.len() >= KINDS.len());
    for backup in &backups {
        for kind in KINDS {
            restore(backup, kind);
            refuse_damaged(backup, kind);
        }
    }
}
