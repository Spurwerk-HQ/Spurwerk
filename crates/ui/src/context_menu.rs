// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The context menu of the plan and of the list of objects (design system 10 §5).

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Menu;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::Tool;
use spwk_ui_kit::api::ContextMenu;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::MenuOutcome;
use spwk_ui_kit::api::MenuPlace;
use spwk_ui_kit::api::Platform;

use crate::arrange_command::ArrangeCommand;
use crate::command::Command;
use crate::docking::panel::Panel;
use crate::drawing_command::DrawingCommand;
use crate::menu_reach::MenuReach;
use crate::menus;
use crate::menus::ItemContext;
use crate::menus::ItemShortcuts;
use crate::plan_command::PlanCommand;
use crate::situation::HandState;
use crate::situation::Situation;
use crate::tool_command::DRAWING_TOOLS;
use crate::tool_command::MEASURING_TOOLS;
use crate::track_command::TrackCommand;

#[cfg(test)]
mod tests;

/// How many items a context menu has at most (design system 10 §5).
const MOST_ITEMS: usize = 15;

/// The commands that add something without regard to the selection.
const NEW: [Command; 2] = [
    Command::Track(TrackCommand::NewShape),
    Command::Drawing(DrawingCommand::New),
];

/// An open context menu.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PanelMenu {
    pub(crate) panel: Panel,
    pub(crate) place: MenuPlace,
}

/// What became of the menu in one pass.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AfterMenu {
    pub(crate) is_open: bool,
    pub(crate) chosen: Option<Command>,
}

impl PanelMenu {
    /// Shows the menu with what the user can do in `situation`.
    pub(crate) fn show(
        self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        situation: Situation<'_>,
    ) -> AfterMenu {
        let commands = commands(&situation);
        let menu = describe(&commands, translator, kit.platform(), situation);
        let explain = translator.text(MessageId::new("menu-explain"));
        let dismiss = translator.text(MessageId::new("menu-dismiss-explanation"));
        let outcome = ContextMenu::new(self.place, &menu, &explain, &dismiss).show(ui);
        let chosen = match outcome {
            MenuOutcome::Chosen(id) => {
                let mut commands = commands.into_iter().flatten();
                commands.find(|command| command.id() == id)
            }
            MenuOutcome::Open | MenuOutcome::Closed => None,
        };
        AfterMenu {
            is_open: outcome == MenuOutcome::Open,
            chosen,
        }
    }
}

fn describe(
    commands: &[Option<Command>],
    translator: &Translator,
    platform: Platform,
    situation: Situation<'_>,
) -> Menu {
    let title = translator.text(MessageId::new("context-menu"));
    let context = ItemContext {
        translator,
        platform,
        shortcuts: ItemShortcuts::Hidden,
        state: situation,
        reach: MenuReach::Everything,
    };
    menus::menu(title.into_owned(), commands, context)
}

/// The commands of the menu, with nothing between two groups.
///
/// The commands for editing always stand first in the same order; of the others only those are
/// offered that do something now.
fn commands(situation: &Situation<'_>) -> Vec<Option<Command>> {
    let select = Command::Use(Tool::Select);
    if situation.hand == HandState::Holding {
        return menus::apart([TrackCommand::TURNS.map(Command::Track).into(), vec![select]]);
    }
    match situation.tool {
        Tool::Draw | Tool::Cut => menus::apart([Tool::TRACK.map(Command::Use).into()]),
        Tool::Annotate(_) => menus::apart([vec![select], DRAWING_TOOLS.map(Command::Use).into()]),
        Tool::Measure(_) => menus::apart([vec![select], MEASURING_TOOLS.map(Command::Use).into()]),
        Tool::Select if situation.selection.objects().is_empty() => menus::apart([
            [PlanCommand::Paste, PlanCommand::SelectAll]
                .map(Command::Plan)
                .into(),
            offered(NEW, situation),
            PlanCommand::VIEWS.map(Command::Plan).into(),
            PlanCommand::MARKS.map(Command::Plan).into(),
        ]),
        Tool::Select => menus::apart(of_selection(situation)),
    }
}

/// The commands for the selection, the most telling groups first; a group that would make the
/// menu too long is left to the menu bar.
fn of_selection(situation: &Situation<'_>) -> [Vec<Command>; 7] {
    let lock = if PlanCommand::Unlock.is_available(situation) {
        PlanCommand::Unlock
    } else {
        PlanCommand::Lock
    };
    let edits = [
        PlanCommand::Cut,
        PlanCommand::Copy,
        PlanCommand::Paste,
        PlanCommand::Delete,
        lock,
    ];
    let mut groups = [
        edits.map(Command::Plan).into(),
        offered(DrawingCommand::ALL.map(Command::Drawing), situation),
        offered(TrackCommand::JOINTS.map(Command::Track), situation),
        offered(TrackCommand::ADDITIONS.map(Command::Track), situation),
        offered(PlanCommand::SELECTIONS.map(Command::Plan), situation),
        offered(ArrangeCommand::ALL.map(Command::Arrange), situation),
        offered(TrackCommand::TURNS.map(Command::Track), situation),
    ];
    let general = NEW
        .into_iter()
        .chain([Command::Plan(PlanCommand::SelectAll)]);
    let general: Vec<_> = general.collect();
    let mut count = 0;
    for group in &mut groups {
        group.retain(|command| !general.contains(command));
        if count + group.len() > MOST_ITEMS {
            group.clear();
        }
        count += group.len();
    }
    groups
}

/// Those of `commands` that do something now.
fn offered<const N: usize>(commands: [Command; N], situation: &Situation<'_>) -> Vec<Command> {
    let commands = commands.into_iter();
    commands
        .filter(|command| command.is_available(situation))
        .collect()
}
