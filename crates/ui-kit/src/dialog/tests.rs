// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

mod shared;

use eframe::egui::Event;
use eframe::egui::Modifiers;
use eframe::egui::Shape;
use eframe::egui::Vec2;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::AccessKitNode;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::button::Button;
use crate::drop_down::DropDown;
use crate::emergency_stop_control::EmergencyStopControl;
use crate::platform::Platform;
use crate::safety_row::SafetyPlaces;
use crate::safety_row::show_safety_row;
use crate::tabs::Tabs;
use crate::test_kit::PLATFORMS;
use crate::test_kit::focused;
use crate::test_kit::harness;
use crate::test_kit::kit;
use crate::text_field::TextField;

const TITLE: &str = "Export the plan";
const FIELDS: usize = 12;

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

fn is_focused(node: &AccessKitNode<'_>) -> bool {
    node.is_focused()
}

/// A dialog with more fields than the window has room for.
fn long_dialog() -> Harness<'static, ()> {
    harness(Platform::Windows, (), |ui, kit, ()| {
        let dialog = Dialog::new("long", "Long", "Close").action(ActionKind::Default, "Save", ());
        dialog.show(ui, kit, |ui| {
            for number in 0..FIELDS {
                TextField::new(number, &format!("Field {number}")).show(ui, kit, "");
            }
        });
    })
}

#[test]
fn a_long_content_scrolls_and_the_buttons_stay() {
    let harness = long_dialog();
    let window = harness.ctx.content_rect();
    let dialog = harness.get_by_role(Role::Dialog).rect();
    assert!(window.contains_rect(dialog), "{dialog} in {window}");
    assert!(window.contains_rect(harness.get_by_label("Save").rect()));
}

/// A dialog with `fields` in a window that shows the emergency stop.
fn beside_the_stop(size: Vec2, fields: usize) -> Harness<'static, ()> {
    let mut harness = harness(Platform::Windows, (), move |ui, kit, ()| {
        show_safety_row(ui, kit, SafetyPlaces::Beside, |ui| {
            EmergencyStopControl::new("Stop", "Stop active", "Shift+Esc").show(ui, kit);
        });
        let dialog = Dialog::<()>::new("beside", "A title of some length", "Close");
        dialog.show(ui, kit, |ui| {
            for number in 0..fields {
                TextField::new(number, &format!("Field {number}")).show(ui, kit, "");
            }
        });
    });
    harness.set_size(size);
    harness.run();
    harness
}

#[test]
fn makes_way_for_the_emergency_stop() {
    for fields in [1, 4, FIELDS] {
        let harness = beside_the_stop(vec2(480.0, 400.0), fields);
        let stop = harness.get_by_label("Stop").rect();
        let dialog = harness.get_by_role(Role::Dialog).rect();
        assert!(!dialog.intersects(stop), "{fields}: {dialog} at {stop}");
        let window = harness.ctx.content_rect();
        assert!(window.contains_rect(dialog), "{fields}: {dialog}");
        assert!(dialog.contains_rect(harness.get_by_label("Close").rect()));
    }
}

#[test]
fn stays_in_the_middle_where_nothing_is_in_its_way() {
    let harness = beside_the_stop(vec2(1200.0, 800.0), 1);
    let dialog = harness.get_by_role(Role::Dialog).rect();
    let middle = harness.ctx.content_rect().center();
    assert!(dialog.center().distance(middle) < 1.0, "{dialog}");
}

#[test]
fn begins_below_the_emergency_stop_in_a_very_low_window() {
    let harness = beside_the_stop(vec2(400.0, 300.0), FIELDS);
    let stop = harness.get_by_label("Stop").rect();
    let title = harness
        .get_by_role_and_label(Role::Label, "A title of some length")
        .rect();
    assert!(title.top() >= stop.bottom(), "{title} at {stop}");
    let window = harness.ctx.content_rect();
    let dialog = harness.get_by_role(Role::Dialog).rect();
    assert!(window.contains_rect(dialog), "{dialog}");
    assert!(dialog.contains_rect(harness.get_by_label("Close").rect()));
}

#[test]
fn many_buttons_scroll_with_the_content_in_a_very_low_window() {
    let mut harness = harness(Platform::Windows, (), |ui, kit, ()| {
        // The height of a menu bar in two rows.
        ui.add_space(80.0);
        show_safety_row(ui, kit, SafetyPlaces::Beside, |ui| {
            EmergencyStopControl::new("Stop", "Stop active", "Shift+Esc").show(ui, kit);
        });
        Dialog::new("many", "Some files exist already", "Cancel")
            .kind(DialogKind::Confirmation)
            .description("The folder holds a file of the same name.")
            .action(ActionKind::Standard, "Keep every file that exists there", 0)
            .action(
                ActionKind::Standard,
                "Restore them all and rename the old",
                1,
            )
            .show(ui, kit, |_ui| {});
    });
    harness.set_size(vec2(400.0, 300.0));
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Cancel"));
    for _ in 0..3 {
        let window = harness.ctx.content_rect();
        let place = harness.get_by(is_focused).rect();
        assert!(window.contains_rect(place), "{place} in {window}");
        harness.key_press(Key::Tab);
        harness.run();
    }
}

#[test]
fn the_focus_ring_of_the_first_field_is_not_cut() {
    let mut harness = harness(Platform::Windows, (), |ui, kit, ()| {
        Dialog::<()>::new("tabs", "Tabs", "Close").show(ui, kit, |ui| {
            Tabs::new("tabs", "Pages", &["One"]).show(ui, kit, 0, |_, _| {});
        });
    });
    harness.key_press(Key::Tab);
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("One"));
    let ring = kit(Platform::Windows).colour(ColourToken::FocusRing);
    let is_whole = harness.output().shapes.iter().any(|clipped| {
        let Shape::Rect(rect) = &clipped.shape else {
            return false;
        };
        let outline = rect.rect.expand(rect.stroke.width);
        rect.stroke.color == ring && clipped.clip_rect.contains_rect(outline)
    });
    assert!(is_whole);
}

#[test]
fn the_focused_field_scrolls_into_view() {
    let mut harness = long_dialog();
    let visible = |harness: &Harness<'_, ()>| {
        let node = harness.get_by(is_focused);
        let dialog = harness.get_by_role(Role::Dialog).rect();
        let save = harness.get_by_label("Save").rect();
        dialog.contains_rect(node.rect()) && node.rect().bottom() <= save.top()
    };
    for number in 1..FIELDS {
        harness.key_press(Key::Tab);
        harness.run();
        assert!(visible(&harness), "field {number}");
    }
    for number in 2..=FIELDS {
        harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        harness.run();
        assert!(visible(&harness), "field {number} from the end");
    }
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
fn confirming_a_list_choice_leaves_the_dialog_open() {
    let mut harness = window(Platform::Windows, export);
    press(&mut harness, Key::Tab);
    for change in [false, true] {
        press(&mut harness, Key::Enter);
        assert!(harness.query_by_role(Role::ListBox).is_some());
        if change {
            press(&mut harness, Key::ArrowDown);
        }
        press(&mut harness, Key::Enter);
        assert!(harness.query_by_role(Role::ListBox).is_none());
        assert!(harness.state().is_open);
        assert_eq!(harness.state().outcomes, []);
    }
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
