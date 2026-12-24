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

use crate::plan_document::PlanOptions;
use crate::plan_document::PlannedTrack;
use crate::plan_drawing::grid_step;
use crate::plan_drawing::joint;
use crate::plan_drawing::straight;

impl PlannedTrack<'_> {
    /// The entries for everything that the plan shows.
    pub(crate) fn legend(&self, project: &Project, options: PlanOptions) -> Vec<LegendEntry> {
        let middle = LEGEND_SAMPLE / 2.0;
        let [left, right] = [middle.with_x(0.0), middle.with_x(LEGEND_SAMPLE.x)];
        let line = |ink, weight| vec![straight(left, right, ink, weight)];
        let track = |ink| line(ink, LineWeight::Track);
        let mut entries = Vec::new();
        for layer in self.layers.values() {
            entries.push(entry(
                track(options.colours.ink(layer)),
                self.track_name(layer),
            ));
        }
        let joined = |insulation| {
            let mut shapes = track(Ink::Primary);
            shapes.extend(joint(middle, DVec2::NEG_Y, insulation));
            shapes
        };
        let joints = MessageId::new("print-legend-joint").into();
        entries.push(entry(joined(Insulation::None), joints));
        let is_insulated = |one: spwk_track::api::Connection| one.insulation() != Insulation::None;
        if project.track().connections().any(is_insulated) {
            let insulated = MessageId::new("print-legend-insulated-joint").into();
            entries.push(entry(joined(Insulation::Both), insulated));
        }
        let step = vec![(
            "spacing",
            Argument::Length(grid_step(project, options.scale)),
        )];
        let grid = Text::Message(MessageId::new("print-legend-grid"), step);
        entries.push(entry(line(Ink::Grid, LineWeight::Fine), grid));
        entries
    }

    /// What the track of `layer` is called; a single layer without a colour needs no name.
    fn track_name(&self, layer: &Layer) -> Text {
        if self.layers.len() == 1 && layer.colour.is_none() {
            return MessageId::new("print-legend-track").into();
        }
        if layer.name.is_empty() {
            let number = Argument::Text(layer.id.number().to_string());
            let id = MessageId::new("layer-without-name");
            return Text::Message(id, vec![("number", number)]);
        }
        Text::Plain(layer.name.clone())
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
