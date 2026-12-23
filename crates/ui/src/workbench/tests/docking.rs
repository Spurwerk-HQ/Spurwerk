// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Arranging panels with the pointer and the keyboard, in the main window and beside it.

use std::collections::BTreeMap;

use eframe::egui::Context;
use eframe::egui::Event;
use eframe::egui::ImmediateViewport;
use eframe::egui::PointerButton;
use eframe::egui::Pos2;
use eframe::egui::RawInput;
use eframe::egui::Rect;
use eframe::egui::ViewportEvent;
use eframe::egui::ViewportInfo;
use eframe::egui::accesskit::TreeUpdate;
use eframe::egui::pos2;
use eframe::egui::vec2;

use super::*;
use crate::docking::area::Area;
use crate::docking::arrangement::Arrangement;
use crate::docking::panel::Panel;

/// The corner of the main window on the desktop.
const CORNER: Pos2 = pos2(100.0, 100.0);

/// A floating window as the test's desktop keeps it.
#[derive(Default)]
struct Child {
    tree: Option<TreeUpdate>,
    outer: Option<Rect>,
    events: Vec<Event>,
    is_closing: bool,
}

/// The floating windows by their titles.
type Children = Rc<RefCell<BTreeMap<String, Child>>>;

/// Draws floating windows without a desktop and keeps what assistive technology reads.
fn draw_child(children: &Children, context: &Context, mut viewport: ImmediateViewport<'_>) {
    let id = viewport.ids.this;
    let title = viewport.builder.title.clone().unwrap_or_default();
    let size = viewport.builder.inner_size.unwrap();
    let position = viewport.builder.position.unwrap_or(pos2(20.0, 20.0));
    let mut input = RawInput {
        viewport_id: id,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        time: Some(context.input(|input| input.time)),
        ..RawInput::default()
    };
    {
        let mut children = children.borrow_mut();
        let child = children.entry(title.clone()).or_default();
        let outer = *child
            .outer
            .get_or_insert(Rect::from_min_size(position, size));
        input.events = std::mem::take(&mut child.events);
        let mut info = ViewportInfo {
            parent: Some(viewport.ids.parent),
            native_pixels_per_point: Some(1.0),
            inner_rect: Some(outer),
            outer_rect: Some(outer),
            focused: Some(true),
            ..ViewportInfo::default()
        };
        if child.is_closing {
            info.events.push(ViewportEvent::Close);
        }
        input.viewports = [(id, info)].into_iter().collect();
    }
    let mut output = context.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
    output.textures_delta.clear();
    let mut children = children.borrow_mut();
    if let Some(child) = children.get_mut(&title) {
        child.tree = output.platform_output.accesskit_update;
    }
}

/// The main window with a desktop for floating windows.
fn open(preferences: Preferences) -> (Window, Children) {
    let children = Children::default();
    let desktop = Rc::clone(&children);
    Context::set_immediate_viewport_renderer(move |context, viewport| {
        draw_child(&desktop, context, viewport);
    });
    let mut window = Start {
        preferences,
        ..Start::default()
    }
    .open();
    window.harness.ctx.set_embed_viewports(false);
    let size = window.harness.ctx.content_rect().size();
    let input = window.harness.input_mut();
    let main = input.viewports.get_mut(&input.viewport_id).unwrap();
    let frame = Rect::from_min_size(CORNER, size);
    main.inner_rect = Some(frame);
    main.outer_rect = Some(frame);
    children.borrow_mut().clear();
    window.harness.run();
    (window, children)
}

/// The preferences with the objects panel in a window of its own.
fn objects_float() -> Preferences {
    let mut arrangement = Arrangement::initial(Workspace::Plan);
    arrangement.float(
        Panel::Objects,
        WindowPlace {
            position: Some([1000.0, 200.0]),
            size: [480.0, 360.0],
            scale: 1.0,
        },
    );
    Preferences {
        arrangements: [(Workspace::Plan, arrangement)].into_iter().collect(),
        ..Preferences::default()
    }
}

impl Window {
    /// The panels of the groups in the main window.
    fn groups(&self) -> Vec<Vec<Panel>> {
        let arrangement = self.harness.state().docks.arrangement();
        let groups = arrangement.main.iter().flat_map(Area::groups);
        groups.map(|group| group.panels().to_vec()).collect()
    }

    /// The panels in windows of their own.
    fn floating(&self) -> Vec<Vec<Panel>> {
        let arrangement = self.harness.state().docks.arrangement();
        let windows = arrangement.floating.iter();
        windows.map(|window| window.area.panels()).collect()
    }

