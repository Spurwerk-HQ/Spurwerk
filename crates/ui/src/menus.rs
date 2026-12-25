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
use crate::backup_flow::BackupCommand;
use crate::collection_text;
use crate::command::Command;
use crate::drawing_command::DrawingCommand;
use crate::key_map::KeyMap;
use crate::menu_reach::MenuReach;
use crate::obstacle::obstacle;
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
const FILE_MENU: [Option<Command>; 28] = [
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
    Some(Command::Settings),
    Some(Command::Packs),
    None,
    Some(Command::Backup(BackupCommand::Save)),
    Some(Command::Backup(BackupCommand::Restore)),
    Some(Command::File(FileCommand::RemoveData)),
    None,
    Some(Command::Quit),
];

/// A menu by its title, with its commands in their order; between two groups stands nothing.
pub(crate) type MenuContent = (MessageId, Vec<Option<Command>>);

/// What each menu holds, with the workspaces among `commands`.
pub(crate) fn contents(commands: &[Command]) -> [MenuContent; 6] {
    let workspaces = commands.iter().copied();
    let workspaces = workspaces.filter(|command| matches!(command, Command::Show(_)));
    [
        (MessageId::new("menu-file"), FILE_MENU.into()),
        (
            MessageId::new("menu-edit"),
            apart([
                vec![Command::Undo, Command::Redo],
                PlanCommand::SELECTIONS.map(Command::Plan).into(),
                PlanCommand::EDITS.map(Command::Plan).into(),
            ]),
        ),
        (
            MessageId::new("menu-track"),
            apart([
                Tool::TRACK.map(Command::Use).into(),
                TrackCommand::ADDITIONS.map(Command::Track).into(),
                TrackCommand::TURNS.map(Command::Track).into(),
                ArrangeCommand::ALL.map(Command::Arrange).into(),
                TrackCommand::JOINTS.map(Command::Track).into(),
            ]),
        ),
        (
            MessageId::new("menu-drawing"),
            apart([
                DRAWING_TOOLS.map(Command::Use).into(),
                MEASURING_TOOLS.map(Command::Use).into(),
                DrawingCommand::ALL.map(Command::Drawing).into(),
            ]),
        ),
        (
            MessageId::new("menu-view"),
            apart([
                workspaces.collect(),
                PlanCommand::VIEWS.map(Command::Plan).into(),
                PlanCommand::MARKS.map(Command::Plan).into(),
                vec![Command::FullScreen],
            ]),
        ),
        (MessageId::new("menu-help"), vec![Some(Command::Guide)]),
    ]
}

/// The commands of all `groups`, with nothing between two of them.
pub(crate) fn apart(groups: impl IntoIterator<Item = Vec<Command>>) -> Vec<Option<Command>> {
    let mut entries = Vec::new();
    for group in groups.into_iter().filter(|group| !group.is_empty()) {
        if !entries.is_empty() {
            entries.push(None);
        }
        entries.extend(group.into_iter().map(Some));
    }
    entries
}

/// The shortcuts beside the items of a menu.
#[derive(Clone, Copy)]
pub(crate) enum ItemShortcuts<'a> {
    Hidden,
    Shown(&'a KeyMap),
}

/// What every item of a menu is described with.
#[derive(Clone, Copy)]
pub(crate) struct ItemContext<'a> {
    pub(crate) translator: &'a Translator,
    pub(crate) platform: Platform,
    pub(crate) shortcuts: ItemShortcuts<'a>,
    pub(crate) state: Situation<'a>,
    pub(crate) reach: MenuReach,
}

/// Describes the menus of the menu bar; on macOS they begin with the one of the program.
pub(crate) fn describe(key_map: &KeyMap, context: ItemContext<'_>) -> Vec<Menu> {
    let has_program_menu = context.platform == Platform::MacOs;
    let program = has_program_menu.then(|| program_menu(context));
    let menus = contents(key_map.commands()).into_iter();
    let menus = menus.map(|(title, commands)| {
        let title = context.translator.text(title).into_owned();
        if has_program_menu {
            menu(title, &beside_program_menu(&commands), context)
        } else {
            menu(title, &commands, context)
        }
    });
    program.into_iter().chain(menus).collect()
}

/// Describes one menu with `commands`; between two groups stands nothing.
pub(crate) fn menu(title: String, commands: &[Option<Command>], context: ItemContext<'_>) -> Menu {
    let commands = commands.iter().copied();
    let entries =
        commands.map(|command| command.map_or(MenuEntry::Separator, |one| item(one, context)));
    Menu {
        title,
        entries: entries.collect(),
    }
}

/// `commands` without those that the menu of the program holds.
fn beside_program_menu(commands: &[Option<Command>]) -> Vec<Option<Command>> {
    let groups = commands.split(Option::is_none);
    apart(groups.map(|group| {
        let group = group.iter().copied().flatten();
        let group = group.filter(|command| !matches!(command, Command::Settings | Command::Quit));
        group.collect()
    }))
}

fn item(command: Command, context: ItemContext<'_>) -> MenuEntry {
    let ItemContext {
        translator,
        platform,
        shortcuts,
        state,
        reach,
    } = context;
    let keys = match shortcuts {
        ItemShortcuts::Hidden => None,
        ItemShortcuts::Shown(key_map) => key_map.shortcut(command),
    };
    let obstacle = obstacle(command, &state);
    MenuEntry::Item(MenuItem {
        command: command.id(),
        label: label(command, translator, platform, state),
        shortcut: keys
            .filter(|keys| reach.leaves(*keys))
            .map(|keys| ItemShortcut {
                keys,
                text: shortcut_text::text(keys, platform, translator),
            }),
        mark: mark(command, state),
        availability: if command.is_available(&state) && reach.allows(command) {
            Availability::Available
        } else {
            Availability::Unavailable
        },
        obstacle: obstacle.map(|id| translator.text(id).into_owned()),
    })
}

/// The menu that macOS calls by the name of the program.
fn program_menu(context: ItemContext<'_>) -> Menu {
    let platform_item = |action, label: MessageId| {
        MenuEntry::Platform(PlatformItem {
            action,
            label: context.translator.text(label).into_owned(),
        })
    };
    Menu {
        title: TITLE.to_owned(),
        entries: vec![
            item(Command::Settings, context),
            MenuEntry::Separator,
            platform_item(PlatformAction::Hide, MessageId::new("menu-hide")),
            platform_item(
                PlatformAction::HideOthers,
                MessageId::new("menu-hide-others"),
            ),
            platform_item(PlatformAction::ShowAll, MessageId::new("menu-show-all")),
            MenuEntry::Separator,
            item(Command::Quit, context),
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
        | Command::Packs
        | Command::Backup(_)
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
        | Command::Packs
        | Command::Backup(_)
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
            let context = ItemContext {
                translator: &translator,
                platform,
                shortcuts: ItemShortcuts::Shown(&key_map),
                state,
                reach: MenuReach::Everything,
            };
            let menus = describe(&key_map, context);
            let entries = menus.iter().flat_map(|menu| &menu.entries);
            let items = entries.filter_map(|entry| match entry {
                MenuEntry::Item(item) => Some(item.command),
                MenuEntry::Separator | MenuEntry::Platform(_) | _ => None,
            });
            assert_eq!(items.collect::<BTreeSet<_>>(), expected, "{platform:?}");
        }
    }
}
