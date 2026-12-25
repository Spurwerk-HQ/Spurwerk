// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of what the context menu offers.

use std::collections::BTreeSet;

use spwk_ui_canvas::api::Figure;
use spwk_ui_canvas::api::GridView;
use spwk_ui_canvas::api::Instrument;
use spwk_ui_canvas::api::Selection;

use super::*;
use crate::clipboard::Clipboard;
use crate::docking::full_screen::ScreenState;
use crate::project_desk::ProjectState;
use crate::situation::Abilities;
use crate::situation::Ability;
use crate::workspace::Workspace;

/// What the menu offers with this tool and hand in an empty plan.
fn offered(tool: Tool, hand: HandState) -> Vec<Command> {
    let situation = Situation {
        shown: Workspace::Plan,
        screen: ScreenState::Normal,
        project: &ProjectState::default(),
        selection: &Selection::default(),
        way: None,
        tool,
        hand,
        clipboard: &Clipboard::default(),
        grid: GridView::default(),
        overlay: None,
        layer: None,
        abilities: Abilities {
            export: Ability::Missing,
            layout_import: Ability::Missing,
            list_import: Ability::Missing,
            vehicle_import: Ability::Missing,
        },
    };
    commands(&situation).into_iter().flatten().collect()
}

#[test]
fn every_tool_leads_back_to_the_first_and_to_nothing_outside_the_menus() {
    let menus = menus::contents(&Command::all(&Workspace::ALL));
    let known: BTreeSet<_> = menus
        .iter()
        .flat_map(|(_, commands)| commands.iter().flatten())
        .map(|command| command.id())
        .collect();
    for tool in [
        Tool::Draw,
        Tool::Cut,
        Tool::Annotate(Figure::Note),
        Tool::Measure(Instrument::Ruler),
        Tool::Select,
    ] {
        for hand in [HandState::Empty, HandState::Holding] {
            let commands = offered(tool, hand);
            let mut ids = commands.iter().map(|command| command.id());
            assert!(ids.all(|id| known.contains(&id)), "{commands:?}");
            let leads_back = commands.contains(&Command::Use(Tool::Select));
            let is_busy = tool != Tool::Select || hand == HandState::Holding;
            assert_eq!(leads_back, is_busy, "{tool:?}, {hand:?}");
        }
    }
}

#[test]
fn an_empty_plan_offers_what_concerns_all_of_it() {
    let commands = offered(Tool::Select, HandState::Empty);
    assert!(commands.contains(&Command::Plan(PlanCommand::SelectAll)));
    assert!(!commands.contains(&Command::Plan(PlanCommand::Delete)));
}
