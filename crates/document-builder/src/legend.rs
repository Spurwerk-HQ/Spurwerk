// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the lines of a plan mean.

use glam::DVec2;
use spwk_document::api::Anchor;
use spwk_document::api::Argument;
use spwk_document::api::Drawing;
use spwk_document::api::Ink;
use spwk_document::api::LEGEND_SAMPLE;
use spwk_document::api::Label;
use spwk_document::api::LegendEntry;
use spwk_document::api::LegendWidth;
use spwk_document::api::LineWeight;
use spwk_document::api::Shape;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::DrawingShape;
use spwk_track::api::Insulation;
use spwk_track::api::Layer;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use crate::annotation_drawing::diamond;
use crate::annotation_drawing::note_mark;
use crate::layer_tag::half_width;
use crate::layer_tag::tag;
use crate::part_text::third_party;
use crate::plan_document::PlanOptions;
use crate::plan_drawing::crossed_square;
use crate::plan_drawing::joint;
use crate::plan_drawing::track_sample;
use crate::plan_parts::alignment_cross;
use crate::sheet::grid_step;
use crate::sheet::straight;
use crate::shown_drawing::ShownDrawing;
use crate::shown_plan::ShownPlan;

/// From the lower edge of a sample to the baseline of a letter in it, in millimetres.
const BASELINE: f64 = 0.5;

/// The beds that the lines of track tell, and what they are called.
const MARKED_BEDS: [(BedChange, MessageId); 2] = [
    (
        BedChange::Cover(Cover::Hidden),
        MessageId::new("print-legend-hidden-track"),
    ),
    (
        BedChange::Support(Support::Bridge),
        MessageId::new("print-legend-bridge"),
    ),
];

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
                let mut sample = track(options.style.colours.ink(layer));
                if let Some(number) = self.layer_number(layer.id) {
                    let at = middle.with_x(half_width(number));
                    let after = middle.with_x(2.0 * half_width(number));
                    let ink = options.style.colours.ink(layer);
                    sample = vec![straight(after, right, ink, LineWeight::Track)];
                    sample.extend(tag(at, number));
                }
                entries.push(entry(sample, name));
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
        for (mark, meaning) in MARKED_BEDS {
            let mut beds = self.pieces.iter().map(|shown| shown.piece.bed);
            if beds.any(|bed| bed.with(mark) == bed) {
                let sample = track_sample(left, right, TrackBed::default().with(mark));
                entries.push(entry(sample, meaning.into()));
            }
        }
        if !self.placeholders.is_empty() {
            let placeholders = MessageId::new("print-legend-placeholder").into();
            entries.push(entry(crossed_square(middle).to_vec(), placeholders));
        }
        let is_marker =
            |drawing: &ShownDrawing<'_>| matches!(drawing.object.shape, DrawingShape::Marker(_));
        if self.drawings.iter().any(is_marker) {
            let markers = MessageId::new("print-legend-marker").into();
            entries.push(entry(diamond(middle).to_vec(), markers));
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
        entries.extend(self.sources.iter().filter_map(|source| {
            let mark = Text::Plain(format!("({})", self.mark_of(source)?));
            let baseline = middle.with_y(LEGEND_SAMPLE.y - BASELINE);
            let mark = Label::new(baseline, Anchor::Middle, mark, Ink::Primary);
            Some(LegendEntry {
                width: LegendWidth::Row,
                ..entry(vec![Shape::Label(mark)], third_party(source))
            })
        }));
        entries
    }

    /// The entries for a part of the plan on a page of its own.
    pub(crate) fn part_legend(&self, project: &Project, options: PlanOptions) -> Vec<LegendEntry> {
        let mark = alignment_cross(LEGEND_SAMPLE / 2.0, LEGEND_SAMPLE.y / 2.0);
        let meaning = MessageId::new("print-legend-alignment").into();
        let mut entries = vec![entry(mark.to_vec(), meaning)];
        entries.extend(self.legend(project, options));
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
        width: LegendWidth::Column,
    }
}
