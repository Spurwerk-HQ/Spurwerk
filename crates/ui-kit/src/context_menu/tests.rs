// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of the context menu.

use eframe::egui::Event;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use eframe::egui::Sense;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::ActionRequest;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::TreeId;
use eframe::egui::pos2;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;

use super::*;
use crate::platform::Platform;
use crate::test_kit;
use crate::test_kit::focused;

/// What lies on the area whose menu is under test.
const OBJECT: Rect = Rect {
    min: pos2(200.0, 100.0),
    max: pos2(240.0, 120.0),
};

#[derive(Default)]
struct Asked {
    place: Option<MenuPlace>,
    chosen: Option<CommandId>,
}

fn menu() -> Menu {
    let item = |id, label: &str, availability| {
        MenuEntry::Item(MenuItem {
            command: CommandId::new(id),
            label: label.to_owned(),
            shortcut: None,
            mark: ItemMark::None,
            availability,
            obstacle: (availability == Availability::Unavailable)
                .then(|| "There is nothing to paste. ".repeat(100)),
        })
    };
    Menu {
        title: "Selection".to_owned(),
        entries: vec![
            item("cut", "Cut", Availability::Available),
            item("paste", "Paste", Availability::Unavailable),
            item("delete", "Delete", Availability::Available),
        ],
    }
}

/// A window whose whole area has a context menu.
fn window<'a>() -> Harness<'a, Asked> {
    window_with(test_kit::kit(Platform::Windows))
}

fn window_with<'a>(kit: crate::kit::Kit) -> Harness<'a, Asked> {
    test_kit::harness_with(kit, Asked::default(), |ui, _kit, asked| {
        let (_, rect) = ui.allocate_space(ui.available_size());
        let area = ui.interact(rect, ui.unique_id().with("area"), Sense::click());
        area.widget_info(|| WidgetInfo::labeled(Role::Grid, true, "Area"));
        if area.clicked() {
            area.request_focus();
        }
        asked.place = MenuPlace::asked(ui, &area, Some(OBJECT)).or(asked.place);
        let Some(place) = asked.place else {
            return;
        };
        match ContextMenu::new(place, &menu(), "Explain", "Close").show(ui) {
            MenuOutcome::Open => {}
            MenuOutcome::Closed => asked.place = None,
            MenuOutcome::Chosen(command) => {
                asked.place = None;
                asked.chosen = Some(command);
            }
        }
    })
}

fn click(harness: &mut Harness<'_, Asked>, at: Pos2, button: PointerButton) {
    harness.hover_at(at);
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
}

