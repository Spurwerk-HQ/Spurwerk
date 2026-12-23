// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The data root of an installation on each platform (04 §8.1).

use std::path::PathBuf;

use spwk_ports_platform::api::LocateError;

/// The folder `Spurwerk` in the known folder for local application data.
#[cfg(windows)]
pub(crate) fn find() -> Result<PathBuf, LocateError> {
    use windows::Storage::UserDataPaths;

    let local = UserDataPaths::GetDefault().and_then(|paths| paths.LocalAppData());
    let Ok(local) = local else {
        return Err(LocateError::NoDefault);
    };
    Ok(PathBuf::from(local.to_os_string()).join("Spurwerk"))
}

/// The folder named after the bundle in the user's Application Support.
#[cfg(target_os = "macos")]
pub(crate) fn find() -> Result<PathBuf, LocateError> {
    let home = std::env::home_dir().ok_or(LocateError::NoDefault)?;
    Ok(home.join("Library/Application Support/org.spurwerk.spurwerk"))
}

/// The folder `spurwerk` where the XDG Base Directory Specification puts user data.
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn find() -> Result<PathBuf, LocateError> {
    let data_home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    in_data_home(data_home, std::env::home_dir()).ok_or(LocateError::NoDefault)
}

/// Ignores a relative `XDG_DATA_HOME`, as the specification asks for.
#[cfg(not(any(windows, target_os = "macos")))]
fn in_data_home(data_home: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let data_home = data_home
        .filter(|folder| folder.is_absolute())
        .or_else(|| Some(home?.join(".local/share")))?;
    Some(data_home.join("spurwerk"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn is_in_the_local_application_data() {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
        assert_eq!(find(), Ok(local.join("Spurwerk")));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn is_in_application_support() {
        let folder = find().unwrap();
        assert!(folder.ends_with("Library/Application Support/org.spurwerk.spurwerk"));
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn follows_the_xdg_base_directories() {
        let home = Some(PathBuf::from("/home/user"));
        let flatpak = PathBuf::from("/home/user/.var/app/org.spurwerk.spurwerk/data");
        let expected = Some(flatpak.join("spurwerk"));
        assert_eq!(in_data_home(Some(flatpak), home.clone()), expected);
        let expected = Some(PathBuf::from("/home/user/.local/share/spurwerk"));
        assert_eq!(in_data_home(None, home.clone()), expected);
        assert_eq!(in_data_home(Some("data".into()), home), expected);
        assert_eq!(in_data_home(None, None), None);
    }
}
