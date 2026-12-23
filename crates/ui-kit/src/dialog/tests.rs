// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::drop_down::DropDown;
use crate::test_kit::PLATFORMS;
use crate::test_kit::focused;
use crate::test_kit::harness;
use crate::text_field::TextField;

const TITLE: &str = "Export the plan";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Export,
    Preview,
    Delete,
}

/// A window with a button that opens the dialog.
#[derive(Default)]
struct Window {
    is_open: bool,
    outcomes: Vec<DialogOutcome<Choice>>,
    names: Vec<String>,
}

type DialogHarness = Harness<'static, Window>;

fn window(
    platform: Platform,
    dialog: impl Fn() -> Dialog<'static, Choice> + 'static,
) -> DialogHarness {
    let mut harness = harness(
        platform,
        Window::default(),
        move |ui, kit, window: &mut Window| {
            if Button::new("open", "Open").show(ui, kit).clicked() {
                window.is_open = true;
            }
            if !window.is_open {
                return;
            }

            let names = &mut window.names;
            let outcome = dialog().show(ui, kit, |ui| {
                names.extend(TextField::new("name", "Name").show(ui, kit, "Plan"));
                DropDown::new("format", "Format", &["PDF", "SVG"]).show(ui, kit, 0);
            });
            if outcome != DialogOutcome::Open {
                window.is_open = false;
                window.outcomes.push(outcome);
            }
        },
    );
    harness.key_press(Key::Tab);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.state().is_open);
    harness
}

fn export() -> Dialog<'static, Choice> {
    Dialog::new("export", TITLE, "Cancel")
        .description("The file holds every sheet.")
        .action(ActionKind::Standard, "Preview", Choice::Preview)
        .action(ActionKind::Default, "Export", Choice::Export)
}

fn delete() -> Dialog<'static, Choice> {
    Dialog::new("delete", "Delete the project", "Cancel")
        .kind(DialogKind::Confirmation)
        .action(ActionKind::Destructive, "Delete project", Choice::Delete)
}

fn press(harness: &mut DialogHarness, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// The labels of the dialog's buttons from left to right.
fn row(harness: &DialogHarness) -> Vec<String> {
    let mut buttons: Vec<_> = harness
        .query_all_by(|node| matches!(node.role(), Role::Button | Role::DefaultButton))
        .map(|button| {
            (
                button.rect().left(),
                button.accesskit_node().label().unwrap(),
            )
        })
        .filter(|(_, label)| label != "Open")
        .collect();
    buttons.sort_by(|a, b| a.0.total_cmp(&b.0));
    buttons.into_iter().map(|(_, label)| label).collect()
}

#[test]
fn tells_its_name_description_and_that_it_is_modal() {
    let harness = window(Platform::Windows, export);
    let dialog = harness.get_by_role(Role::Dialog);
    let node = dialog.accesskit_node();
    assert_eq!(node.label().as_deref(), Some(TITLE));
    assert_eq!(
        node.description().as_deref(),
        Some("The file holds every sheet.")
    );
    assert!(node.is_modal());
    harness.get_by_role_and_label(Role::DefaultButton, "Export");

    let harness = window(Platform::Windows, delete);
    harness.get_by_role(Role::AlertDialog);
}

#[test]
fn is_no_wider_than_it_needs_to_be() {
    let harness = window(Platform::Windows, export);
    let dialog = harness.get_by_role(Role::Dialog).rect();
    assert_eq!(dialog.width(), MIN_DIALOG_WIDTH.get());
}

#[test]
fn starts_on_the_first_field_or_on_cancel() {
    let harness = window(Platform::Windows, export);
    assert_eq!(focused(&harness).as_deref(), Some("Name"));
    let harness = window(Platform::Windows, delete);
    assert_eq!(focused(&harness).as_deref(), Some("Cancel"));
}

#[test]
fn keeps_the_tab_key_inside() {
    let mut harness = window(Platform::Windows, export);
    let mut order = Vec::new();
    for _ in 0..10 {
        press(&mut harness, Key::Tab);
        order.extend(focused(&harness));
    }
    order.truncate(5);
    assert_eq!(order, ["Format", "Export", "Preview", "Cancel", "Name"]);
}

#[test]
fn escape_cancels_and_returns_the_focus() {
    let mut harness = window(Platform::Windows, export);
    press(&mut harness, Key::Escape);
    assert_eq!(harness.state().outcomes, [DialogOutcome::Cancelled]);
    assert!(harness.query_by_role(Role::Dialog).is_none());
    assert_eq!(focused(&harness).as_deref(), Some("Open"));
}

#[test]
fn escape_first_ends_what_is_open_inside() {
    let mut harness = window(Platform::Windows, export);
    harness.event(Event::Text("x".to_owned()));
    harness.run();
    press(&mut harness, Key::Escape);
    assert!(harness.state().is_open, "it reverts the field");
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Space);
    assert!(harness.query_by_role(Role::ListBox).is_some());
    press(&mut harness, Key::Escape);
    assert!(harness.state().is_open, "it closes the list");
    press(&mut harness, Key::Escape);
    assert_eq!(harness.state().outcomes, [DialogOutcome::Cancelled]);
}

#[test]
fn the_emergency_stop_does_not_cancel() {
    let mut harness = window(Platform::Windows, export);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Escape);
    harness.run();
    assert!(harness.state().is_open);
}

#[test]
fn enter_commits_the_field_and_chooses_the_default() {
    let mut harness = window(Platform::Windows, export);
    harness.event(Event::Text("x".to_owned()));
    harness.run();
    press(&mut harness, Key::Enter);
    assert_eq!(
        harness.state().outcomes,
        [DialogOutcome::Chosen(Choice::Export)]
    );
    assert_eq!(harness.state().names.len(), 1);
}

#[test]
fn enter_never_destroys_anything() {
    let mut harness = window(Platform::Windows, delete);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().outcomes, [DialogOutcome::Cancelled]);

    let mut harness = window(Platform::Windows, delete);
    harness
        .get_by_role_and_label(Role::TextInput, "Name")
        .focus();
    harness.run();
    press(&mut harness, Key::Enter);
    assert!(harness.state().is_open);
}

#[test]
fn a_click_chooses_and_a_click_outside_does_nothing() {
    let mut harness = window(Platform::Windows, export);
    harness.drag_at(eframe::egui::pos2(1.0, 1.0));
    harness.run();
    harness.drop_at(eframe::egui::pos2(1.0, 1.0));
    harness.run();
    assert!(harness.state().is_open);
    harness.get_by_label("Preview").click();
    harness.run();
    assert_eq!(
        harness.state().outcomes,
        [DialogOutcome::Chosen(Choice::Preview)]
    );
}

#[test]
fn the_buttons_follow_the_platform() {
    for platform in PLATFORMS {
        let expected = match platform {
            Platform::Windows => ["Export", "Preview", "Cancel"],
            Platform::MacOs | Platform::Linux => ["Cancel", "Preview", "Export"],
        };
        assert_eq!(row(&window(platform, export)), expected, "{platform:?}");
    }
}

#[test]
fn command_and_full_stop_cancel_on_macos_only() {
    for platform in PLATFORMS {
        let mut harness = window(platform, export);
        harness.key_press_modifiers(Modifiers::COMMAND, Key::Period);
        harness.run();
        let is_open = platform != Platform::MacOs;
        assert_eq!(harness.state().is_open, is_open, "{platform:?}");
    }
}
