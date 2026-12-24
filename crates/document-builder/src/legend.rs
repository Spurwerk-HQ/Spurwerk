// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the lines of a plan mean.

use glam::DVec2;
use spwk_document::api::Argument;
use spwk_document::api::Drawing;
use spwk_document::api::Ink;
use spwk_document::api::LEGEND_SAMPLE;
use spwk_document::api::LegendEntry;
use spwk_document::api::LineWeight;
use spwk_document::api::Shape;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Insulation;
use spwk_track::api::Layer;

use crate::annotation_drawing::note_mark;
use crate::plan_document::PlanOptions;
use crate::plan_drawing::joint;
use crate::sheet::grid_step;
use crate::sheet::straight;
use crate::shown_plan::ShownPlan;

impl ShownPlan<'_> {
    /// The entries for everything that the plan shows.
    pub(crate) fn legend(&self, project: &Project, options: PlanOptions) -> Vec<LegendEntry> {
        let middle = LEGEND_SAMPLE / 2.0;
        let [left, right] = [middle.with_x(0.0), middle.with_x(LEGEND_SAMPLE.x)];
        let line = |ink, weight| vec![straight(left, right, ink, weight)];
        let track = |ink| line(ink, LineWeight::Track);
        let mut entries = Vec::new();
        for layer in self.layers.values() {
            if let Some(name) = self.layer_name(layer) {
                entries.push(entry(track(options.style.colours.ink(layer)), name));
            }
        }
        let joined = |insulation| {
            let mut shapes = track(Ink::Primary);
            shapes.extend(joint(middle, DVec2::NEG_Y, insulation));
            shapes
        };
        if !self.pieces.is_empty() {
            let joints = MessageId::new("print-legend-joint").into();
            entries.push(entry(joined(Insulation::None), joints));
        }
        let is_insulated = |one: spwk_track::api::Connection| one.insulation() != Insulation::None;
        if project.track().connections().any(is_insulated) {
            let insulated = MessageId::new("print-legend-insulated-joint").into();
            entries.push(entry(joined(Insulation::Both), insulated));
        }
        if !self.notes.is_empty() {
            let notes = MessageId::new("print-legend-note").into();
            entries.push(entry(note_mark(middle).to_vec(), notes));
        }
        let step = vec![(
            "spacing",
            Argument::Length(grid_step(project, options.scale)),
        )];
        let grid = Text::Message(MessageId::new("print-legend-grid"), step);
        entries.push(entry(line(Ink::Grid, LineWeight::Fine), grid));
        entries
    }

    /// What is on `layer`; a single layer without a colour needs no name, and nothing at all if it
    /// holds no track.
    fn layer_name(&self, layer: &Layer) -> Option<Text> {
        if self.layers.len() == 1 && layer.colour.is_none() {
            let track = MessageId::new("print-legend-track");
            return (!self.pieces.is_empty()).then_some(track.into());
        }
        if layer.name.is_empty() {
            let number = Argument::Text(layer.id.number().to_string());
            let id = MessageId::new("layer-without-name");
            return Some(Text::Message(id, vec![("number", number)]));
        }
        Some(Text::Plain(layer.name.clone()))
    }
}

const fn entry(shapes: Vec<Shape>, meaning: Text) -> LegendEntry {
    LegendEntry {
        sample: Drawing {
            size: LEGEND_SAMPLE,
            shapes,
        },
        meaning,
    }
}
