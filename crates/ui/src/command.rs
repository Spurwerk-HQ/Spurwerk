// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands of the workbench.

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Modifiers;
use spwk_ports_platform::api::Shortcut;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Platform;

use crate::docking::full_screen::ScreenState;
use crate::workspace::Workspace;

/// Something the user can tell the workbench to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Command {
    /// Shows a workspace.
    Show(Workspace),
    /// Lets the window fill a monitor, or ends that.
    FullScreen,
    /// Opens the settings.
    Settings,
    /// Opens the user guide.
    Guide,
    /// Ends the program.
    Quit,
}

const PRIMARY: Modifiers = Modifiers {
    primary: true,
    shift: false,
    alt: false,
};
const ALT: Modifiers = Modifiers {
    primary: false,
    shift: false,
    alt: true,
};

impl Command {
    /// Every command of a workbench with these workspaces.
    pub(crate) fn all(workspaces: &[Workspace]) -> Vec<Self> {
        let shown = workspaces.iter().copied().map(Self::Show);
        shown
            .chain([Self::FullScreen, Self::Settings, Self::Guide, Self::Quit])
            .collect()
    }

    /// The ID under which menus and settings know the command.
    pub(crate) const fn id(self) -> CommandId {
        CommandId::new(match self {
            Self::Show(Workspace::Plan) => "workspace-plan",
            Self::Show(Workspace::Simulate) => "workspace-simulate",
            Self::Show(Workspace::Build) => "workspace-build",
            Self::Show(Workspace::Manage) => "workspace-manage",
            Self::Show(Workspace::Operate) => "workspace-operate",
            Self::FullScreen => "full-screen",
            Self::Settings => "settings",
            Self::Guide => "guide",
            Self::Quit => "quit",
        })
    }

    /// The name of the command in menus and in the list of shortcuts.
    pub(crate) fn label(self, translator: &Translator, platform: Platform) -> String {
        match self {
            Self::Show(workspace) => translator.text(workspace.descriptor().name).into_owned(),
            Self::FullScreen => ScreenState::Normal.command_label(translator),
            Self::Settings => {
                let platform = Arguments::new().text("platform", platform_name(platform));
                translator.text_with(MessageId::new("command-settings"), &platform)
            }
            Self::Guide => translator
                .text(MessageId::new("command-guide"))
                .into_owned(),
            Self::Quit => translator.text(MessageId::new("command-quit")).into_owned(),
        }
    }

    /// The keys that start the command unless the user changes them (design system 13 §2).
    pub(crate) fn default_shortcut(self, platform: Platform) -> Option<Shortcut> {
        let (modifiers, key) = match (self, platform) {
            (Self::Show(workspace), _) => (PRIMARY, digit(workspace)),
            (Self::FullScreen, Platform::Windows | Platform::Linux) => {
                (Modifiers::default(), Key::F11)
            }
            (Self::Guide, Platform::Windows | Platform::Linux) => (Modifiers::default(), Key::F1),
            (Self::FullScreen | Self::Guide, Platform::MacOs)
            | (Self::Settings, Platform::Windows) => {
                return None;
            }
            (Self::Settings, Platform::MacOs | Platform::Linux) => (PRIMARY, Key::Comma),
            (Self::Quit, Platform::Windows) => (ALT, Key::F4),
            (Self::Quit, Platform::MacOs | Platform::Linux) => (PRIMARY, Key::Q),
        };
        Shortcut::new(modifiers, key).ok()
    }
}

/// The digit that stands for the place of a workspace in the full program.
const fn digit(workspace: Workspace) -> Key {
    match workspace {
        Workspace::Plan => Key::Digit1,
        Workspace::Simulate => Key::Digit2,
        Workspace::Build => Key::Digit3,
        Workspace::Manage => Key::Digit4,
        Workspace::Operate => Key::Digit5,
    }
}

/// The platform as messages select by it.
pub(crate) const fn platform_name(platform: Platform) -> &'static str {
    match platform {
        Platform::Windows => "windows",
        Platform::MacOs => "macos",
        Platform::Linux => "linux",
    }
}
