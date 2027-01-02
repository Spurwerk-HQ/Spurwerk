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
use spwk_ui_canvas::api::GridDots;
use spwk_ui_canvas::api::GridSnap;
use spwk_ui_canvas::api::Tool;
use spwk_ui_kit::api::Platform;

use crate::arrange_command::ArrangeCommand;
use crate::collection_text;
use crate::command::Command;
use crate::drawing_command::DrawingCommand;
use crate::key_map::KeyMap;
use crate::menu_reach::MenuReach;
use crate::plan_command::PlanCommand;
use crate::project_flow::FileCommand;
use crate::project_text;
use crate::shortcut_text;
use crate::situation::Situation;
use crate::tool_command::DRAWING_TOOLS;
use crate::tool_command::MEASURING_TOOLS;
use crate::track_command::TrackCommand;
use crate::workbench::TITLE;

/// The menu for files; between its groups stands nothing.
const FILE_MENU: [Option<Command>; 20] = [
    Some(Command::File(FileCommand::New)),
    Some(Command::File(FileCommand::Open)),
    Some(Command::File(FileCommand::Versions)),
    Some(Command::File(FileCommand::Projects)),
    Some(Command::File(FileCommand::Close)),
    None,
    Some(Command::File(FileCommand::Save)),
    Some(Command::File(FileCommand::SaveAs)),
    Some(Command::File(FileCommand::Export)),
    None,
    Some(Command::File(FileCommand::SaveCollection)),
    Some(Command::File(FileCommand::CollectionVersions)),
    None,
    Some(Command::File(FileCommand::ImportLayout)),
    Some(Command::File(FileCommand::ImportVehicles)),
    Some(Command::File(FileCommand::ImportParts)),
    Some(Command::File(FileCommand::DataSets)),
    Some(Command::File(FileCommand::Prices)),
    Some(Command::UpdateArticles),
    Some(Command::ProjectSettings),
];

