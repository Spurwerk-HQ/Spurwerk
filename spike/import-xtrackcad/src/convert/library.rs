// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::catalogue::{
    CatalogueImport, EntryLabel, OutlineText, PierHeight, StructureEntry, TrackEntry, VehicleEntry,
};
use crate::finding::{Finding, FindingReason};
use crate::scales::ScaleTable;
use crate::source::{
    Adjustable, Compound, DrawingSegment, Endpoint, Library, LibraryContent, LibraryItem,
    ObjectSegment,
};
use crate::style::{LineType, Shape};

use super::damage;
use super::drawings;
use super::frame::{Frame, millimetres};
use super::paths;
use super::tracks;
use super::vehicles;

/// Turns a parameter file into Catalogue entries in Spurwerk's terms.
#[must_use]
pub fn convert_library(library: &Library, scales: &ScaleTable) -> CatalogueImport {
    let mut import = CatalogueImport {
        name: library.name.clone(),
        findings: library.damaged.iter().map(damage).collect(),
        ..CatalogueImport::default()
    };
    for item in &library.items {
        import.omitted.merge(&item.omitted);
        match &item.content {
            LibraryContent::Track { compound, ends, adjustable } => {
                add_track(&mut import, item, compound, ends, *adjustable, scales);
            }
            LibraryContent::Structure { compound, piers } => {
                let title = &compound.title;
                import.structures.push(StructureEntry {
                    label: label(item, &title.manufacturer, &title.description, &title.part),
                    outline: drawings::structure_shapes(compound, LineType::Solid),
                    texts: texts(compound),
                    pier_heights: piers
                        .iter()
                        .map(|pier| PierHeight {
                            height_mm: millimetres(pier.height),
                            name: pier.name.clone(),
                        })
                        .collect(),
                });
            }
            LibraryContent::Vehicle(record) => import.vehicles.push(VehicleEntry {
                label: label(item, &record.manufacturer, &record.description, &record.part),
                model: vehicles::model(record),
            }),
            LibraryContent::Other(keyword) => import.findings.push(Finding {
                line: item.line,
                reason: FindingReason::NotImported(keyword.clone()),
            }),
        }
    }
    import
}

fn label(item: &LibraryItem, brand: &str, name: &str, number: &str) -> EntryLabel {
    EntryLabel {
        line: item.line,
        brand: brand.to_owned(),
        number: (!number.is_empty()).then(|| number.to_owned()),
        name: name.to_owned(),
        heading: item.heading.clone(),
        scale: item.scale.clone(),
    }
}

fn add_track(
    import: &mut CatalogueImport,
    item: &LibraryItem,
    compound: &Compound,
    ends: &[Endpoint],
    adjustable: Option<Adjustable>,
    scales: &ScaleTable,
) {
    let ends: Vec<_> = ends.iter().map(tracks::end).collect();
    let (paths, reasons) = paths::of_compound(compound, &ends);
    import.findings.extend(reasons.into_iter().map(|reason| Finding { line: item.line, reason }));
    let title = &compound.title;
    import.tracks.push(TrackEntry {
        label: label(item, &title.manufacturer, &title.description, &title.part),
        kind: tracks::kind(&ends, &paths),
        gauge_mm: item.scale.as_ref().and_then(|name| scales.get(name)).map(|scale| scale.gauge_mm),
        ends,
        paths,
        outline: outline(compound),
        adjustable_mm: adjustable
            .map(|range| (millimetres(range.shortest), millimetres(range.longest))),
    });
}

fn outline(compound: &Compound) -> Vec<Shape> {
    drawing_segments(compound)
        .filter_map(|segment| match segment {
            DrawingSegment::Shape(drawn) => {
                Some(drawings::shape(drawn, &Frame::LAYOUT, LineType::Solid))
            }
            DrawingSegment::Text(_) => None,
        })
        .collect()
}

fn texts(compound: &Compound) -> Vec<OutlineText> {
    drawing_segments(compound)
        .filter_map(|segment| match segment {
            DrawingSegment::Text(drawn) => Some(OutlineText {
                position: Frame::LAYOUT.point(drawn.position),
                text: drawn.text.clone(),
                style: drawings::text_style(drawn, &Frame::LAYOUT),
            }),
            DrawingSegment::Shape(_) => None,
        })
        .collect()
}

fn drawing_segments(compound: &Compound) -> impl Iterator<Item = &DrawingSegment> {
    compound.segments.iter().filter_map(|segment| match segment {
        ObjectSegment::Drawing(segment) => Some(segment),
        ObjectSegment::Track(..) => None,
    })
}
