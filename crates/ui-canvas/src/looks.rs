// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Comparisons of the plan with reference images.
//!
//! They run on Windows, whose software renderer is part of the system. `UPDATE_SNAPSHOTS=1` writes
//! new references, each of which a person looks at.

mod plans;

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
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_testkit::api::draw_alone;
use spwk_testkit::api::sample_drawings;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

use crate::api::install;
use crate::grid_view::GridView;
use crate::measurement::Instrument;
use crate::navigation::Wheel;
use crate::plan_canvas::PlanAccess;
use crate::plan_canvas::PlanCanvas;
use crate::plan_canvas::PlanView;
use crate::selection::Selection;
use crate::test_plan::annotated;
use crate::test_plan::every_kind;
use crate::test_plan::found_in;
use crate::test_plan::with_placeholder;
use crate::tool::Tool;
use plans::climbing;
use plans::faulty;
use plans::insulated_line;
use plans::on_every_bed;
use plans::oval;
use plans::short_bend;

const SIZE: Vec2 = Vec2::new(480.0, 320.0);

/// The whole of `project` with its second object selected.
fn compare(project: Arc<Project>, name: &str) {
    compare_after(project, name, Tool::Select, &[]);
}

/// The same after clicks at these places of the window with `tool`.
fn compare_after(project: Arc<Project>, name: &str, tool: Tool, clicks: &[Pos2]) {
    draw_alone(|| draw_after(project, name, tool, clicks));
}

fn draw_after(project: Arc<Project>, name: &str, tool: Tool, clicks: &[Pos2]) {
    let state = create_render_state(default_wgpu_setup(), RendererOptions::PREDICTABLE);
    install(&state);
    let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
    let installed = kit.clone();
    let translator = Translator::new(&Languages::bundled().unwrap(), "en-GB").unwrap();
    let mut selection = Selection::default();
    let objects = project.track().objects().nth(1);
    selection.choose(objects.unwrap().id());
    let findings = found_in(&project);
    let heights = project.track().heights();
    let mut canvas = PlanCanvas::default();
    canvas.set_tool(tool);
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(move |context| installed.install(context, &[]))
        .build_ui(move |ui| {
            let view = PlanView {
                preview: &[],
                kit: &kit,
                translator: &translator,
                project: &project,
                wheel: Wheel::Scrolls,
                access: PlanAccess::Editable,
                lengths: LengthUnit::Millimetres,
                layer: None,
                grid: GridView::default(),
                heights: Some(&heights),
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

/// Two plans in one window, each with its own part of it.
#[test]
fn two_plans() {
    draw_alone(draw_two_plans);
}

fn draw_two_plans() {
    let state = create_render_state(default_wgpu_setup(), RendererOptions::PREDICTABLE);
    install(&state);
    let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
    let installed = kit.clone();
    let translator = Translator::new(&Languages::bundled().unwrap(), "en-GB").unwrap();
    let mut plans = [oval(), short_bend()].map(|project| (PlanCanvas::default(), project));
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(move |context| installed.install(context, &[]))
        .build_ui(move |ui| {
            ui.columns(plans.len(), |columns| {
                for (place, (ui, (canvas, project))) in
                    columns.iter_mut().zip(&mut plans).enumerate()
                {
                    let view = PlanView {
                        preview: &[],
                        kit: &kit,
                        translator: &translator,
                        project,
                        wheel: Wheel::Scrolls,
                        access: PlanAccess::ReadOnly,
                        lengths: LengthUnit::Millimetres,
                        layer: None,
                        grid: GridView::default(),
                        heights: None,
                        findings: &[],
                    };
                    let request =
                        ui.push_id(place, |ui| canvas.show(ui, view, &mut Selection::default()));
                    assert!(request.inner.is_none());
                }
            });
        });
    harness.run();
    harness.snapshot("two-plans");
}

#[test]
fn whole_layout() {
    compare(oval(), "whole-layout");
}

#[test]
fn track_of_every_kind() {
    compare(every_kind(), "track-of-every-kind");
}

#[test]
fn drawings_of_their_own_look() {
    compare(Arc::new(sample_drawings()), "drawings");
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
fn track_beds() {
    compare(on_every_bed(), "track-beds");
}

#[test]
fn heights() {
    compare(climbing(), "heights");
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
fn placeholder() {
    compare(Arc::new(with_placeholder()), "placeholder");
}

#[test]
fn ruler() {
    let points = [Pos2::new(100.0, 200.0), Pos2::new(340.0, 120.0)];
    compare_after(oval(), "ruler", Tool::Measure(Instrument::Ruler), &points);
}

#[test]
fn track_way() {
    let points = [Pos2::new(200.0, 265.0), Pos2::new(250.0, 36.0)];
    let tool = Tool::Measure(Instrument::TrackWay);
    compare_after(oval(), "track-way", tool, &points);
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