    fn title_of(&self, panel: &str) -> Pos2 {
        let title = self.harness.get_by_role_and_label(Role::Tab, panel);
        title.rect().center()
    }

    fn point(&mut self, position: Pos2) {
        self.harness.event(Event::PointerMoved(position));
        self.harness.run();
    }

    fn button(&mut self, position: Pos2, pressed: bool) {
        self.harness.event(Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        self.harness.run();
    }

    /// Holds the title of `panel` and moves it to `end`.
    fn carry(&mut self, panel: &str, end: Pos2) {
        let start = self.title_of(panel);
        self.point(start);
        self.button(start, true);
        self.point(start + vec2(12.0, 12.0));
        self.point(end);
    }

    /// Drags the title of `panel` to `end` and releases it there.
    fn drag(&mut self, panel: &str, end: Pos2) {
        self.carry(panel, end);
        self.button(end, false);
    }

    /// Chooses the item at `index` in the menu of the panel with this menu button.
    fn choose(&mut self, menu: &str, index: usize) {
        let button = self.harness.get_by_role_and_label(Role::Button, menu);
        button.focus();
        self.harness.run();
        self.press(Modifiers::NONE, Key::ArrowDown);
        for _ in 0..index {
            self.press(Modifiers::NONE, Key::ArrowDown);
        }
        self.press(Modifiers::NONE, Key::Enter);
    }
}

#[test]
fn every_panel_and_line_has_a_name_in_both_languages() {
    for (language, panels, line) in [
        (
            "en-GB",
            ["Track plan", "Objects", "Inspector"],
            "Size of Track plan",
        ),
        (
            "de-DE",
            ["Gleisplan", "Objekte", "Eigenschaften"],
            "Größe von Gleisplan",
        ),
    ] {
        let (window, _) = open(in_language(language));
        for panel in panels {
            window.harness.get_by_role_and_label(Role::Group, panel);
        }
        window.harness.get_by_role_and_label(Role::Splitter, line);
    }
}

#[test]
fn a_title_dropped_on_another_group_joins_it() {
    let (mut window, _) = open(Preferences::default());
    let inspector = window
        .harness
        .get_by_role_and_label(Role::Group, "Inspector");
    let middle = inspector.rect().center();
    window.drag("Objects", middle);
    let expected = [
        vec![Panel::TrackPlan],
        vec![Panel::Inspector, Panel::Objects],
    ];
    assert_eq!(window.groups(), expected);
    let saved = window.saved.borrow();
    let arrangement = saved.last().map(|saved| saved.arrangements.clone());
    let present = window.harness.state().docks.arrangement();
    assert_eq!(arrangement.unwrap().get(&Workspace::Plan), Some(present));
}

#[test]
fn escape_ends_a_drag_without_a_change() {
    let (mut window, _) = open(Preferences::default());
    let before = window.groups();
    window.carry("Objects", pos2(-50.0, 300.0));
    window.press(Modifiers::NONE, Key::Escape);
    window.button(pos2(-50.0, 300.0), false);
    assert_eq!(window.groups(), before);
    assert_eq!(window.floating(), Vec::<Vec<Panel>>::new());
}

#[test]
fn a_title_released_outside_gets_a_window_there() {
    let (mut window, children) = open(Preferences::default());
    window.drag("Objects", pos2(900.0, 50.0));
    assert_eq!(window.floating(), [[Panel::Objects]]);
    let children = children.borrow();
    let outer = children
        .get("Objects – Spurwerk")
        .and_then(|child| child.outer);
    assert_eq!(outer.map(|outer| outer.min), Some(pos2(1000.0, 150.0)));
}

#[test]
fn a_title_released_over_another_window_goes_into_it() {
    let (mut window, _) = open(objects_float());
    window.drag("Inspector", pos2(950.0, 150.0));
    assert_eq!(window.floating(), [[Panel::Objects, Panel::Inspector]]);
    assert_eq!(window.groups(), [[Panel::TrackPlan]]);
}

#[test]
fn the_tree_of_a_floating_window_is_named() {
    let (window, children) = open(objects_float());
    assert_eq!(window.floating(), [[Panel::Objects]]);
    let children = children.borrow();
    let child = children.get("Objects – Spurwerk").unwrap();
    let tree = child.tree.as_ref().unwrap();
    let has = |role: Role, name: &str| {
        let mut nodes = tree.nodes.iter();
        nodes.any(|(_, node)| node.role() == role && node.label() == Some(name))
    };
    assert!(has(Role::Window, "Objects – Spurwerk"));
    assert!(has(Role::Group, "Objects"));
    assert!(has(Role::Button, "Menu of Objects"));
}

#[test]
fn closing_a_floating_window_brings_its_panel_back() {
    let (mut window, children) = open(objects_float());
    for child in children.borrow_mut().values_mut() {
        child.is_closing = true;
    }
    window.harness.run();
    assert_eq!(window.floating(), Vec::<Vec<Panel>>::new());
    assert_eq!(
        window.groups(),
        [
            vec![Panel::TrackPlan, Panel::Objects],
            vec![Panel::Inspector]
        ]
    );
}

#[test]
fn a_shortcut_works_in_a_floating_window() {
    let (mut window, children) = open(objects_float());
    for child in children.borrow_mut().values_mut() {
        child.events.push(Event::Key {
            key: Key::Num2,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        });
    }
    window.harness.run();
    assert_eq!(window.shown_panel().as_deref(), Some("Simulate"));
}

#[test]
fn a_panel_floats_and_the_notice_comes_until_it_is_unwanted() {
    let (mut window, _) = open(Preferences::default());
    window.choose("Menu of Objects", 1);
    assert_eq!(window.floating(), [[Panel::Objects]]);
    let text = window.text("floating-notice-text");
    window.harness.get_by_value(&text);
    window.harness.get_by_label("Don’t show again").click();
    window.harness.run();
    assert!(window.harness.query_by_value(&text).is_none());
    window.choose("Menu of Inspector", 1);
    assert_eq!(window.floating(), [[Panel::Objects], [Panel::Inspector]]);
    assert!(window.harness.query_by_value(&text).is_none());
    let saved = window.saved.borrow();
    let notice = saved.last().map(|saved| saved.floating_notice);
    assert_eq!(notice, Some(FloatingNotice::Unwanted));
}

#[test]
fn a_panel_moves_with_the_keyboard_and_keeps_the_focus() {
    let (mut window, _) = open(Preferences::default());
    window.choose("Menu of Objects", 0);
    assert!(window.has_dialog());
    window.tab_to("Position");
    window.press(Modifiers::NONE, Key::Space);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    window.tab_to("Move");
    window.press(Modifiers::NONE, Key::Enter);
    assert!(!window.has_dialog());
    assert_eq!(
        window.groups(),
        [[Panel::Objects], [Panel::TrackPlan], [Panel::Inspector]]
    );
    assert_eq!(window.focused().as_deref(), Some("Objects"));
}

#[test]
fn a_panel_moves_into_a_floating_window_with_the_keyboard() {
    let (mut window, _) = open(objects_float());
    window.choose("Menu of Inspector", 0);
    window.tab_to("Window");
    window.press(Modifiers::NONE, Key::Space);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    window.tab_to("Move");
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.floating(), [[Panel::Objects, Panel::Inspector]]);
}

