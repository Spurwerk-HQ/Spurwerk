// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Loading and saving the settings file.

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_shared_kernel::api::TomlTooDeep;
use spwk_shared_kernel::api::check_toml_depth;
use toml::Table;

use crate::migration;
use crate::migration::MIGRATIONS;
use crate::migration::Migration;
use crate::problem::SaveError;
use crate::problem::SettingsProblem;
use crate::settings::Settings;

const FILE: &str = "settings.toml";
/// Where the content of a file goes that could not be used, before a save replaces it.
const UNUSED_FILE: &str = "settings.unused.toml";
const LIMIT: ByteLimit = ByteLimit::new(1024 * 1024);

/// The settings file of a data root and what was read from it.
#[derive(Debug)]
pub struct SettingsStore {
    folder: FileLocation,
    settings: Settings,
    table: Table,
    old_file: OldFile,
}

/// What a save has to do with the file it replaces.
#[derive(Debug)]
enum OldFile {
    /// Everything in it is known.
    Replaceable,
    /// Its content was not understood and is kept beside the new file.
    Unused(Vec<u8>),
    /// It must not be replaced.
    Protected,
}

impl SettingsStore {
    /// Reads the settings file in `folder` without changing it.
    ///
    /// A missing file gives the default settings. A file with problems gives the settings that can
    /// be used, and the problems.
    pub fn load(files: &dyn FileService, folder: FileLocation) -> (Self, Vec<SettingsProblem>) {
        Self::load_with(files, folder, MIGRATIONS)
    }

    fn load_with(
        files: &dyn FileService,
        folder: FileLocation,
        migrations: &[Migration],
    ) -> (Self, Vec<SettingsProblem>) {
        let mut problems = Vec::new();
        let (table, old_file) = match files.read(&folder.join(FILE), LIMIT) {
            Ok(content) => match parse(&content, migrations) {
                Ok(table) => (Some(table), OldFile::Replaceable),
                Err(problem) => {
                    problems.push(problem);
                    let is_newer = problem == SettingsProblem::Newer;
                    let old_file = if is_newer {
                        OldFile::Protected
                    } else {
                        OldFile::Unused(content)
                    };
                    (None, old_file)
                }
            },
            Err(FileError::NotFound) => (None, OldFile::Replaceable),
            Err(error) => {
                problems.push(error.into());
                (None, OldFile::Protected)
            }
        };
        let table = table.unwrap_or_else(|| {
            let mut table = Table::new();
            migration::write_schema(&mut table, migrations);
            table
        });
        let store = Self {
            folder,
            settings: Settings::read(&table, &mut problems),
            table,
            old_file,
        };
        (store, problems)
    }

    /// The settings in force.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Replaces the settings and writes them to the file.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError`] when the file must not or cannot be replaced, or when the new one would be
    /// too large to be read again; the settings then stay in force as they were.
    pub fn save(&mut self, files: &dyn FileService, settings: Settings) -> Result<(), SaveError> {
        let mut table = self.table.clone();
        settings.write(&mut table);
        let text = table.to_string();
        if u64::try_from(text.len()).map_or(true, |length| length > LIMIT.get()) {
            return Err(FileError::TooLarge.into());
        }
        match &self.old_file {
            OldFile::Replaceable => {}
            OldFile::Unused(content) => {
                files.save(&self.folder.join(UNUSED_FILE), &mut |out| {
                    out.write_all(content)
                })?;
            }
            OldFile::Protected => return Err(SaveError::Protected),
        }
        files.save(&self.folder.join(FILE), &mut |out| {
            out.write_all(text.as_bytes())
        })?;
        self.table = table;
        self.settings = settings;
        self.old_file = OldFile::Replaceable;
        Ok(())
    }
}