fn press(harness: &mut Harness<'_, Asked>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

fn has_menu(harness: &Harness<'_, Asked>) -> bool {
    harness.query_by_role(Role::Menu).is_some()
}

#[test]
fn a_secondary_click_opens_the_menu_at_the_pointer() {
    let mut harness = window();
    let at = pos2(120.0, 60.0);
    click(&mut harness, at, PointerButton::Secondary);
    let menu = harness.get_by_role_and_label(Role::Menu, "Selection");
    assert!(
        menu.rect().left_top().distance(at) < 16.0,
        "{:?}",
        menu.rect()
    );

    let item = harness.get_by_label("Delete").rect().center();
    click(&mut harness, item, PointerButton::Primary);
    assert!(!has_menu(&harness));
    let chosen = harness.state().chosen.map(CommandId::as_str);
    assert_eq!(chosen, Some("delete"));
}

#[test]
fn a_secondary_click_leaves_enter_waiting_for_a_choice() {
    let mut harness = window();
    click(&mut harness, pos2(120.0, 60.0), PointerButton::Secondary);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(has_menu(&harness));
    assert!(harness.state().chosen.is_none());
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused(&harness).as_deref(), Some("Cut"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().chosen.map(CommandId::as_str), Some("cut"));
    assert!(!has_menu(&harness));
}

#[test]
fn keys_open_the_menu_at_the_object_in_focus() {
    let shift_f10 = (Modifiers::SHIFT, Key::F10);
    for (modifiers, key) in [shift_f10, (Modifiers::NONE, Key::Menu)] {
        let mut harness = window();
        press(&mut harness, Modifiers::NONE, Key::Tab);
        press(&mut harness, modifiers, key);
        let menu = harness.get_by_role(Role::Menu).rect();
        assert!(menu.expand(16.0).intersects(OBJECT), "{menu:?}");
        assert_eq!(focused(&harness).as_deref(), Some("Cut"));

        press(&mut harness, Modifiers::NONE, Key::Escape);
        assert!(!has_menu(&harness));
        assert_eq!(focused(&harness).as_deref(), Some("Area"));
    }
}

#[test]
fn an_unavailable_item_can_be_read_but_not_chosen() {
    let mut harness = window();
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Menu);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused(&harness).as_deref(), Some("Paste"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(has_menu(&harness));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(!has_menu(&harness));
    let chosen = harness.state().chosen.map(CommandId::as_str);
    assert_eq!(chosen, Some("delete"));
}

#[test]
fn a_click_beside_the_menu_closes_it() {
    let mut harness = window();
    click(&mut harness, pos2(120.0, 60.0), PointerButton::Secondary);
    click(&mut harness, pos2(400.0, 300.0), PointerButton::Primary);
    assert!(!has_menu(&harness));
}

#[test]
fn assistive_technology_can_open_the_menu() {
    let mut harness = window();
    harness.run();
    let area = harness.get_by_label("Area");
    let node = area.accesskit_node();
    assert!(node.data().supports_action(Action::ShowContextMenu));
    let (target_tree, target_node) = (TreeId::ROOT, node.locate().0);
    harness.event(Event::AccessKitActionRequest(ActionRequest {
        action: Action::ShowContextMenu,
        target_tree,
        target_node,
        data: None,
    }));
    harness.run();
    assert!(has_menu(&harness));
}

#[test]
fn the_explanation_preserves_the_context_target() {
    let mut harness = window();
    harness.set_size(eframe::egui::vec2(400.0, 300.0));
    for key in [Key::Tab, Key::Menu, Key::ArrowDown, Key::F1] {
        press(&mut harness, Modifiers::NONE, key);
    }
    let area = harness.get_by_role_and_label(Role::ScrollView, "Paste");
    assert!(area.accesskit_node().is_focused());
    press(&mut harness, Modifiers::NONE, Key::End);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(focused(&harness).as_deref(), Some("Paste"));
    assert!(harness.state().chosen.is_none());
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        harness.state().chosen.map(CommandId::as_str),
        Some("delete")
    );
}

#[test]
fn the_last_command_is_reachable_at_each_window_edge() {
    for scale in [1.0, 1.5] {
        for corner in [
            Rect::left_top,
            Rect::right_top,
            Rect::left_bottom,
            Rect::right_bottom,
        ] {
            for method in [Navigation::End, Navigation::Wheel] {
                let mut harness = window_with(test_kit::touch_kit());
                harness.set_pixels_per_point(scale);
                harness.run();
                assert!((harness.ctx.pixels_per_point() - scale).abs() < f32::EPSILON);
                harness.set_size(eframe::egui::vec2(400.0, 132.0));
                harness.run();
                let screen = harness.ctx.content_rect();
                click(
                    &mut harness,
                    corner(&screen.shrink(8.0)),
                    PointerButton::Secondary,
                );
                let bounds = harness.get_by_role(Role::Menu).rect();
                assert!(screen.contains_rect(bounds), "{screen:?} {bounds:?}");
                let first = harness.get_by_label("Cut").rect();
                let second = harness.get_by_label("Paste").rect();
                let tolerance = 1.0 / scale;
                assert!(first.height() >= 48.0 - tolerance, "{first:?}");
                let gap = second.top() - first.bottom();
                assert!((gap - 4.0).abs() <= tolerance, "{scale}: {gap}");
                let last = harness.get_by_label("Delete").rect();
                assert!(
                    !bounds.contains_rect(last),
                    "{method:?} {scale} {screen:?} {bounds:?} {first:?} {last:?}"
                );
                match method {
                    Navigation::End => press(&mut harness, Modifiers::NONE, Key::End),
                    Navigation::Wheel => {
                        harness.hover_at(bounds.center());
                        harness.event(Event::MouseWheel {
                            unit: eframe::egui::MouseWheelUnit::Point,
                            delta: eframe::egui::vec2(0.0, -screen.height()),
                            phase: eframe::egui::TouchPhase::Move,
                            source: eframe::egui::MouseWheelSource::Unknown,
                            modifiers: Modifiers::NONE,
                        });
                        harness.run();
                    }
                }
                let area = harness.get_by_role(Role::Menu).rect();
                let last = harness.get_by_label("Delete").rect();
                assert!(
                    area.contains_rect(last),
                    "{method:?} {scale} {area:?} {last:?}"
                );
                assert!(harness.state().chosen.is_none());
            }
        }
    }
}

#[derive(Debug)]
enum Navigation {
    End,
    Wheel,
}
