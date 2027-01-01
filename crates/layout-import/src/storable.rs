// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a Project can store of a layout: texts up to a length, and only what makes sense.

use std::borrow::Cow;
use std::sync::Arc;

use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::is_gauge;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_shared_kernel::api::LONGEST_TEXT;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::is_storable_text;
use spwk_shared_kernel::api::plain_line;
use spwk_shared_kernel::api::plain_text;
use spwk_shared_kernel::api::shortened;
use spwk_track::api::DrawingShape;
use spwk_track::api::ImportedAs;
use spwk_track::api::NewDrawing;

/// The label as lines that are shown as they are written.
fn plain_label(label: &Arc<ImportedAs>) -> Arc<ImportedAs> {
    let texts = [&label.tool, &label.brand, &label.number, &label.name];
    let [tool, brand, number, name] = texts.map(|text| plain_line(text));
    if [&tool, &brand, &number, &name]
        .iter()
        .all(|text| matches!(text, Cow::Borrowed(_)))
    {
        return Arc::clone(label);
    }
    Arc::new(ImportedAs {
        tool: tool.into_owned(),
        brand: brand.into_owned(),
        number: number.into_owned(),
        name: name.into_owned(),
    })
}

/// Collects what the user has to know about the parts that a Project cannot store as the file has
/// them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Storable {
    pub(crate) problems: Vec<LayoutProblem>,
}

impl Storable {
    /// The gauge, unless no track can have it.
    pub(crate) fn gauge(&mut self, gauge: Option<Length>) -> Option<Length> {
        let possible = gauge.filter(|gauge| is_gauge(*gauge));
        if possible != gauge {
            self.tell(None, LayoutProblemKind::NoGauge);
        }
        possible
    }

    /// Takes out what disguises a text and leaves the beginning of one that is too long.
    pub(crate) fn cut(&mut self, line: Option<usize>, text: &mut String) {
        if let Cow::Owned(plain) = plain_text(text) {
            *text = plain;
        }
        let end = shortened(text, LONGEST_TEXT).len();
        if end < text.len() {
            text.truncate(end);
            self.tell(line, LayoutProblemKind::CutText);
        }
    }

    /// What the file calls something, without what disguises it, unless that is too long. The
    /// beginning of an article number would name another article.
    pub(crate) fn label(
        &mut self,
        line: usize,
        label: Option<&Arc<ImportedAs>>,
    ) -> Option<Arc<ImportedAs>> {
        let storable = label.map(plain_label).filter(|label| {
            let texts = [&label.tool, &label.brand, &label.number, &label.name];
            texts.into_iter().all(|text| is_storable_text(text))
        });
        if storable.is_none() && label.is_some() {
            self.tell(Some(line), LayoutProblemKind::LongLabel);
        }
        storable
    }

    /// The ways of a piece with names of its positions that are not too long; `None` if they make
    /// no shape.
    pub(crate) fn geometry(
        &mut self,
        line: usize,
        geometry: &TrackGeometry,
    ) -> Option<TrackGeometry> {
        let positions = geometry.positions();
        if positions.iter().all(|one| is_storable_text(&one.name)) {
            return Some(geometry.clone());
        }
        let positions = positions.iter().map(|position| {
            let mut name = position.name.clone();
            self.cut(Some(line), &mut name);
            let ways = position.routes.iter().map(|way| way.curves().to_vec());
            (name, ways.collect())
        });
        TrackGeometry::new(geometry.endpoints().to_vec(), positions).ok()
    }

    /// The drawing with texts that are not too long; `None` if nothing is left to see.
    pub(crate) fn drawing(&mut self, drawn: &ImportedDrawing) -> Option<NewDrawing> {
        let mut drawing = drawn.drawing.clone();
        self.shorten(drawn.line, &mut drawing.shape);
        drawing.is_valid().then_some(drawing)
    }

    fn shorten(&mut self, line: usize, shape: &mut DrawingShape) {
        match shape {
            DrawingShape::Text(label) => self.cut(Some(line), &mut label.text),
            DrawingShape::Note(note) => self.cut(Some(line), &mut note.text),
            DrawingShape::Marker(marker) => {
                if let Some(label) = self.label(line, Some(&marker.imported_as)) {
                    marker.imported_as = label;
                } else {
                    // The place alone is worth a marker.
                    let mut tool = marker.imported_as.tool.clone();
                    self.cut(Some(line), &mut tool);
                    marker.imported_as = Arc::new(ImportedAs {
                        tool,
                        brand: String::new(),
                        number: String::new(),
                        name: String::new(),
                    });
                }
            }
            DrawingShape::Group(group) => {
                group.imported_as = self.label(line, group.imported_as.as_ref());
                for figure in &mut group.figures {
                    self.shorten(line, &mut figure.shape);
                }
            }
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_) => {}
        }
    }

    /// Tells a problem, once for each place.
    fn tell(&mut self, line: Option<usize>, kind: LayoutProblemKind) {
        let problem = LayoutProblem { line, kind };
        if self.problems.last() != Some(&problem) {
            self.problems.push(problem);
        }
    }
}
