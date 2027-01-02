// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening files and pages of the web with the program that the user chose for them on the platform.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::OpenError;
use spwk_ports_platform::api::Opener;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::WebAddress;

/// Opens files and pages through the launcher of Windows, `open` on macOS and `xdg-open` elsewhere.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeOpener;

impl NativeOpener {
    /// What this service says about itself in the component list.
    pub const DESCRIPTOR: ComponentDescriptor = ComponentDescriptor {
        id: ComponentId::new("platform.open"),
        name: MessageId::new("platform-open-elsewhere"),
        description: MessageId::new("platform-open-elsewhere-description"),
        extension_point: ExtensionPoint::PlatformService,
        origin: Origin::BuiltIn,
    };
}

impl Opener for NativeOpener {
    fn open_file(&self, file: &FileLocation) -> Result<(), OpenError> {
        let path = file.as_path();
        if !path.is_file() {
            return Err(OpenError::NotFound);
        }
        taken(launch_file(path))
    }

    fn open_page(&self, page: &WebAddress) -> Result<(), OpenError> {
        taken(launch_page(page))
    }
}

const fn taken(is_taken: bool) -> Result<(), OpenError> {
    if is_taken {
        Ok(())
    } else {
        Err(OpenError::NotOpened)
    }
}

/// Whether the launcher of Windows started a program for the file.
#[cfg(windows)]
fn launch_file(path: &std::path::Path) -> bool {
    use windows::Storage::StorageFile;
    use windows::System::Launcher;
    use windows::core::HSTRING;

    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path));
    let launched = file
        .and_then(|file| file.join())
        .and_then(|file| Launcher::LaunchFileAsync(&file))
        .and_then(|launched| launched.join());
    launched.unwrap_or(false)
}

/// Whether the launcher of Windows started a program for the page.
#[cfg(windows)]
fn launch_page(page: &WebAddress) -> bool {
    use windows::Foundation::Uri;
    use windows::System::Launcher;
    use windows::core::HSTRING;

    let address = Uri::CreateUri(&HSTRING::from(page.as_str()));
    let launched = address
        .and_then(|address| Launcher::LaunchUriAsync(&address))
        .and_then(|launched| launched.join());
    launched.unwrap_or(false)
}

#[cfg(not(windows))]
fn launch_file(path: &std::path::Path) -> bool {
    launch(path.as_os_str())
}

#[cfg(not(windows))]
fn launch_page(page: &WebAddress) -> bool {
    launch(page.as_str().as_ref())
}

/// Whether the platform's command for opening files and pages reports success.
#[cfg(not(windows))]
fn launch(target: &std::ffi::OsStr) -> bool {
    use std::process::Command;
    use std::process::Stdio;

    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let status = Command::new(program)
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    status.is_ok_and(|status| status.success())
}
#[cfg(test)]
mod tests {
    use spwk_testkit::api::TestFolder;

    use super::*;

    #[test]
    fn a_missing_file_is_not_handed_over() {
        let folder = TestFolder::new();
        let result = NativeOpener.open_file(&folder.location("missing.html"));
        assert_eq!(result, Err(OpenError::NotFound));
    }
}
