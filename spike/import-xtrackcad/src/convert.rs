// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

mod corners;
mod curves;
mod drawings;
mod frame;
mod joints;
mod library;
mod paths;
mod stations;
mod tracks;
mod vehicles;

use std::collections::BTreeMap;

use crate::error::RecordError;
use crate::finding::{Finding, FindingReason};
use crate::geometry::Point;
use crate::plan::{
    ArticleRef, Attachment, ImportPlan, Label, LayerSettings, PlanLayer, SleeperMeasures,
};
use crate::scales::ScaleTable;
use crate::source::{self, Content, InchPoint, Layer, Layout, Note, NoteTarget, Object, Title};

pub use self::library::convert_library;

use self::frame::{Frame, millimetres};

/// How far two points may lie apart and still count as one: the distance within which `XTrackCAD`
/// joins two ends, 0.1 inch.
const JOIN_TOLERANCE_MM: f64 = 2.54;

/// Turns a layout into a plan in Spurwerk's terms.
#[must_use]
pub fn convert(layout: &Layout, scales: &ScaleTable) -> ImportPlan {
    let layers = LayerNumbers::new(layout);
    let mut plan = ImportPlan {
        title: title(layout),
        scale_name: layout.scale.clone(),
        scale: scales.get(&layout.scale),
        room: layout.room.map(|corner| Frame::LAYOUT.point(corner)),
        layers: layers.plan_layers(layout),
        findings: file_findings(layout, scales),
        omitted: layout.omitted.clone(),
        ..ImportPlan::default()
    };
    for object in &layout.objects {
        let layer = layers.number(object);
        plan.omitted.merge(&object.omitted);
        match &object.content {
            Content::Track(track) => tracks::add(&mut plan, object.line, layer, track, scales),
            Content::Structure(structure) => {
                drawings::add_structure(&mut plan, object.line, layer, structure);
            }
            Content::Drawing { origin, rotation_deg, line_type, segments } => {
                let frame = Frame::new(*origin, *rotation_deg);
                drawings::add(&mut plan, object.line, layer, &frame, *line_type, segments);
            }
            Content::Note(note) => add_note(&mut plan, object.line, layer, note),
            Content::Vehicle(record) => plan.vehicles.push(vehicles::owned(object.line, record)),
            Content::Other(keyword) => plan.findings.push(Finding {
                line: object.line,
                reason: FindingReason::NotImported(keyword.clone()),
            }),
        }
    }
    joints::add(&mut plan, layout);
    stations::add(&mut plan, layout);
    plan
}

fn title(layout: &Layout) -> String {
    let lines: Vec<&str> =
        layout.titles.iter().map(String::as_str).filter(|line| !line.is_empty()).collect();
    lines.join("\n")
}

fn file_findings(layout: &Layout, scales: &ScaleTable) -> Vec<Finding> {
    let cut_off =
        (!layout.is_complete).then_some(Finding { line: 0, reason: FindingReason::CutOff });
    let unknown_scale = scales
        .get(&layout.scale)
        .is_none()
        .then(|| Finding { line: 0, reason: FindingReason::UnknownScale(layout.scale.clone()) });
    let damaged = layout.damaged.iter().map(damage);
    cut_off.into_iter().chain(unknown_scale).chain(damaged).collect()
}

fn damage(&RecordError { line, problem }: &RecordError) -> Finding {
    Finding { line, reason: FindingReason::Damaged(problem) }
}

fn add_note(plan: &mut ImportPlan, line: usize, layer: usize, note: &Note) {
    let attachment = match &note.target {
        NoteTarget::None => None,
        NoteTarget::Web(address) => Some(Attachment::Web(address.clone())),
        NoteTarget::Document(path) => {
            let name = file_name(path).to_owned();
            let reason = FindingReason::DocumentToAttach(name.clone());
            plan.findings.push(Finding { line, reason });
            Some(Attachment::Document(name))
        }
    };
    let text = match (note.text.trim(), &attachment) {
        ("", None) => return,
        ("", Some(Attachment::Web(target) | Attachment::Document(target))) => target.clone(),
        (text, _) => text.to_owned(),
    };
    match note.position {
        Some(position) => {
            let position = layout_point(position);
            plan.labels.push(Label { layer, position, text, style: None, attachment });
        }
        None => plan.note = Some(text),
    }
}

fn layer_settings(settings: &source::LayerSettings) -> LayerSettings {
    let limit = |value: f64| (value > 0.0).then_some(value);
    LayerSettings {
        smallest_radius_mm: limit(settings.smallest_radius).map(millimetres),
        largest_grade_percent: limit(settings.largest_grade),
        sleepers: SleeperMeasures {
            length_mm: millimetres(settings.sleeper_length),
            width_mm: millimetres(settings.sleeper_width),
            spacing_mm: millimetres(settings.sleeper_spacing),
        },
    }
}

/// The last part of a path of any system.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn layout_point(point: InchPoint) -> Point {
    Frame::LAYOUT.point(point)
}

/// Returns the article a title names, or `None` without a manufacturer or an article number.
fn article(title: &Title) -> Option<ArticleRef> {
    (!title.manufacturer.is_empty() && !title.part.is_empty()).then(|| ArticleRef {
        brand: title.manufacturer.clone(),
        number: title.part.clone(),
        name: title.description.clone(),
    })
}

/// The places of the file's layers in the plan: those the file defines and those only used.
struct LayerNumbers(BTreeMap<u32, usize>);

impl LayerNumbers {
    fn new(layout: &Layout) -> Self {
        let defined = layout.layers.iter().map(|layer| layer.number);
        let used = layout.objects.iter().map(|object| object.layer);
        let mut numbers: Vec<u32> = defined.chain(used).collect();
        numbers.sort_unstable();
        numbers.dedup();
        Self(numbers.into_iter().enumerate().map(|(place, number)| (number, place)).collect())
    }

    fn number(&self, object: &Object) -> usize {
        self.0.get(&object.layer).copied().unwrap_or(0)
    }

    /// The places of those layers that exist.
    fn places(&self, numbers: &[u32]) -> Vec<usize> {
        numbers.iter().filter_map(|number| self.0.get(number).copied()).collect()
    }

    fn plan_layers(&self, layout: &Layout) -> Vec<PlanLayer> {
        let defined: BTreeMap<u32, &Layer> =
            layout.layers.iter().map(|layer| (layer.number, layer)).collect();
        self.0
            .keys()
            .map(|number| {
                let layer = defined.get(number);
                PlanLayer {
                    name: layer.map(|layer| layer.name.clone()).filter(|name| !name.is_empty()),
                    is_visible: layer.is_none_or(|layer| layer.is_visible),
                    is_locked: layer.is_some_and(|layer| layer.is_frozen),
                    is_module: layer.is_some_and(|layer| layer.is_module),
                    colour: layer.and_then(|layer| layer.colour),
                    linked: layer.map_or_else(Vec::new, |layer| self.places(&layer.linked)),
                    settings: layer.and_then(|layer| layer.settings.as_ref()).map(layer_settings),
                }
            })
            .collect()
    }
}
