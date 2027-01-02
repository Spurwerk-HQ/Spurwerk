// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening files with the program that the user chose for them on the platform.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileOpener;
use spwk_ports_platform::api::OpenError;
use spwk_shared_kernel::api::MessageId;

/// Opens files through the launcher of Windows, `open` on macOS and `xdg-open` elsewhere.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeFileOpener;

impl NativeFileOpener {
    /// What this service says about itself in the component list.
    pub const DESCRIPTOR: ComponentDescriptor = ComponentDescriptor {
        id: ComponentId::new("platform.open"),
        name: MessageId::new("platform-open"),
        description: MessageId::new("platform-open-description"),
        extension_point: ExtensionPoint::PlatformService,
        origin: Origin::BuiltIn,
    };
}

impl FileOpener for NativeFileOpener {
    fn open(&self, file: &FileLocation) -> Result<(), OpenError> {
        let path = file.as_path();
        if !path.is_file() {
            return Err(OpenError::NotFound);
        }
        if launch(path) {
            Ok(())
        } else {
            Err(OpenError::NotOpened)
        }
    }
}

/// Whether the launcher of Windows started a program for the file.
#[cfg(windows)]
fn launch(path: &std::path::Path) -> bool {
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

/// Whether the platform's command for opening files reports success.
#[cfg(not(windows))]
fn launch(path: &std::path::Path) -> bool {
    use std::process::Command;
    use std::process::Stdio;

    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let status = Command::new(program)
        .arg(path)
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
        let result = NativeFileOpener.open(&folder.location("missing.html"));
        assert_eq!(result, Err(OpenError::NotFound));
    }
}
