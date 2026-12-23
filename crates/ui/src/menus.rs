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
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Platform;

use crate::command::Command;
use crate::docking::full_screen::ScreenState;
use crate::key_map::KeyMap;
use crate::shortcut_text;
use crate::workspace::Workspace;

/// Describes the menus in the language of `translator`, with `shown` as the current workspace
/// and the main window in the state `screen`.
pub(crate) fn describe(
    translator: &Translator,
    platform: Platform,
    key_map: &KeyMap,
    shown: Workspace,
    screen: ScreenState,
) -> Vec<Menu> {
    let item = |command: Command| {
        let mark = match command {
            Command::Show(workspace) if workspace == shown => ItemMark::Radio(Marked::Yes),
            Command::Show(_) => ItemMark::Radio(Marked::No),
            Command::FullScreen | Command::Settings | Command::Guide | Command::Quit => {
                ItemMark::None
            }
        };
        let keys = key_map.shortcut(command);
        MenuEntry::Item(MenuItem {
            command: command.id(),
            label: match command {
                Command::FullScreen => screen.command_label(translator),
                Command::Show(_) | Command::Settings | Command::Guide | Command::Quit => {
                    command.label(translator, platform)
                }
            },
            shortcut: keys.map(|keys| ItemShortcut {
                keys,
                text: shortcut_text::text(keys, platform, translator),
            }),
            mark,
            availability: Availability::Available,
        })
    };
    let commands = key_map.commands().iter().copied();
    let workspaces = commands.filter(|command| matches!(command, Command::Show(_)));
    vec![
        Menu {
            title: translator.text(MessageId::new("menu-file")).into_owned(),
            entries: vec![
                item(Command::Settings),
                MenuEntry::Separator,
                item(Command::Quit),
            ],
        },
        Menu {
            title: translator.text(MessageId::new("menu-view")).into_owned(),
            entries: workspaces
                .map(item)
                .chain([MenuEntry::Separator, item(Command::FullScreen)])
                .collect(),
        },
        Menu {
            title: translator.text(MessageId::new("menu-help")).into_owned(),
            entries: vec![item(Command::Guide)],
        },
    ]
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
            let menus = describe(
                &translator,
                platform,
                &key_map,
                Workspace::Plan,
                ScreenState::Normal,
            );
            let entries = menus.iter().flat_map(|menu| &menu.entries);
            let items = entries.filter_map(|entry| match entry {
                MenuEntry::Item(item) => Some(item.command),
                MenuEntry::Separator | _ => None,
            });
            assert_eq!(items.collect::<BTreeSet<_>>(), expected, "{platform:?}");
        }
    }
}
