// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A plan with the overlays of the canvas.

use eframe::egui::Ui;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::GridView;
use spwk_ui_canvas::api::Instrument;
use spwk_ui_canvas::api::PlanAccess;
use spwk_ui_canvas::api::PlanCanvas;
use spwk_ui_canvas::api::PlanView;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::Tool;
use spwk_ui_canvas::api::Wheel;
use spwk_ui_kit::api::RadioGroup;
use spwk_ui_kit::api::RadioLine;

use crate::demo_plan::DemoPlan;
use crate::demo_plan::demo_plan;
use crate::stage::Stage;

/// The height of the plan in controls.
const HEIGHT: f32 = 10.0;

const TOOLS: [(MessageId, Tool); 4] = [
    (MessageId::new("command-tool-select"), Tool::Select),
    (
        MessageId::new("command-tool-ruler"),
        Tool::Measure(Instrument::Ruler),
    ),
    (
        MessageId::new("command-tool-protractor"),
        Tool::Measure(Instrument::Protractor),
    ),
    (
        MessageId::new("command-tool-track-way"),
        Tool::Measure(Instrument::TrackWay),
    ),
];

/// The page with its plan once it was shown.
#[derive(Debug, Default)]
pub(crate) struct PlanPage(Option<Shown>);

#[derive(Debug)]
struct Shown {
    demo: DemoPlan,
    canvas: PlanCanvas,
    selection: Selection,
}

impl PlanPage {
    pub(crate) fn show(&mut self, ui: &mut Ui, stage: Stage<'_>, lengths: LengthUnit) {
        if self.0.is_none() {
            self.0 = Shown::new(stage);
        }
        let Some(shown) = &mut self.0 else {
            return;
        };
        stage.caption(ui, MessageId::new("gallery-plan-hint"));
        shown.tools(ui, stage);
        stage.boxed(ui, HEIGHT, |ui| shown.plan(ui, stage, lengths));
    }
}

impl Shown {
    fn new(stage: Stage<'_>) -> Option<Self> {
        let text = stage.text(MessageId::new("gallery-plan-text"));
        let demo = demo_plan(&text)?;
        let mut selection = Selection::default();
        if let Some(object) = demo.project.track().objects().next() {
            selection.choose(object.id());
        }
        Some(Self {
            demo,
            canvas: PlanCanvas::default(),
            selection,
        })
    }

    fn tools(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        let names = TOOLS.map(|(name, _)| stage.text(name));
        let names = names.each_ref().map(AsRef::as_ref);
        let label = stage.text(MessageId::new("gallery-plan-tool"));
        let current = self.canvas.tool();
        let current = TOOLS.iter().position(|(_, tool)| *tool == current);
        let group = RadioGroup::new("tool", &label, &names).line(RadioLine::Horizontal);
        let chosen = group.show(ui, stage.kit, current.unwrap_or_default());
        if let Some((_, tool)) = chosen.and_then(|index| TOOLS.get(index)) {
            self.canvas.set_tool(*tool);
        }
    }

    fn plan(&mut self, ui: &mut Ui, stage: Stage<'_>, lengths: LengthUnit) {
        let view = PlanView {
            kit: stage.kit,
            translator: stage.translator,
            project: &self.demo.project,
            wheel: Wheel::Scrolls,
            access: PlanAccess::ReadOnly,
            lengths,
            layer: None,
            grid: GridView::default(),
            heights: Some(&self.demo.heights),
            findings: &self.demo.findings,
            preview: &[],
        };
        // The plan is an example: what the user asks of it goes nowhere.
        let _ignored = self.canvas.show(ui, view, &mut self.selection);
    }
}
