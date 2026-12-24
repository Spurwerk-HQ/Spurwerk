// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

mod curves;
mod drawings;
mod frame;
mod joints;
mod library;
mod paths;
mod stations;
mod tracks;

use std::collections::BTreeMap;

use crate::error::RecordError;
use crate::finding::{Finding, FindingReason};
use crate::geometry::Point;
use crate::plan::{ArticleRef, ImportPlan, Label, PlanLayer};
use crate::scales::ScaleTable;
use crate::source::{Content, InchPoint, Layer, Layout, Note, Object, Title};

pub use self::library::convert_library;

use self::frame::Frame;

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
        ..ImportPlan::default()
    };
    for object in &layout.objects {
        let layer = layers.number(object);
        match &object.content {
            Content::Track(track) => tracks::add(&mut plan, object.line, layer, track, scales),
            Content::Structure(structure) => {
                drawings::add_structure(&mut plan, object.line, layer, structure);
            }
            Content::Drawing { origin, rotation_deg, segments } => {
                let frame = Frame::new(*origin, *rotation_deg);
                drawings::add(&mut plan, object.line, layer, &frame, segments);
            }
            Content::Note(note) => add_note(&mut plan, layer, note),
            Content::Vehicle => plan.vehicles += 1,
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

fn add_note(plan: &mut ImportPlan, layer: usize, note: &Note) {
    let text = note.text.trim().to_owned();
    if text.is_empty() {
        return;
    }
    match note.position {
        Some(position) => {
            plan.labels.push(Label { layer, position: layout_point(position), text });
        }
        None => plan.note = Some(text),
    }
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
                }
            })
            .collect()
    }
}
