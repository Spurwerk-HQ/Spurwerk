// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What assistive technology reads of the plan in each language (design system 14 §6).

use eframe::egui::accesskit::Action;
use spwk_project::api::Command;

use super::*;

/// What a node says and what can be done with it.
type Told = (String, Role, Option<String>, Vec<Action>);

fn told(harness: &Harness<'_, Desk>, canvas: &str) -> Vec<Told> {
    let canvas = harness.get_by_role_and_label(Role::GraphicsDocument, canvas);
    let nodes = canvas.children_recursive();
    let nodes = nodes.filter_map(|node| {
        let node = node.accesskit_node();
        let is_object = matches!(node.role(), Role::GraphicsObject | Role::GraphicsSymbol);
        let actions = [Action::Click, Action::Focus].into_iter();
        let actions = actions.filter(|action| node.data().supports_action(*action));
        let actions = actions.collect();
        is_object.then(|| {
            (
                node.label().unwrap(),
                node.role(),
                node.description(),
                actions,
            )
        })
    });
    nodes.collect()
}

#[test]
fn pieces_and_free_ends_have_their_names_states_and_actions_in_both_languages() {
    for (language, canvas, straight_name, locked, free_end) in [
        (
            "en-GB",
            "Plan, layer 1",
            "Straight",
            "Locked",
            ["Free end of", "0.0°", "180.0°"],
        ),
        (
            "de-DE",
            "Plan, Ebene 1",
            "Gerade",
            "Gesperrt",
            ["Freies Ende von", "0,0°", "180,0°"],
        ),
    ] {
        let mut editor = editor_with(vec![straight(0.0, 0.0)]);
        let piece = piece_id(editor.project(), 0);
        let pieces = [piece].into();
        let is_locked = true;
        editor
            .execute(Command::SetLocked { pieces, is_locked })
            .unwrap();
        let harness = shown_in(language, editor);
        let name = format!("{straight_name} {}", piece.number());
        let [prefix, right, left] = free_end;
        let end = |angle| {
            let name = format!("{prefix} {name}, {angle}");
            (name, Role::GraphicsSymbol, None, vec![Action::Click])
        };
        let locked = Some(locked.to_owned());
        let both = vec![Action::Click, Action::Focus];
        let expected = vec![
            (name.clone(), Role::GraphicsObject, locked, both),
            end(left),
            end(right),
        ];
        assert_eq!(told(&harness, canvas), expected, "{language}");
    }
}
