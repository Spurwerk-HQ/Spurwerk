// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window that asks which data of the program is deleted (R-NF-15).

use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use spwk_data_root::api::KeptData;
use spwk_data_root::api::Section;
use spwk_l10n::api::Languages;
use spwk_platform_native::api::NativeFileService;
use spwk_platform_native::api::NativeLook;
use spwk_store_settings::api::SettingsStore;
use spwk_ui::api::Preferences;
use spwk_ui::api::RemovalSetup;

use crate::backup_keeper::BackupKeeper;
use crate::backup_work::BackupPlaces;
use crate::command_line::DATA_ROOT;
use crate::command_line::REMOVE_DATA;
use crate::desktop;
use crate::disk_places::DiskPlaces;
use crate::file_chooser_thread::FileChooserThread;
use crate::platform_looks::LookFollower;
use crate::preference_map;
use crate::removal_keeper::RemovalKeeper;
use crate::session::VERSION_NAME;

/// Asks what of `kept` is deleted, if there is anything, and deletes it.
///
/// The window has the bundled languages and themes, because it reads nothing from the data that it
/// deletes but the settings.
pub(crate) fn run(kept: KeptData) -> anyhow::Result<()> {
    if kept.own().is_none() {
        return Ok(());
    }
    let mut looks = LookFollower::start(&NativeLook)?;
    let theme = spwk_theme::api::default_theme()?;
    let other_themes = spwk_theme::api::bundled_themes(&theme)?;
    let documents = spwk_platform_native::api::locate_documents();
    let backups = BackupPlaces::for_removal(kept.clone(), VERSION_NAME);
    looks.wait_for_first();
    let (chooser, connect) = FileChooserThread::for_platform()?;
    let setup = RemovalSetup {
        languages: Languages::bundled()?,
        themes: (theme, other_themes),
        preferences: preferences(&kept),
        removal: Box::new(RemovalKeeper::new(kept)),
        backups: Box::new(BackupKeeper::new(backups)),
        chooser: Box::new(chooser),
        places: Box::new(DiskPlaces::new(&NativeFileService, documents)),
        today: desktop::today,
        looks: Box::new(looks),
    };
    Ok(spwk_ui::api::run_removal(setup, connect)?)
}

/// The language and the look of the user as far as the settings can be read.
fn preferences(kept: &KeptData) -> Preferences {
    let settings = kept.own();
    let settings = settings.and_then(|own| kept.section(&own.folder, Section::Settings));
    settings.map_or_else(Preferences::default, |folder| {
        let (store, _problems) = SettingsStore::load(&NativeFileService, folder);
        let (preferences, _problems) = preference_map::to_preferences(store.settings());
        preferences
    })
}

/// Starts this program again for the window and waits for its end, so that what holds the program,
/// such as the mount of an `AppImage`, lasts as long.
pub(crate) fn open_in_new_process(data_root: Option<&Path>) -> anyhow::Result<()> {
    let mut command = Command::new(env::current_exe()?);
    let _status = command.args(arguments(data_root)).status()?;
    Ok(())
}

fn arguments(data_root: Option<&Path>) -> Vec<OsString> {
    let mut arguments = vec![REMOVE_DATA.into()];
    if let Some(folder) = data_root {
        arguments.extend([DATA_ROOT.into(), folder.as_os_str().to_owned()]);
    }
    arguments
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_line::CommandLine;
    use crate::command_line::Task;

    #[test]
    fn the_new_process_gets_the_same_data_root() {
        let folder = Path::new("a folder");
        let options = CommandLine::parse(arguments(Some(folder))).unwrap();
        assert_eq!(options.task, Task::RemoveData);
        assert_eq!(options.data_root.as_deref(), Some(folder));
        let options = CommandLine::parse(arguments(None)).unwrap();
        assert_eq!(options.data_root, None);
    }
}
