// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::MouseWheelSource;
use eframe::egui::MouseWheelUnit;
use eframe::egui::PointerButton;
use eframe::egui::Pos2;
use eframe::egui::TouchPhase;
use eframe::egui::UiBuilder;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use glam::DVec2;
use spwk_l10n::api::Languages;
use spwk_project::api::Editor;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::Platform;

use super::*;
use crate::grid_view::GridSnap;
use crate::test_plan::editor_with;
use crate::test_plan::found_in;
use crate::test_plan::piece_id;
use crate::test_plan::straight;

mod annotating;
mod drawing;
mod flex;
mod hand;
mod measuring;
mod menu;
mod names;
mod navigating;
mod placeholders;

const SIZE: Vec2 = Vec2::new(800.0, 600.0);

/// The canvas with the Project behind it.
struct Desk {
    canvas: PlanCanvas,
    editor: Editor,
    selection: Selection,
    wheel: Wheel,
    access: PlanAccess,
    grid: GridView,
    requests: Vec<PlanRequest>,
    findings: Vec<Finding>,
}

impl Desk {
    fn new(editor: Editor) -> Self {
        Self {
            canvas: PlanCanvas::default(),
            editor,
            selection: Selection::default(),
            wheel: Wheel::Scrolls,
            access: PlanAccess::Editable,
            grid: GridView::default(),
            requests: Vec::new(),
            findings: Vec::new(),
        }
    }

    fn id(&self, place: usize) -> ObjectId {
        piece_id(self.editor.project(), place)
    }

    fn camera(&self) -> Camera {
        self.canvas.camera.unwrap()
    }

    /// The middle of a piece on the screen.
    fn middle(&self, place: usize) -> Pos2 {
        let piece = self.editor.project().track().piece(self.id(place));
        let bounds = piece.unwrap().curves()[0].bounds();
        self.at(bounds.centre().x, bounds.centre().y)
    }

    fn at(&self, x: f64, y: f64) -> Pos2 {
        let view = Rect::from_min_size(Pos2::ZERO, SIZE);
        self.camera().to_screen(DVec2::new(x, y), view)
    }
}

/// Three straights above each other, 100 mm apart.
fn three() -> Editor {
    editor_with(vec![
        straight(0.0, 0.0),
        straight(0.0, 100.0),
        straight(0.0, 200.0),
    ])
}

fn shown(editor: Editor) -> Harness<'static, Desk> {
    shown_in("en-GB", editor)
}

fn shown_in(language: &str, editor: Editor) -> Harness<'static, Desk> {
    let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
    let installed = kit.clone();
    let translator = Translator::new(&Languages::bundled().unwrap(), language).unwrap();
    let mut project = Arc::new(editor.project().clone());
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .with_context_setup(move |context| installed.install(context, &[]))
        .build_ui_state(
            move |ui, desk: &mut Desk| {
                if *project != *desk.editor.project() {
                    project = Arc::new(desk.editor.project().clone());
                }
                let view = PlanView {
                    preview: &[],
                    kit: &kit,
                    translator: &translator,
                    project: &project,
                    wheel: desk.wheel,
                    access: desk.access,
                    lengths: LengthUnit::Millimetres,
                    layer: Some(project.track().layers()[0].id),
                    grid: desk.grid,
                    heights: None,
                    findings: &desk.findings,
                };
                let mut content =
                    ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(Pos2::ZERO, SIZE)));
                let request = desk.canvas.show(&mut content, view, &mut desk.selection);
                if let Some(PlanRequest::Edit(command)) = &request {
                    desk.editor.execute(command.clone()).unwrap();
                }
                desk.requests.extend(request);
            },
            Desk::new(editor),
        );
    harness.run();
    harness
}

fn button(harness: &mut Harness<'_, Desk>, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    harness.event(Event::ModifiersChanged(modifiers));
    harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    });
    harness.step();
    if !pressed {
        harness.event(Event::ModifiersChanged(Modifiers::NONE));
        harness.run();
    }
}

