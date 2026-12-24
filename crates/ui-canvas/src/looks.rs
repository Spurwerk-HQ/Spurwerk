// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Comparisons of the plan with reference images.
//!
//! They run on Windows, whose software renderer is part of the system. `UPDATE_SNAPSHOTS=1` writes
//! new references, each of which a person looks at.

use std::sync::Arc;

use eframe::egui::Event;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use eframe::egui::Pos2;
use eframe::egui::Vec2;
use eframe::egui_wgpu::RendererOptions;
use egui_kittest::Harness;
use egui_kittest::wgpu::WgpuTestRenderer;
use egui_kittest::wgpu::create_render_state;
use egui_kittest::wgpu::default_wgpu_setup;
use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_project::api::Command;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

use crate::api::install;
use crate::gesture::GridSnap;
use crate::measurement::Instrument;
use crate::navigation::Wheel;
use crate::plan_canvas::PlanAccess;
use crate::plan_canvas::PlanCanvas;
use crate::plan_canvas::PlanView;
use crate::selection::Selection;
use crate::test_plan::annotated;
use crate::test_plan::editor_with;
use crate::test_plan::found_in;
use crate::test_plan::piece_id;
use crate::test_plan::straight;
use crate::tool::Tool;

const SIZE: Vec2 = Vec2::new(480.0, 320.0);

/// The whole of `project` with its second object selected.
fn compare(project: Arc<Project>, name: &str) {
    compare_after(project, name, Tool::Select, &[]);
}

/// The same after clicks at these places of the window with `tool`.
fn compare_after(project: Arc<Project>, name: &str, tool: Tool, clicks: &[Pos2]) {
    let state = create_render_state(default_wgpu_setup(), RendererOptions::PREDICTABLE);
    install(&state);
    let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
    let installed = kit.clone();
    let translator = Translator::new(&Languages::bundled().unwrap(), "en-GB").unwrap();
    let mut selection = Selection::default();
    let objects = project.track().objects().nth(1);
    selection.choose(objects.unwrap().id());
    let findings = found_in(&project);
    let mut canvas = PlanCanvas::default();
    canvas.set_tool(tool);
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(move |context| installed.install(context, &[]))
        .build_ui(move |ui| {
            let view = PlanView {
                kit: &kit,
                translator: &translator,
                project: &project,
                wheel: Wheel::Scrolls,
                access: PlanAccess::Editable,
                lengths: LengthUnit::Millimetres,
                layer: None,
                grid_snap: GridSnap::Off,
                findings: &findings,
            };
            assert!(canvas.show(ui, view, &mut selection).is_none());
        });
    harness.run();
    for click in clicks {
        harness.hover_at(*click);
        for pressed in [true, false] {
            harness.event(Event::PointerButton {
                pos: *click,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            harness.run();
        }
    }
    harness.snapshot(name);
}

#[test]
fn whole_layout() {
    compare(oval(), "whole-layout");
}

#[test]
fn sleepers() {
    compare(short_bend(), "sleepers");
}

#[test]
fn insulated_joints() {
    compare(insulated_line(), "insulated-joints");
}

#[test]
fn findings() {
    compare(faulty(), "findings");
}

#[test]
fn drawing_objects() {
    compare(Arc::new(annotated().project().clone()), "drawing-objects");
}

#[test]
fn ruler() {
    let points = [Pos2::new(100.0, 200.0), Pos2::new(340.0, 120.0)];
    compare_after(oval(), "ruler", Tool::Measure(Instrument::Ruler), &points);
}

#[test]
fn protractor() {
    let points = [
        Pos2::new(140.0, 220.0),
        Pos2::new(340.0, 200.0),
        Pos2::new(220.0, 100.0),
    ];
    compare_after(
        oval(),
        "protractor",
        Tool::Measure(Instrument::Protractor),
        &points,
    );
}

/// A straight of 100 mm and a bend after it.
fn short_bend() -> Arc<Project> {
    let start = straight(0.0, 0.0);
    let radius = Length::from_millimetres(200.0);
    let bend = Curve::arc(start.end(), radius, Side::Left, Angle::from_degrees(30.0)).unwrap();
    Arc::new(editor_with(vec![start, bend]).project().clone())
}

/// Four straights in a line whose joints interrupt the left rail, the right one and both.
fn insulated_line() -> Arc<Project> {
    let mut editor = editor_with([0.0, 100.0, 200.0, 300.0].map(|x| straight(x, 0.0)).into());
    for (place, insulation) in [Insulation::Left, Insulation::Right, Insulation::Both]
        .into_iter()
        .enumerate()
    {
        let end = EndpointRef {
            piece: piece_id(editor.project(), place),
            index: EndpointIndex(1),
        };
        editor.execute(Command::Insulate(end, insulation)).unwrap();
    }
    Arc::new(editor.project().clone())
}

/// A bend below the minimum radius between a gap and a free end.
fn faulty() -> Arc<Project> {
    let start = straight(0.0, 0.0);
    let after_gap = Pose::new(DVec2::new(104.0, 0.0), Angle::ZERO);
    let radius = Length::from_millimetres(200.0);
    let bend = Curve::arc(after_gap, radius, Side::Left, Angle::from_degrees(40.0)).unwrap();
    let mut editor = editor_with(vec![start, bend]);
    let settings = editor.project().settings().clone();
    let minimum = Some(Length::from_millimetres(360.0));
    let settings = settings.with_minimum_radius(minimum).unwrap();
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    Arc::new(editor.project().clone())
}

/// An oval of two straights and four quarter circles.
fn oval() -> Arc<Project> {
    let straight = |at| Curve::straight(at, Length::from_millimetres(300.0)).unwrap();
    let quarter = |at| {
        let radius = Length::from_millimetres(200.0);
        Curve::arc(at, radius, Side::Left, Angle::from_degrees(90.0)).unwrap()
    };
    let mut at = Pose::new(DVec2::ZERO, Angle::ZERO);
    let mut curves = Vec::new();
    for _ in 0..2 {
        for piece in [&straight as &dyn Fn(Pose) -> Curve, &quarter, &quarter] {
            let curve = piece(at);
            at = curve.end();
            curves.push(curve);
        }
    }
    Arc::new(editor_with(curves).project().clone())
}