fn parse(content: &[u8], migrations: &[Migration]) -> Result<Table, SettingsProblem> {
    check_toml_depth(content).map_err(|TomlTooDeep { line }| SettingsProblem::Damaged { line })?;
    let mut table: Table = toml::from_slice(content).map_err(|error| {
        let start = error.span().map_or(0, |span| span.start);
        let before = content.iter().take(start);
        let breaks = before.filter(|byte| **byte == b'\n').count();
        SettingsProblem::Damaged {
            line: breaks.saturating_add(1),
        }
    })?;
    migration::migrate(&mut table, migrations)?;
    Ok(table)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use spwk_ports_platform::api::ControlSize;
    use spwk_shared_kernel::api::MAX_TOML_DEPTH;
    use spwk_testkit::api::FakeFileService;
    use toml::Value;

    use crate::migration::MigrationFailed;

    use super::*;

    mod profile_modes;

    fn german() -> Settings {
        Settings {
            language: Some("de-DE".to_owned()),
            theme: Some("dark".to_owned()),
            scale: Some(125),
            shortcuts: BTreeMap::from([
                ("settings".to_owned(), Some("Primary+K".parse().unwrap())),
                ("quit".to_owned(), None),
            ]),
            ..Settings::default()
        }
    }

    fn folder() -> FileLocation {
        FakeFileService::location("")
    }

    fn write(files: &FakeFileService, text: &str) {
        let file = folder().join(FILE);
        files
            .save(&file, &mut |out| out.write_all(text.as_bytes()))
            .unwrap();
    }

    fn text(files: &FakeFileService, name: &str) -> String {
        String::from_utf8(files.read(&folder().join(name), LIMIT).unwrap()).unwrap()
    }

    /// An example migration that requires a locale entry.
    fn rename_locale(table: &mut Table) -> Result<(), MigrationFailed> {
        let locale = table.remove("locale").ok_or(MigrationFailed)?;
        table.insert("language".to_owned(), locale);
        Ok(())
    }

    const CONTROL_SIZES: [(ControlSize, &str); 4] = [
        (ControlSize::Comfortable, "comfortable"),
        (ControlSize::Compact, "compact"),
        (ControlSize::Touch, "touch"),
        (ControlSize::Automatic, "automatic"),
    ];

    #[test]
    fn upgrading_to_control_sizes_preserves_the_file_until_save() {
        let files = FakeFileService::default();
        let old = "schema = 1\nscale = 150\nother = true\n";
        write(&files, old);
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, []);
        assert_eq!(store.settings().control_size, ControlSize::Automatic);
        assert_eq!(store.settings().scale, Some(150));
        assert_eq!(text(&files, FILE), old);
        for (size, name) in CONTROL_SIZES {
            let mut settings = store.settings().clone();
            settings.control_size = size;
            store.save(&files, settings).unwrap();
            let saved = text(&files, FILE);
            assert!(saved.contains("schema = 3"));
            assert!(saved.contains(&format!("control-size = \"{name}\"")));
            assert!(saved.contains("other = true"));
            let (loaded, problems) = SettingsStore::load(&files, folder());
            assert_eq!(problems, []);
            assert_eq!(loaded.settings().control_size, size);
            assert_eq!(loaded.settings().scale, Some(150));
        }
    }

    fn check_existing_size(
        schema: u8,
        name: &str,
        expected: ControlSize,
        problems: &[SettingsProblem],
    ) {
        let files = FakeFileService::default();
        let original = format!(
            "schema = {schema}\ncontrol-size = \"{name}\"\nscale = 125\ntheme = \"dark\"\nother = true\n"
        );
        write(&files, &original);
        let (mut store, errors) = SettingsStore::load(&files, folder());
        assert_eq!(errors, problems, "{original}");
        assert_eq!(text(&files, FILE), original);
        let settings = Settings {
            control_size: expected,
            scale: Some(125),
            theme: Some("dark".to_owned()),
            ..Settings::default()
        };
        assert_eq!(store.settings(), &settings, "{original}");
        store.save(&files, settings).expect("save the chosen size");
        let saved = text(&files, FILE);
        assert!(saved.contains("schema = 3"));
        assert!(saved.contains("other = true"));
        let (loaded, errors) = SettingsStore::load(&files, folder());
        assert_eq!(errors, []);
        assert_eq!(loaded.settings(), store.settings());
    }

    #[test]
    fn a_valid_control_size_in_schema_one_survives_the_upgrade() {
        for (size, name) in CONTROL_SIZES {
            check_existing_size(1, name, size, &[]);
        }
    }

    #[test]
    fn invalid_control_sizes_leave_other_preferences_intact() {
        let problems = [SettingsProblem::WrongValue {
            name: "control-size",
        }];
        for schema in [1, 2, 3] {
            check_existing_size(schema, "small", ControlSize::Automatic, &problems);
        }
    }

    #[test]
    fn saved_settings_return() {
        let files = FakeFileService::default();
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, []);
        assert_eq!(store.settings(), &Settings::default());
        store.save(&files, german()).unwrap();
        let (store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, []);
        assert_eq!(store.settings(), &german());
        let expected = "control-size = \"automatic\"\nlanguage = \"de-DE\"\nscale = 125\nschema = 3\ntheme = \"dark\"\n\n\
            [shortcuts]\nquit = \"\"\nsettings = \"Primary+K\"\n";
        assert_eq!(text(&files, FILE), expected);
    }

    #[test]
    fn an_older_file_is_migrated_and_only_a_save_changes_it() {
        let files = FakeFileService::default();
        let old = "schema = 1\nlocale = \"de-DE\"\n";
        write(&files, old);
        let load = || SettingsStore::load_with(&files, folder(), &[rename_locale]);
        let (mut store, problems) = load();
        assert_eq!(problems, []);
        assert_eq!(store.settings().language.as_deref(), Some("de-DE"));
        assert_eq!(text(&files, FILE), old);
        store.save(&files, german()).unwrap();
        assert!(text(&files, FILE).contains("schema = 2"));
        assert_eq!(load().0.settings(), &german());
    }

    #[test]
    fn a_failed_migration_leaves_the_file_as_it_was() {
        let files = FakeFileService::default();
        let old = "schema = 1\ntheme = \"dark\"\n";
        write(&files, old);
        let (mut store, problems) = SettingsStore::load_with(&files, folder(), &[rename_locale]);
        assert_eq!(problems, [SettingsProblem::Migration { from: 1 }]);
        assert_eq!(store.settings(), &Settings::default());
        assert_eq!(text(&files, FILE), old);
        store.save(&files, german()).unwrap();
        assert_eq!(text(&files, UNUSED_FILE), old);
    }

    #[test]
    fn a_damaged_file_is_reported_and_kept_beside_the_new_one() {
        let files = FakeFileService::default();
        write(&files, "schema = 1\nlanguage = de-DE\n");
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, [SettingsProblem::Damaged { line: 2 }]);
        store.save(&files, german()).unwrap();
        assert!(text(&files, UNUSED_FILE).contains("language = de-DE"));
        assert_eq!(SettingsStore::load(&files, folder()).1, []);
    }

    /// A value `depth` tables and arrays deep, with several parts in each key.
    fn nested(depth: usize) -> String {
        const PARTS: usize = 80;
        let key = vec!["a"; PARTS].join(".");
        let whole = format!("{key} = {{ ").repeat(depth / PARTS);
        let rest = vec!["b"; depth % PARTS + 1].join(".");
        format!("{whole}{rest} = 1{}", " }".repeat(depth / PARTS))
    }

    #[test]
    fn a_file_that_nests_too_deep_is_damaged() {
        for depth in [MAX_TOML_DEPTH + 1, 1600] {
            let files = FakeFileService::default();
            write(&files, &format!("schema = 1\n{}\n", nested(depth)));
            let (mut store, problems) = SettingsStore::load(&files, folder());
            assert_eq!(problems, [SettingsProblem::Damaged { line: 2 }]);
            store.save(&files, german()).unwrap();
            assert_eq!(SettingsStore::load(&files, folder()).1, []);
        }
    }

    #[test]
    fn the_deepest_file_fits_on_the_stack_of_the_main_thread() {
        /// The stack that Windows gives the main thread.
        const STACK: usize = 1024 * 1024;
        let round_trip = || {
            let files = FakeFileService::default();
            write(&files, &format!("schema = 1\n{}\n", nested(MAX_TOML_DEPTH)));
            for _ in 0..2 {
                let (mut store, problems) = SettingsStore::load(&files, folder());
                assert_eq!(problems, []);
                store.save(&files, german()).unwrap();
            }
        };
        let thread = std::thread::Builder::new().stack_size(STACK);
        thread.spawn(round_trip).unwrap().join().unwrap();
    }

    #[test]
    fn a_larger_file_is_neither_read_nor_replaced() {
        let files = FakeFileService::default();
        let settings = "schema = 1\n#";
        let largest = usize::try_from(LIMIT.get()).unwrap();
        let text = |size: usize| format!("{settings}{}", "x".repeat(size - settings.len()));
        write(&files, &text(largest));
        assert_eq!(SettingsStore::load(&files, folder()).1, []);
        write(&files, &text(largest + 1));
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, [SettingsProblem::from(FileError::TooLarge)]);
        assert_eq!(store.save(&files, german()), Err(SaveError::Protected));
    }

    #[test]
    fn a_file_that_could_not_be_read_again_is_not_written() {
        let files = FakeFileService::default();
        let start = "schema = 1\nunknown = \"";
        let largest = usize::try_from(LIMIT.get()).unwrap();
        let filling = "x".repeat(largest - start.len() - 1);
        write(&files, &format!("{start}{filling}\""));
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, []);
        let too_large = SaveError::from(FileError::TooLarge);
        assert_eq!(store.save(&files, german()), Err(too_large));
        assert_eq!(store.settings(), &Settings::default());
        assert_eq!(SettingsStore::load(&files, folder()).1, []);
    }

    #[test]
    fn names_that_cannot_be_shown_are_wrong_values() {
        let long = "x".repeat(65);
        for name in ["\\u0000", "de\\u202eDE", &long] {
            let files = FakeFileService::default();
            write(
                &files,
                &format!("schema = 1\nlanguage = \"{name}\"\ntheme = \"{name}\"\n"),
            );
            let (store, problems) = SettingsStore::load(&files, folder());
            let expected = ["language", "theme"].map(|name| SettingsProblem::WrongValue { name });
            assert_eq!(problems, expected);
            assert_eq!(store.settings(), &Settings::default());
        }
    }

    #[test]
    fn a_file_without_a_schema_version_is_damaged() {
        for content in ["", "schema = 0", "schema = \"1\"", "schema = -1"] {
            let files = FakeFileService::default();
            write(&files, content);
            let (_, problems) = SettingsStore::load(&files, folder());
            assert_eq!(
                problems,
                [SettingsProblem::Damaged { line: 1 }],
                "{content}"
            );
        }
    }

    #[test]
    fn a_newer_file_is_never_overwritten() {
        let files = FakeFileService::default();
        write(&files, "schema = 4\n");
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, [SettingsProblem::Newer]);
        assert_eq!(store.save(&files, german()), Err(SaveError::Protected));
        assert_eq!(text(&files, FILE), "schema = 4\n");
    }

    #[test]
    fn a_wrong_value_costs_only_its_own_setting() {
        let files = FakeFileService::default();
        write(&files, "schema = 1\nlanguage = 7\ntheme = \"dark\"\n");
        let (store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, [SettingsProblem::WrongValue { name: "language" }]);
        assert_eq!(store.settings().theme.as_deref(), Some("dark"));

        write(
            &files,
            "schema = 1\nscale = -1\n[shortcuts]\nquit = \"Pause\"\nsettings = \"F5\"\n",
        );
        let (store, problems) = SettingsStore::load(&files, folder());
        let expected = ["scale", "shortcuts"].map(|name| SettingsProblem::WrongValue { name });
        assert_eq!(problems, expected);
        let shortcuts = &store.settings().shortcuts;
        assert_eq!(shortcuts.get("settings"), Some(&"F5".parse().ok()));
        assert_eq!(shortcuts.len(), 1);

        write(
            &files,
            "schema = 1\nwindow = 1\n[arrangements]\na = { main = 1 }\nb = {}\n",
        );
        let (store, problems) = SettingsStore::load(&files, folder());
        let expected = ["window", "arrangements"].map(|name| SettingsProblem::WrongValue { name });
        assert_eq!(problems, expected);
        assert!(store.settings().arrangements.keys().eq(["b"]));
    }

    #[test]
    fn entries_of_other_parts_survive_a_save() {
        let files = FakeFileService::default();
        write(&files, "schema = 1\nother = true\n");
        let (mut store, _) = SettingsStore::load(&files, folder());
        store.save(&files, german()).unwrap();
        let (store, _) = SettingsStore::load(&files, folder());
        assert_eq!(store.table.get("other"), Some(&Value::Boolean(true)));
    }
}
