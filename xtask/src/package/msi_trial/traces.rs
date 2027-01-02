// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an installer or a program leaves on a computer after the uninstall (ADR-0015 rule 9).

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

/// Folders in the data of the user into which Windows and its programs write at any time, and
/// Firefox, which runs a task in the background once a day.
const BUSY_FOLDERS: [&str; 5] = [
    "ConnectedDevicesPlatform",
    "Microsoft",
    "Mozilla",
    "Packages",
    "Temp",
];
/// Keys that others write at any time, with those below them: the same task of Firefox, and Windows
/// when it installs or updates a Store app.
const BUSY_KEYS: [&str; 4] = [
    r"HKEY_CURRENT_USER\Software\Mozilla",
    r"HKEY_CURRENT_USER\Software\Classes\Extensions",
    r"HKEY_CURRENT_USER\Software\Classes\Local Settings",
    r"HKEY_CURRENT_USER\Software\Classes\PackagedCom",
];
/// How the keys begin that Windows names after a Store app: its file types, and the URI schemes of
/// Microsoft's own apps.
const STORE_APP_KEYS: [&str; 2] = [
    r"HKEY_CURRENT_USER\Software\Classes\AppX",
    r"HKEY_CURRENT_USER\Software\Classes\ms-",
];
/// What the `PATH` helper keeps on purpose (ADR-0043 rule 4) ends like this.
const JOURNAL: &str = "-Installer";
/// How `reg` begins the line of a key.
const KEY_PREFIX: &str = "HKEY_";

/// Every file and folder below `folder`, but not what lies in its busy folders or in `data`.
///
/// Links are not followed. What disappears meanwhile or what Windows keeps from the user is left
/// out.
pub(super) fn files(folder: &Path, data: &Path) -> io::Result<BTreeSet<String>> {
    let is_left_out =
        |path: &Path| path == data || BUSY_FOLDERS.iter().any(|busy| path == folder.join(busy));
    let mut found = BTreeSet::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(current) = folders.pop() {
        for (path, is_folder) in entries(&current)? {
            if is_left_out(&path) {
                continue;
            }
            found.insert(path.display().to_string());
            if is_folder {
                folders.push(path);
            }
        }
    }
    Ok(found)
}

fn entries(folder: &Path) -> io::Result<Vec<(PathBuf, bool)>> {
    let read = || {
        fs::read_dir(folder)?
            .map(|entry| {
                let entry = entry?;
                Ok((entry.path(), entry.file_type()?.is_dir()))
            })
            .collect::<io::Result<_>>()
    };
    match read() {
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::NotFound | ErrorKind::PermissionDenied
            ) =>
        {
            Ok(Vec::new())
        }
        entries => entries,
    }
}

/// The keys that `reg query` lists in `output`.
pub(super) fn keys(output: &str) -> BTreeSet<String> {
    let lines = output.lines().map(str::trim_end);
    let is_busy = |line: &str| {
        let is_below = |key: &str| {
            let below = line.strip_prefix(key);
            below.is_some_and(|below| below.is_empty() || below.starts_with('\\'))
        };
        BUSY_KEYS.iter().any(|key| is_below(key))
            || STORE_APP_KEYS.iter().any(|start| line.starts_with(start))
    };
    let keys = lines.filter(|line| line.starts_with(KEY_PREFIX) && !line.ends_with(JOURNAL));
    let keys = keys.filter(|line| !is_busy(line));
    keys.map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::process;

    use super::*;

    #[test]
    fn only_what_nobody_else_writes_counts() {
        let root = env::temp_dir().join(format!("spwk-traces-{}", process::id()));
        for name in [
            "Temp/a",
            "Mozilla/Firefox",
            "Spurwerk/settings",
            "Programs/Spurwerk/a",
        ] {
            fs::create_dir_all(root.join(name)).unwrap();
        }
        let found = files(&root, &root.join("Spurwerk"));
        fs::remove_dir_all(&root).unwrap();
        let expected = ["Programs", "Programs/Spurwerk", "Programs/Spurwerk/a"];
        let path = |name: &str| {
            let path: PathBuf = root.join(name).components().collect();
            path.display().to_string()
        };
        assert_eq!(found.unwrap(), expected.map(path).into());
    }

    #[test]
    fn a_folder_that_is_gone_is_empty() {
        assert_eq!(
            files(Path::new("no such folder"), Path::new("")).unwrap(),
            [].into()
        );
    }

    #[test]
    fn keys_of_other_programs_do_not_count() {
        let output = "HKEY_CURRENT_USER\\Software\\Mozilla\r\n\
                      HKEY_CURRENT_USER\\Software\\Mozilla\\Firefox\r\n\
                      HKEY_CURRENT_USER\\Software\\MozillaLike\r\n";
        assert_eq!(
            keys(output),
            ["HKEY_CURRENT_USER\\Software\\MozillaLike".to_owned()].into()
        );
    }

    #[test]
    fn what_windows_registers_for_a_store_app_does_not_count() {
        let classes = r"HKEY_CURRENT_USER\Software\Classes";
        let of_store_apps = [
            r"AppX0123abcd\Shell\open",
            r"Extensions\ContractId\Windows.BackgroundTasks\PackageId\Some.App_1.0",
            r"Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel",
            r"PackagedCom\Package\Some.App_1.0",
            "ms-someapp",
        ];
        for key in of_store_apps {
            assert_eq!(keys(&format!("{classes}\\{key}")), [].into(), "{key}");
        }
        for key in [".spwk", r"Spurwerk.Project\shell", "PackagedComLike"] {
            let line = format!("{classes}\\{key}");
            assert_eq!(keys(&line), [line.clone()].into(), "{key}");
        }
    }

    #[test]
    fn the_journal_is_no_leftover() {
        let output = "\r\nHKEY_CURRENT_USER\\Software\\Spurwerk\r\n    Name    REG_SZ    x\r\n\
                      HKEY_CURRENT_USER\\Software\\Spurwerk-Installer\r\n";
        assert_eq!(
            keys(output),
            ["HKEY_CURRENT_USER\\Software\\Spurwerk".to_owned()].into()
        );
    }
}