#[test]
fn f6_goes_through_the_panels() {
    let (mut window, _) = open(Preferences::default());
    let mut seen = Vec::new();
    for modifiers in [
        Modifiers::NONE,
        Modifiers::NONE,
        Modifiers::NONE,
        Modifiers::SHIFT,
    ] {
        window.press(modifiers, Key::F6);
        seen.extend(window.focused());
    }
    assert_eq!(seen, ["Objects", "Inspector", "Track plan", "Inspector"]);
}

#[test]
fn a_line_moves_with_the_keyboard_and_is_kept() {
    let (mut window, _) = open(Preferences::default());
    let width = |window: &Window| {
        let plan = window
            .harness
            .get_by_role_and_label(Role::Group, "Track plan");
        plan.rect().width()
    };
    let before = width(&window);
    let line = window
        .harness
        .get_by_role_and_label(Role::Splitter, "Size of Track plan");
    line.focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::ArrowLeft);
    let moved = before - width(&window);
    assert!((moved - 16.0).abs() < 1.0, "{moved}");
    assert_eq!(window.saved.borrow().len(), 1);
}

#[test]
fn an_arrangement_comes_back_with_its_workspace() {
    let (mut window, _) = open(objects_float());
    window.press(Modifiers::COMMAND, Key::Num2);
    assert_eq!(window.groups(), [[Panel::ControlPanel], [Panel::Throttles]]);
    window.press(Modifiers::COMMAND, Key::Num1);
    assert_eq!(window.floating(), [[Panel::Objects]]);
}
