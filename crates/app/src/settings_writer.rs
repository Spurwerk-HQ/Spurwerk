// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the settings on a thread of its own, so that the window never waits for the disk.

use std::io;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::Scope;

use spwk_ports_platform::api::FileService;
use spwk_store_settings::api::SaveError;
use spwk_store_settings::api::Settings;
use spwk_store_settings::api::SettingsStore;
use spwk_ui::api::PreferenceStore;
use spwk_ui::api::Preferences;
use spwk_ui::api::SaveFailure;
use spwk_ui::api::SaveState;

use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::preference_map;

impl Loggable for SaveError {}

/// Hands settings to the thread; the thread writes what is waiting and ends once this is dropped.
#[derive(Debug)]
pub(crate) struct SettingsWriter {
    changes: Sender<Change>,
    results: Receiver<Written>,
    last_change: u64,
    state: SaveState,
}

#[derive(Debug)]
struct Change {
    number: u64,
    settings: Settings,
}

/// What became of a change and of every one before it.
#[derive(Debug)]
struct Written {
    number: u64,
    result: Result<(), SaveError>,
}

impl SettingsWriter {
    /// Begins to write into `store`; `scope` ends only after the last change is written.
    pub(crate) fn start<'scope>(
        scope: &'scope Scope<'scope, '_>,
        files: &'scope (dyn FileService + Sync),
        store: SettingsStore,
        log: &'scope Logger,
    ) -> io::Result<Self> {
        let (changes, waiting) = mpsc::channel();
        let (written, results) = mpsc::channel();
        thread::Builder::new()
            .name("settings".to_owned())
            .spawn_scoped(scope, move || write(files, store, log, &waiting, &written))?;
        Ok(Self {
            changes,
            results,
            last_change: 0,
            state: SaveState::Saved,
        })
    }
}

impl PreferenceStore for SettingsWriter {
    fn save(&mut self, preferences: &Preferences) {
        self.last_change += 1;
        let change = Change {
            number: self.last_change,
            settings: preference_map::to_settings(preferences),
        };
        let sent = self.changes.send(change);
        self.state = match sent {
            Ok(()) => SaveState::Saving,
            Err(_) => SaveState::Failed(SaveFailure::NotWritten),
        };
    }

    fn state(&mut self) -> SaveState {
        let last = self.results.try_iter().last();
        if let Some(written) = last.filter(|written| written.number == self.last_change) {
            self.state = match written.result {
                Ok(()) => SaveState::Saved,
                Err(SaveError::Protected) => SaveState::Failed(SaveFailure::Protected),
                Err(_) => SaveState::Failed(SaveFailure::NotWritten),
            };
        }
        self.state
    }
}

/// Writes the newest waiting change until no more can come.
fn write(
    files: &dyn FileService,
    mut store: SettingsStore,
    log: &Logger,
    waiting: &Receiver<Change>,
    written: &Sender<Written>,
) {
    while let Ok(change) = waiting.recv() {
        let Change { number, settings } = waiting.try_iter().last().unwrap_or(change);
        let result = store.save(files, settings);
        if let Err(error) = &result {
            log.record(Event::warning("settings", "not saved").with_cause(error));
        }
        // The window that would show the result may be gone.
        let _received = written.send(Written { number, result });
    }
}

#[cfg(test)]
mod tests {
    use spwk_platform_native::api::NativeFileService;
    use spwk_testkit::api::TestFolder;
    use spwk_ui::api::UiScale;

    use super::*;

    fn scaled(percent: u16) -> Preferences {
        Preferences {
            scale: UiScale::from_percent(percent).unwrap(),
            ..Preferences::default()
        }
    }

    #[test]
    fn the_last_change_is_written_before_the_program_ends() {
        let folder = TestFolder::new();
        let place = folder.location("");
        let log = Logger::silent();
        thread::scope(|scope| {
            let (store, _) = SettingsStore::load(&NativeFileService, place.clone());
            let mut writer = SettingsWriter::start(scope, &NativeFileService, store, &log).unwrap();
            for percent in 101..=150 {
                writer.save(&scaled(percent));
            }
        });
        let (store, _) = SettingsStore::load(&NativeFileService, place);
        assert_eq!(store.settings().scale, Some(150));
    }

    #[test]
    fn tells_when_nothing_was_written() {
        let folder = TestFolder::new();
        let place = folder.location("");
        std::fs::write(place.join("settings.toml").as_path(), "schema = 99\n").unwrap();
        let log = Logger::silent();
        thread::scope(|scope| {
            let (store, _) = SettingsStore::load(&NativeFileService, place);
            let mut writer = SettingsWriter::start(scope, &NativeFileService, store, &log).unwrap();
            assert_eq!(writer.state(), SaveState::Saved);
            writer.save(&scaled(125));
            while writer.state() == SaveState::Saving {
                thread::yield_now();
            }
            assert_eq!(writer.state(), SaveState::Failed(SaveFailure::Protected));
        });
    }
}
