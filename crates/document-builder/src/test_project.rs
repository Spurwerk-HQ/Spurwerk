// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects for tests.

use glam::DVec2;
use spwk_document::api::Area;
use spwk_document::api::Date;
use spwk_document::api::Drawing;
use spwk_document::api::PageFormat;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_document::api::Stroke;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_testkit::api::sample_project;

use crate::request::DocumentRequest;

pub(crate) fn request() -> DocumentRequest {
    DocumentRequest {
        language: "en-GB".to_owned(),
        lengths: LengthUnit::Millimetres,
        date: Some(Date {
            year: 2026,
            month: 12,
            day: 24,
        }),
        page: PageFormat::default(),
    }
}

/// Everything on a layer that is not shown.
pub(crate) fn hidden_circle() -> Project {
    let mut editor = Editor::new(sample_project());
    let mut layer = editor.project().track().layers().first().cloned().unwrap();
    layer.is_visible = false;
    editor.execute(Command::ChangeLayer(layer)).unwrap();
    editor.project().clone()
}

/// Panics if a point of `drawing` lies outside it.
pub(crate) fn assert_inside(drawing: &Drawing) {
    let area = |point: DVec2| {
        let is_inside = point.cmpge(DVec2::ZERO).all() && point.cmple(drawing.size).all();
        assert!(is_inside, "{point} of {}", drawing.size);
    };
    for shape in &drawing.shapes {
        match shape {
            Shape::Label(label) => area(label.at),
            Shape::Cutout(cutout) => {
                area(cutout.corner);
                area(cutout.corner + cutout.size);
            }
            Shape::Stroke(Stroke { path, .. }) | Shape::Area(Area { edge: path, .. }) => {
                area(path.start);
                for segment in &path.segments {
                    match *segment {
                        Segment::Line(end) | Segment::Cubic([.., end]) => area(end),
                    }
                }
            }
        }
    }
}