/// Describes the menus in the language of `translator`.
pub(crate) fn describe(
    translator: &Translator,
    platform: Platform,
    key_map: &KeyMap,
    state: Situation<'_>,
    reach: MenuReach,
) -> Vec<Menu> {
    let item = |command: Command| {
        let keys = key_map.shortcut(command);
        let keys = keys.filter(|keys| reach.leaves(*keys));
        MenuEntry::Item(MenuItem {
            command: command.id(),
            label: label(command, translator, platform, state),
            shortcut: keys.map(|keys| ItemShortcut {
                keys,
                text: shortcut_text::text(keys, platform, translator),
            }),
            mark: mark(command, state),
            availability: if command.is_available(&state) && reach.allows(command) {
                Availability::Available
            } else {
                Availability::Unavailable
            },
        })
    };
    let entry = |command: Option<Command>| command.map_or(MenuEntry::Separator, item);
    let menu = |title: MessageId, entries: Vec<MenuEntry>| Menu {
        title: translator.text(title).into_owned(),
        entries,
    };
    let commands = key_map.commands().iter().copied();
    let workspaces = commands.filter(|command| matches!(command, Command::Show(_)));
    let mut file: Vec<_> = FILE_MENU.map(entry).into();
    let mut menus = Vec::new();
    if platform == Platform::MacOs {
        menus.push(program_menu(translator, item));
    } else {
        file.extend([
            item(Command::Settings),
            MenuEntry::Separator,
            item(Command::Quit),
        ]);
    }
    menus.extend([
        menu(MessageId::new("menu-file"), file),
        menu(
            MessageId::new("menu-edit"),
            [
                item(Command::Undo),
                item(Command::Redo),
                MenuEntry::Separator,
            ]
            .into_iter()
            .chain(PlanCommand::SELECTIONS.map(Command::Plan).map(item))
            .chain([MenuEntry::Separator])
            .chain(PlanCommand::EDITS.map(Command::Plan).map(item))
            .collect(),
        ),
        menu(
            MessageId::new("menu-track"),
            Tool::TRACK
                .map(Command::Use)
                .into_iter()
                .map(item)
                .chain([MenuEntry::Separator])
                .chain(TrackCommand::ADDITIONS.map(Command::Track).map(item))
                .chain([MenuEntry::Separator])
                .chain(TrackCommand::TURNS.map(Command::Track).map(item))
                .chain([MenuEntry::Separator])
                .chain(ArrangeCommand::ALL.map(Command::Arrange).map(item))
                .chain([MenuEntry::Separator])
                .chain(TrackCommand::JOINTS.map(Command::Track).map(item))
                .collect(),
        ),
        menu(
            MessageId::new("menu-drawing"),
            DRAWING_TOOLS
                .map(Command::Use)
                .into_iter()
                .map(item)
                .chain([MenuEntry::Separator])
                .chain(MEASURING_TOOLS.map(Command::Use).map(item))
                .chain([MenuEntry::Separator])
                .chain(DrawingCommand::ALL.map(Command::Drawing).map(item))
                .collect(),
        ),
        menu(
            MessageId::new("menu-view"),
            workspaces
                .map(item)
                .chain([MenuEntry::Separator])
                .chain(PlanCommand::VIEWS.map(Command::Plan).map(item))
                .chain([MenuEntry::Separator])
                .chain(PlanCommand::MARKS.map(Command::Plan).map(item))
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

/// Whether the state that a command stands for holds.
fn mark(command: Command, state: Situation<'_>) -> ItemMark {
    match command {
        Command::Show(workspace) if workspace == state.shown => ItemMark::Radio(Marked::Yes),
        Command::Use(tool) => ItemMark::Radio(Marked::when(tool == state.tool)),
        Command::Plan(PlanCommand::SnapToGrid) => {
            ItemMark::Check(Marked::when(state.grid.snap == GridSnap::On))
        }
        Command::Plan(PlanCommand::ShowGrid) => {
            ItemMark::Check(Marked::when(state.grid.dots == GridDots::Shown))
        }
        Command::Plan(PlanCommand::Show(overlay)) => {
            ItemMark::Check(Marked::when(state.overlay == Some(overlay)))
        }
        Command::Show(_) => ItemMark::Radio(Marked::No),
        Command::File(_)
        | Command::UpdateArticles
        | Command::ProjectSettings
        | Command::Undo
        | Command::Redo
        | Command::Plan(_)
        | Command::Track(_)
        | Command::Drawing(_)
        | Command::Arrange(_)
        | Command::FullScreen
        | Command::Settings
        | Command::Guide
        | Command::Quit => ItemMark::None,
    }
}

/// The name of a command, which can tell what it does in this state.
fn label(
    command: Command,
    translator: &Translator,
    platform: Platform,
    state: Situation<'_>,
) -> String {
    match command {
        Command::FullScreen => state.screen.command_label(translator),
        Command::Undo if state.edits_collection() => {
            collection_text::undo_label(state.project.collection.undo, translator)
        }
        Command::Redo if state.edits_collection() => {
            collection_text::redo_label(state.project.collection.redo, translator)
        }
        Command::Undo => project_text::undo_label(state.project.undo, translator),
        Command::Redo => project_text::redo_label(state.project.redo, translator),
        Command::File(_)
        | Command::UpdateArticles
        | Command::ProjectSettings
        | Command::Plan(_)
        | Command::Use(_)
        | Command::Track(_)
        | Command::Drawing(_)
        | Command::Arrange(_)
        | Command::Show(_)
        | Command::Settings
        | Command::Guide
        | Command::Quit => command.label(translator, platform),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use spwk_ui_canvas::api::GridView;
    use spwk_ui_canvas::api::Selection;

    use super::*;
    use crate::clipboard::Clipboard;
    use crate::docking::full_screen::ScreenState;
    use crate::preferences::ShortcutChanges;
    use crate::project_desk::ProjectState;
    use crate::situation::Abilities;
    use crate::situation::Ability;
    use crate::situation::HandState;
    use crate::workspace::Workspace;

    #[test]
    fn every_command_of_the_key_map_is_in_a_menu() {
        let languages = spwk_l10n::api::Languages::bundled().unwrap();
        let translator = Translator::new(&languages, "de-DE").unwrap();
        for platform in [Platform::Windows, Platform::MacOs, Platform::Linux] {
            let commands = Command::all(&Workspace::ALL);
            let expected: BTreeSet<_> = commands.iter().map(|command| command.id()).collect();
            let key_map = KeyMap::new(platform, commands, ShortcutChanges::new());
            let state = Situation {
                shown: Workspace::Plan,
                screen: ScreenState::Normal,
                project: &ProjectState::default(),
                selection: &Selection::default(),
                way: None,
                tool: Tool::Select,
                hand: HandState::Empty,
                layer: None,
                grid: GridView::default(),
                overlay: None,
                clipboard: &Clipboard::default(),
                abilities: Abilities {
                    export: Ability::Given,
                    layout_import: Ability::Given,
                    list_import: Ability::Given,
                    vehicle_import: Ability::Given,
                },
            };
            let menus = describe(
                &translator,
                platform,
                &key_map,
                state,
                MenuReach::Everything,
            );
            let entries = menus.iter().flat_map(|menu| &menu.entries);
            let items = entries.filter_map(|entry| match entry {
                MenuEntry::Item(item) => Some(item.command),
                MenuEntry::Separator | MenuEntry::Platform(_) | _ => None,
            });
            assert_eq!(items.collect::<BTreeSet<_>>(), expected, "{platform:?}");
        }
    }
}