fn click(harness: &mut Harness<'_, Desk>, at: Pos2, modifiers: Modifiers) {
    harness.hover_at(at);
    button(harness, at, true, modifiers);
    button(harness, at, false, modifiers);
}

/// Presses at `from`, goes to `to` and calls `held` before the button is released.
fn drag(
    harness: &mut Harness<'_, Desk>,
    [from, to]: [Pos2; 2],
    modifiers: Modifiers,
    held: impl FnOnce(&mut Harness<'_, Desk>),
) {
    harness.hover_at(from);
    button(harness, from, true, modifiers);
    harness.hover_at(from.lerp(to, 0.5));
    harness.run();
    harness.hover_at(to);
    harness.run();
    held(harness);
    button(harness, to, false, modifiers);
}

fn selected(harness: &Harness<'_, Desk>) -> Vec<usize> {
    let desk = harness.state();
    (0..3)
        .filter(|place| desk.selection.contains(desk.id(*place)))
        .collect()
}

#[test]
fn a_click_selects_a_piece_and_ctrl_adds_another() {
    let mut harness = shown(three());
    let [first, second] = [0, 1].map(|place| harness.state().middle(place));
    click(&mut harness, first, Modifiers::NONE);
    assert_eq!(selected(&harness), [0]);
    click(&mut harness, second, Modifiers::COMMAND);
    assert_eq!(selected(&harness), [0, 1]);
    click(&mut harness, first, Modifiers::COMMAND);
    assert_eq!(selected(&harness), [1]);
    let beside = first + Vec2::new(0.0, -100.0);
    click(&mut harness, beside, Modifiers::NONE);
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn selection_and_focus_show_by_marks_of_their_own() {
    let mut harness = shown(three());
    let marks = |harness: &Harness<'_, Desk>| harness.output().shapes.len();
    let plain = marks(&harness);
    let id = harness.state().id(0);
    harness.state_mut().selection.replace([id], id);
    harness.run();
    let selected = marks(&harness);
    assert!(selected > plain, "{selected} shapes after {plain}");
    harness.key_press(Key::Tab);
    harness.run();
    let focused = marks(&harness);
    assert!(focused > selected, "{focused} shapes after {selected}");
}

#[test]
fn a_rectangle_selects_what_lies_wholly_inside() {
    let mut harness = shown(three());
    let desk = harness.state();
    let corners = [desk.at(-20.0, 130.0), desk.at(120.0, -20.0)];
    drag(&mut harness, corners, Modifiers::NONE, |_| ());
    assert_eq!(selected(&harness), [0, 1]);
    let desk = harness.state();
    let corners = [desk.at(50.0, 224.0), desk.at(120.0, 170.0)];
    drag(&mut harness, corners, Modifiers::NONE, |_| ());
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn a_drag_moves_a_piece_to_the_free_end_of_another() {
    let mut harness = shown(three());
    let desk = harness.state();
    let from = desk.middle(0);
    let near = desk.at(152.0, 103.0);
    drag(&mut harness, [from, near], Modifiers::NONE, |harness| {
        let desk = harness.state();
        assert!(desk.requests.is_empty());
        assert!(matches!(desk.canvas.gesture, Some(Gesture::Move { .. })));
    });
    let track = harness.state().editor.project().track();
    let start = track.piece(harness.state().id(0)).unwrap().curves()[0].start();
    assert!(start.position.distance(DVec2::new(100.0, 100.0)) < 1e-9);
    assert_eq!(track.connections().count(), 1);
}

#[test]
fn alt_places_without_snapping() {
    let mut harness = shown(three());
    let desk = harness.state();
    let way = [desk.middle(0), desk.at(152.0, 103.0)];
    drag(&mut harness, way, Modifiers::ALT, |_| ());
    let track = harness.state().editor.project().track();
    assert_eq!(track.connections().count(), 0);
    let start = track.piece(harness.state().id(0)).unwrap().curves()[0].start();
    assert!(start.position.distance(DVec2::new(102.0, 103.0)) < 0.1);
}

#[test]
fn the_dots_draw_what_joins_nothing() {
    let mut harness = shown(three());
    harness.state_mut().grid.snap = GridSnap::On;
    let desk = harness.state();
    let step = desk
        .editor
        .project()
        .settings()
        .grid_spacing()
        .millimetres();
    let way = [desk.middle(1), desk.at(73.0, -161.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    let track = harness.state().editor.project().track();
    let start = track.piece(harness.state().id(1)).unwrap().curves()[0].start();
    let on_grid = (start.position / step).round() * step;
    assert!(start.position.distance(on_grid) < 1e-9, "{start:?}");
    assert!(start.position.distance(DVec2::new(23.0, -161.0)) < step);
}

#[test]
fn a_read_only_plan_stays_as_it_is() {
    let mut harness = shown(three());
    harness.state_mut().access = PlanAccess::ReadOnly;
    let desk = harness.state();
    let way = [desk.middle(0), desk.at(50.0, 60.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    harness.run();
    assert_eq!(selected(&harness), [0]);
    assert!(harness.state().requests.is_empty());
}

#[test]
fn the_arrows_walk_from_piece_to_piece() {
    let mut harness = shown(three());
    harness.key_press(Key::Tab);
    harness.run();
    let focused = |harness: &Harness<'_, Desk>| harness.state().selection.focused();
    let ids = [0, 1, 2].map(|place| harness.state().id(place));
    assert_eq!(focused(&harness), Some(ids[0]));
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert_eq!(focused(&harness), Some(ids[1]));
    assert_eq!(selected(&harness), Vec::<usize>::new());
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowUp);
    harness.run();
    assert_eq!(selected(&harness), [1, 2]);
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(selected(&harness), [1]);
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(selected(&harness), Vec::<usize>::new());
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(selected(&harness), [2]);
    let requests = &harness.state().requests;
    assert!(matches!(requests.as_slice(), [PlanRequest::Inspect]));
}

#[test]
fn delete_takes_the_selection_away() {
    let mut harness = shown(three());
    let first = harness.state().middle(0);
    click(&mut harness, first, Modifiers::NONE);
    harness.key_press(Key::Delete);
    harness.run();
    let track = harness.state().editor.project().track();
    assert_eq!(track.pieces().count(), 2);
}

#[test]
fn alt_and_the_arrows_nudge_the_selection() {
    let mut harness = shown(three());
    let first = harness.state().middle(0);
    click(&mut harness, first, Modifiers::NONE);
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowDown);
    harness.run();
    harness.key_press_modifiers(Modifiers::ALT | Modifiers::SHIFT, Key::ArrowRight);
    harness.run();
    let desk = harness.state();
    let piece = desk.editor.project().track().piece(desk.id(0)).unwrap();
    let start = piece.curves()[0].start().position;
    assert!(start.distance(DVec2::new(10.0, -1.0)) < 1e-9);
}

#[test]
fn assistive_technology_finds_names_and_chooses_pieces() {
    let mut harness = shown(three());
    let name = format!("Straight {}", harness.state().id(1).number());
    let canvas = harness.get_by_label("Plan, layer 1");
    let role = canvas.accesskit_node().role();
    assert_eq!(role, Role::GraphicsDocument);
    let pieces = canvas.children_recursive();
    let pieces = pieces.filter(|node| node.accesskit_node().role() == Role::GraphicsObject);
    assert_eq!(pieces.count(), 3);
    harness.get_by_label(&name).click_accesskit();
    harness.run();
    assert_eq!(selected(&harness), [1]);
    let node = harness.get_by_label(&name);
    let node = node.accesskit_node();
    assert_eq!(node.is_selected(), Some(true));
    assert_eq!(node.description().as_deref(), Some("Selected"));

    let other = format!("Straight {}", harness.state().id(2).number());
    harness.get_by_label(&other).focus();
    harness.run();
    let desk = harness.state();
    assert_eq!(desk.selection.focused(), Some(desk.id(2)));
    assert!(harness.get_by_label(&other).accesskit_node().is_focused());

    let before = harness.state().camera();
    harness.get_by_label("Plan, layer 1").scroll_up();
    harness.run();
    assert!(harness.state().camera().centre.y > before.centre.y);
}

#[test]
fn the_wheel_scrolls_and_zooms_with_ctrl() {
    let mut harness = shown(three());
    let before = harness.state().camera();
    harness.hover_at(Pos2::new(100.0, 100.0));
    harness.run();
    let turn = |harness: &mut Harness<'_, Desk>, modifiers| {
        harness.event_modifiers(
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(0.0, 50.0),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Wheel,
                modifiers,
            },
            modifiers,
        );
        harness.run();
    };
    turn(&mut harness, Modifiers::NONE);
    let scrolled = harness.state().camera();
    assert!(scrolled.centre.y > before.centre.y);
    assert!((scrolled.scale - before.scale).abs() < f64::EPSILON);
    turn(&mut harness, Modifiers::COMMAND);
    assert!(harness.state().camera().scale > before.scale);
}

#[test]
fn zoom_to_fit_glides_to_the_whole_plan() {
    let mut harness = shown(three());
    let whole = harness.state().camera();
    harness.state_mut().canvas.zoom(Zoom::In);
    harness.run();
    assert!(harness.state().camera().scale > whole.scale);
    harness.state_mut().canvas.zoom(Zoom::Fit);
    harness.step();
    harness.step();
    let on_the_way = harness.state().camera().scale;
    harness.run_steps(60);
    let arrived = harness.state().camera();
    assert!(on_the_way > arrived.scale);
    assert_eq!(arrived, whole);
}

#[test]
fn space_and_a_drag_push_the_plan_and_select_nothing() {
    let mut harness = shown(three());
    let before = harness.state().camera();
    harness.key_press(Key::Tab);
    harness.run();
    harness.key_down(Key::Space);
    let way = [Pos2::new(300.0, 300.0), Pos2::new(340.0, 300.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    harness.key_up(Key::Space);
    harness.run();
    let after = harness.state().camera();
    let pushed = (before.centre.x - after.centre.x) * after.scale;
    assert!((pushed - 40.0).abs() < 7.0, "{pushed}");
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn a_drag_with_the_drawing_tool_goes_on_from_a_free_end() {
    let mut harness = shown(three());
    harness.state_mut().canvas.set_tool(Tool::Draw);
    let desk = harness.state();
    let way = [desk.at(101.0, 99.0), desk.at(150.0, 149.0)];
    drag(&mut harness, way, Modifiers::NONE, |harness| {
        assert!(harness.state().requests.is_empty());
    });
    let track = harness.state().editor.project().track();
    assert_eq!(track.pieces().len(), 4);
    assert_eq!(track.connections().count(), 1);
    let curve = track.pieces().last().unwrap().curves()[0];
    assert!(curve.start().position.distance(DVec2::new(100.0, 100.0)) < 1e-9);
    assert!(curve.start().tangent().distance(DVec2::X) < 1e-9);
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn drawn_track_keeps_the_minimum_radius_of_the_project() {
    let mut harness = shown(three());
    let desk = harness.state_mut();
    desk.canvas.set_tool(Tool::Draw);
    let settings = desk.editor.project().settings().clone();
    let minimum = Length::from_millimetres(360.0);
    let settings = settings.with_minimum_radius(Some(minimum)).unwrap();
    let edit = Command::ChangeSettings(settings);
    desk.editor.execute(edit).unwrap();
    let way = [desk.at(100.0, 100.0), desk.at(150.0, 149.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    let track = harness.state().editor.project().track();
    let curve = track.pieces().last().unwrap().curves()[0];
    let radius = curve.tightest().radius().unwrap();
    assert!((radius - minimum).abs() < Length::from_millimetres(1e-6));
}

#[test]
fn a_click_with_the_cutting_tool_makes_two_pieces() {
    let mut harness = shown(three());
    harness.state_mut().canvas.set_tool(Tool::Cut);
    let at = harness.state().middle(1);
    click(&mut harness, at, Modifiers::NONE);
    let track = harness.state().editor.project().track();
    assert_eq!(track.pieces().len(), 4);
    assert_eq!(track.connections().count(), 1);
}

#[test]
fn tools_change_nothing_on_a_plan_that_can_only_be_looked_at() {
    let mut harness = shown(three());
    harness.state_mut().access = PlanAccess::ReadOnly;
    let desk = harness.state();
    let way = [desk.at(100.0, 50.0), desk.at(150.0, 50.0)];
    let on_a_piece = desk.middle(0);
    for tool in [Tool::Draw, Tool::Cut] {
        harness.state_mut().canvas.set_tool(tool);
        drag(&mut harness, way, Modifiers::NONE, |_| ());
        click(&mut harness, on_a_piece, Modifiers::NONE);
    }
    assert!(harness.state().requests.is_empty());
}

#[test]
fn escape_puts_the_tool_away_before_the_selection() {
    let mut harness = shown(three());
    let at = harness.state().middle(1);
    click(&mut harness, at, Modifiers::NONE);
    harness.state_mut().canvas.set_tool(Tool::Draw);
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().canvas.tool(), Tool::Select);
    assert_eq!(selected(&harness), [1]);
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

/// The three straights with their six loose ends.
fn three_checked() -> Harness<'static, Desk> {
    let mut harness = shown(three());
    let desk = harness.state_mut();
    desk.findings = found_in(desk.editor.project());
    harness.run();
    harness
}

#[test]
fn a_click_on_a_marker_opens_its_finding() {
    let mut harness = three_checked();
    let place = harness.state().findings[3].place;
    let at = harness.state().at(place.x, place.y);
    click(&mut harness, at, Modifiers::NONE);
    let requests = &harness.state().requests;
    assert!(matches!(requests.as_slice(), [PlanRequest::OpenFinding(3)]));
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn assistive_technology_reads_and_opens_markers() {
    let mut harness = three_checked();
    let name = format!(
        "Note: Free end, Straight {}",
        harness.state().id(0).number()
    );
    let markers = harness.query_all_by_role_and_label(Role::GraphicsSymbol, &name);
    let markers: Vec<_> = markers.collect();
    assert_eq!(markers.len(), 2);
    markers[1].click_accesskit();
    drop(markers);
    harness.run();
    let requests = &harness.state().requests;
    assert!(matches!(requests.as_slice(), [PlanRequest::OpenFinding(1)]));
}

#[test]
fn markers_that_would_cover_each_other_become_one() {
    let mut harness = three_checked();
    for _ in 0..40 {
        harness.state_mut().canvas.zoom(Zoom::Out);
        harness.run();
    }
    let ends = harness.query_all_by_label_contains("Free end of").count();
    let symbols = harness.query_all_by_role(Role::GraphicsSymbol).count();
    let markers = symbols - ends;
    assert!((1..6).contains(&markers), "{markers}");
}

#[test]
fn a_place_out_of_view_is_brought_into_it() {
    let mut harness = three_checked();
    let before = harness.state().camera();
    harness.state_mut().canvas.reveal(DVec2::new(50.0, 100.0));
    harness.run_steps(60);
    assert_eq!(harness.state().camera(), before);
    let place = DVec2::new(5000.0, 100.0);
    harness.state_mut().canvas.reveal(place);
    harness.run_steps(60);
    let after = harness.state().camera();
    assert!(after.centre.distance(place) < 1e-9);
    assert!((after.scale - before.scale).abs() < f64::EPSILON);
}
