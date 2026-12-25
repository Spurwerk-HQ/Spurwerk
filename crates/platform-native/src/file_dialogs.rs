// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs for files of the platform.

#[cfg(target_os = "linux")]
mod portal;
#[cfg(not(target_os = "linux"))]
mod system_dialog;

use raw_window_handle::HasDisplayHandle;
use raw_window_handle::HasWindowHandle;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;

#[cfg(target_os = "linux")]
use self::portal::Portal as Dialog;
#[cfg(not(target_os = "linux"))]
use self::system_dialog::SystemDialog as Dialog;
use crate::file_offer::FileOffer;
use crate::file_offer::Settled;
use crate::file_offer::settle;

/// Shows the dialogs for files of Windows and macOS, and those of the desktop portal on Linux.
#[derive(Clone, Debug)]
pub struct FileDialogs {
    dialog: Dialog,
}

impl FileDialogs {
    /// What this service says about itself in the component list.
    pub const DESCRIPTOR: ComponentDescriptor = ComponentDescriptor {
        id: ComponentId::new("platform.choose-file"),
        name: MessageId::new("platform-choose-file"),
        description: MessageId::new("platform-choose-file-description"),
        extension_point: ExtensionPoint::PlatformService,
        origin: Origin::BuiltIn,
    };

    /// The dialogs that belong to `window` and stay in front of it.
    #[must_use]
    pub fn new(window: &(impl HasWindowHandle + HasDisplayHandle)) -> Self {
        Self {
            dialog: Dialog::new(window),
        }
    }

    /// Asks the user and waits for the answer, so it must not be called on the thread of the
    /// window.
    #[must_use]
    pub fn choose(&self, question: &FileQuestion) -> FileAnswer {
        let mut offer = FileOffer::new(question);
        loop {
            match self.dialog.show(question, &offer) {
                Err(answer) => return answer,
                Ok(path) => match settle(question, &path) {
                    Settled::Chosen(file) => return FileAnswer::Chosen(file),
                    Settled::AskAgain(next) => offer = next,
                },
            }
        }
    }
}
