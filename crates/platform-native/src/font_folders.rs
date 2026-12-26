// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where each platform keeps its fonts.

use std::env;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;

/// The folders with the fonts of the system and of the user, which need not exist.
#[must_use]
pub fn locate_fonts() -> Vec<FileLocation> {
    let folders = find().into_iter().filter(|folder| folder.is_absolute());
    folders.map(FileLocation::new).collect()
}

#[cfg(windows)]
fn find() -> Vec<PathBuf> {
    let system = env::var_os("SystemRoot").map(|root| PathBuf::from(root).join("Fonts"));
    let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let user = local.map(|local| local.join(r"Microsoft\Windows\Fonts"));
    [system, user].into_iter().flatten().collect()
}

#[cfg(target_os = "macos")]
fn find() -> Vec<PathBuf> {
    let system = ["/System/Library/Fonts", "/Library/Fonts"].map(PathBuf::from);
    let user = env::home_dir().map(|home| home.join("Library/Fonts"));
    system.into_iter().chain(user).collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn find() -> Vec<PathBuf> {
    in_data_folders(
        env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        env::var_os("XDG_DATA_DIRS").map(|folders| env::split_paths(&folders).collect()),
        env::home_dir(),
    )
}

/// The folder `fonts` in every data folder of the XDG Base Directory Specification, and the older
/// `~/.fonts`.
#[cfg(not(any(windows, target_os = "macos")))]
fn in_data_folders(
    data_home: Option<PathBuf>,
    data_dirs: Option<Vec<PathBuf>>,
    home: Option<PathBuf>,
) -> Vec<PathBuf> {
    let own = data_home.or_else(|| Some(home.as_ref()?.join(".local/share")));
    let shared = data_dirs.filter(|folders| !folders.is_empty());
    let shared = shared.unwrap_or_else(|| {
        ["/usr/local/share", "/usr/share"]
            .map(PathBuf::from)
            .to_vec()
    });
    let folders = own.into_iter().chain(shared).map(|data| data.join("fonts"));
    let old = home.map(|home| home.join(".fonts"));
    folders.chain(old).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn the_system_has_fonts() {
        let folders = locate_fonts();
        assert!(folders.iter().any(|folder| folder.as_path().is_dir()));
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn follows_the_xdg_base_directories() {
        let home = Some(PathBuf::from("/home/user"));
        let paths = |folders: &[&str]| folders.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(
            in_data_folders(None, None, home.clone()),
            paths(&[
                "/home/user/.local/share/fonts",
                "/usr/local/share/fonts",
                "/usr/share/fonts",
                "/home/user/.fonts",
            ])
        );
        let flatpak = in_data_folders(Some("/data".into()), Some(paths(&["/run/host"])), None);
        assert_eq!(flatpak, paths(&["/data/fonts", "/run/host/fonts"]));
    }
}
