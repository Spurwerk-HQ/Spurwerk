// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menus, from which a window or the platform draws its menu bar (ADR-0056).

use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::ItemShortcut;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_ports_platform::api::PlatformAction;
use spwk_ports_platform::api::PlatformItem;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Platform;

use crate::command::Command;
use crate::docking::full_screen::ScreenState;
use crate::key_map::KeyMap;
use crate::project_desk::ProjectState;
use crate::project_flow::FileCommand;
use crate::project_text;
use crate::shortcut_text;
use crate::workbench::TITLE;
use crate::workspace::Workspace;

/// What the menus show besides their commands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuState<'a> {
    /// The current workspace.
    pub(crate) shown: Workspace,
    /// The state of the main window.
    pub(crate) screen: ScreenState,
    pub(crate) project: &'a ProjectState,
    pub(crate) reach: MenuReach,
}

/// What the menus of the platform can start, which stay in reach while a dialog is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuReach {
    /// Every command and its shortcut.
    Everything,
    /// The commands that work over a dialog; the dialog gets every key.
    BehindDialog,
}

impl MenuReach {
    pub(crate) fn allows(self, command: Command) -> bool {
        self == Self::Everything || matches!(command, Command::Guide | Command::Quit)
    }
}

/// Describes the menus in the language of `translator`.
pub(crate) fn describe(
    translator: &Translator,
    platform: Platform,
    key_map: &KeyMap,
    state: MenuState<'_>,
) -> Vec<Menu> {
    let item = |command: Command| {
        let keys = key_map.shortcut(command);
        let keys = keys.filter(|_| state.reach == MenuReach::Everything);
        MenuEntry::Item(MenuItem {
            command: command.id(),
            label: label(command, translator, platform, state),
            shortcut: keys.map(|keys| ItemShortcut {
                keys,
                text: shortcut_text::text(keys, platform, translator),
            }),
            mark: match command {
                Command::Show(workspace) if workspace == state.shown => {
                    ItemMark::Radio(Marked::Yes)
                }
                Command::Show(_) => ItemMark::Radio(Marked::No),
                Command::File(_)
                | Command::Undo
                | Command::Redo
                | Command::FullScreen
                | Command::Settings
                | Command::Guide
                | Command::Quit => ItemMark::None,
            },
            availability: if command.is_available(state.project) && state.reach.allows(command) {
                Availability::Available
            } else {
                Availability::Unavailable
            },
        })
    };
    let menu = |title: MessageId, entries: Vec<MenuEntry>| Menu {
        title: translator.text(title).into_owned(),
        entries,
    };
    let commands = key_map.commands().iter().copied();
    let workspaces = commands.filter(|command| matches!(command, Command::Show(_)));
    let mut file = vec![
        item(Command::File(FileCommand::New)),
        item(Command::File(FileCommand::Open)),
        MenuEntry::Separator,
        item(Command::File(FileCommand::Save)),
        item(Command::File(FileCommand::SaveAs)),
    ];
    let mut menus = Vec::new();
    if platform == Platform::MacOs {
        menus.push(program_menu(translator, item));
    } else {
        file.extend([
            MenuEntry::Separator,
            item(Command::Settings),
            MenuEntry::Separator,
            item(Command::Quit),
        ]);
    }
    menus.extend([
        menu(MessageId::new("menu-file"), file),
        menu(
            MessageId::new("menu-edit"),
            vec![item(Command::Undo), item(Command::Redo)],
        ),
        menu(
            MessageId::new("menu-view"),
            workspaces
                .map(item)
                .chain([MenuEntry::Separator, item(Command::FullScreen)])
                .collect(),
        ),
        menu(MessageId::new("menu-help"), vec![item(Command::Guide)]),
    ]);
    menus
}

/// The menu that macOS calls by the name of the program.
fn program_menu(translator: &Translator, item: impl Fn(Command) -> MenuEntry) -> Menu {
    let platform_item = |action, label: MessageId| {
        MenuEntry::Platform(PlatformItem {
            action,
            label: translator.text(label).into_owned(),
        })
    };
    Menu {
        title: TITLE.to_owned(),
        entries: vec![
            item(Command::Settings),
            MenuEntry::Separator,
            platform_item(PlatformAction::Hide, MessageId::new("menu-hide")),
            platform_item(
                PlatformAction::HideOthers,
                MessageId::new("menu-hide-others"),
            ),
            platform_item(PlatformAction::ShowAll, MessageId::new("menu-show-all")),
            MenuEntry::Separator,
            item(Command::Quit),
        ],
    }
}

/// The name of a command, which can tell what it does in this state.
fn label(
    command: Command,
    translator: &Translator,
    platform: Platform,
    state: MenuState<'_>,
) -> String {
    match command {
        Command::FullScreen => state.screen.command_label(translator),
        Command::Undo => project_text::undo_label(state.project.undo, translator),
        Command::Redo => project_text::redo_label(state.project.redo, translator),
        Command::File(_)
        | Command::Show(_)
        | Command::Settings
        | Command::Guide
        | Command::Quit => command.label(translator, platform),
    }
}
#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::preferences::ShortcutChanges;

    #[test]
    fn every_command_of_the_key_map_is_in_a_menu() {
        let languages = spwk_l10n::api::Languages::bundled().unwrap();
        let translator = Translator::new(&languages, "de-DE").unwrap();
        for platform in [Platform::Windows, Platform::MacOs, Platform::Linux] {
            let commands = Command::all(&Workspace::ALL);
            let expected: BTreeSet<_> = commands.iter().map(|command| command.id()).collect();
            let key_map = KeyMap::new(platform, commands, ShortcutChanges::new());
            let state = MenuState {
                shown: Workspace::Plan,
                screen: ScreenState::Normal,
                project: &ProjectState::default(),
                reach: MenuReach::Everything,
            };
            let menus = describe(&translator, platform, &key_map, state);
            let entries = menus.iter().flat_map(|menu| &menu.entries);
            let items = entries.filter_map(|entry| match entry {
                MenuEntry::Item(item) => Some(item.command),
                MenuEntry::Separator | MenuEntry::Platform(_) | _ => None,
            });
            assert_eq!(items.collect::<BTreeSet<_>>(), expected, "{platform:?}");
        }
    }
}
