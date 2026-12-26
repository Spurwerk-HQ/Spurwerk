// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use spwk_track::api::DrawingShape;

use super::*;
use crate::test_plan::annotated;

/// What the last drawing object shows.
fn last(desk: &Desk) -> Option<&DrawingShape> {
    let drawings = desk.editor.project().track().drawings();
    drawings.last().map(|drawing| &drawing.shape)
}

#[test]
fn a_drag_draws_a_line_from_the_free_end_nearby() {
    let mut harness = shown(three());
    let line = Tool::Annotate(Figure::Line);
    harness.state_mut().canvas.set_tool(line);
    let desk = harness.state();
    let way = [desk.at(103.0, 2.0), desk.at(180.0, 40.0)];
    drag(&mut harness, way, Modifiers::NONE, |harness| {
        assert!(harness.state().requests.is_empty());
    });
    let desk = harness.state();
    let Some(DrawingShape::Line([from, to])) = last(desk) else {
        panic!("{:?}", last(desk));
    };
    assert!(from.distance(DVec2::new(100.0, 0.0)) < 1e-9);
    assert!(to.distance(DVec2::new(180.0, 40.0)) < 0.5);
    assert_eq!(desk.canvas.tool(), line);
}

#[test]
fn a_click_asks_for_the_text_of_a_note() {
    let mut harness = shown(three());
    let note = Tool::Annotate(Figure::Note);
    harness.state_mut().canvas.set_tool(note);
    let at = harness.state().at(50.0, 50.0);
    click(&mut harness, at, Modifiers::NONE);
    let requests = harness.state().requests.as_slice();
    let [PlanRequest::Annotate(Figure::Note, place)] = requests else {
        panic!("{requests:?}");
    };
    assert!(place.distance(DVec2::new(50.0, 50.0)) < 0.5);
}

#[test]
fn nothing_is_drawn_on_a_plan_that_can_only_be_read() {
    let mut harness = shown(three());
    harness.state_mut().access = PlanAccess::ReadOnly;
    let desk = harness.state();
    let way = [desk.at(10.0, 40.0), desk.at(80.0, 60.0)];
    for figure in Figure::ALL {
        let canvas = &mut harness.state_mut().canvas;
        canvas.set_tool(Tool::Annotate(figure));
        click(&mut harness, way[0], Modifiers::NONE);
        drag(&mut harness, way, Modifiers::NONE, |_| ());
    }
    assert!(harness.state().requests.is_empty());
}

#[test]
fn the_pointer_and_the_keys_find_drawing_objects_and_move_them() {
    let mut harness = shown(annotated());
    let desk = harness.state();
    let line = desk.editor.project().track().drawings().next();
    let line = line.unwrap().id;
    let [on_line, on_track] = [desk.at(50.0, 60.0), desk.middle(0)];
    click(&mut harness, on_line, Modifiers::NONE);
    assert_eq!(harness.state().selection.focused(), Some(line));
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    harness.run();
    let Some(DrawingShape::Line(ends)) = harness
        .state()
        .editor
        .project()
        .track()
        .drawing(line)
        .map(|drawing| drawing.shape.clone())
    else {
        panic!("the line is gone");
    };
    assert!((ends[0].y - 61.0).abs() < 1e-9, "{ends:?}");
    click(&mut harness, on_track, Modifiers::NONE);
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert_eq!(harness.state().selection.focused(), Some(line));
}

#[test]
fn a_marker_is_selected_and_moves() {
    let mut harness = shown(annotated());
    let place = |desk: &Desk| match last(desk) {
        Some(DrawingShape::Marker(marker)) => marker.at,
        other => panic!("{other:?}"),
    };
    let on_marker = harness.state().at(240.0, 20.0);
    click(&mut harness, on_marker, Modifiers::NONE);
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    harness.run();
    let at = place(harness.state());
    assert!((at - DVec2::new(240.0, 21.0)).length() < 1e-9, "{at}");
}

#[test]
fn a_screen_reader_hears_what_drawing_objects_say() {
    let harness = shown(annotated());
    let value = |name| {
        let node = harness.get_by_role_and_label(Role::GraphicsObject, name);
        node.accesskit_node().value()
    };
    assert_eq!(value("Line 3"), None);
    let measured = value("Dimension line 4").unwrap();
    assert!(measured.starts_with("100"), "{measured}");
    let text = value("Text 7: Station East");
    assert_eq!(text.as_deref(), Some("Station\nEast"));
    assert!(value("Note 8: Buy a signal").is_some());
    let marked = value("Marker 9: WinTrack 943");
    assert_eq!(marked.as_deref(), Some("WinTrack 943"));
}

#[test]
fn a_dimension_line_is_drawn_to_joints_and_to_track() {
    let line = editor_with(vec![straight(0.0, 0.0), straight(100.0, 0.0)]);
    let mut harness = shown(line);
    let tool = Tool::Annotate(Figure::Dimension);
    harness.state_mut().canvas.set_tool(tool);
    let desk = harness.state();
    let track = desk.editor.project().track();
    let joint = track.connections().next().unwrap().ends()[0];
    let joint = track.endpoint(joint).unwrap().position;
    let way = [desk.at(joint.x + 2.0, joint.y + 2.0), desk.at(40.0, 2.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    let Some(DrawingShape::Dimension(drawn)) = last(harness.state()) else {
        panic!("{:?}", last(harness.state()));
    };
    assert!(drawn.ends[0].distance(joint) < 1e-9, "{drawn:?}");
    assert!(drawn.ends[1].y.abs() < 1e-9, "{drawn:?}");
    assert!(drawn.anchors.iter().all(Option::is_some));
}
