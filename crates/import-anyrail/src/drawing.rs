// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Turns buildings, lines, areas, texts and rulers into drawings.

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::drawn_size;
use spwk_ports_interchange::api::united;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingLook;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Label;
use spwk_track::api::NewDrawing;
use spwk_track::api::Purpose;

use crate::budget::Budget;
use crate::budget::Spent;
use crate::geometry;
use crate::outline;
use crate::outline::Course;
use crate::pen;
use crate::pen::Paint;
use crate::plan::DrawnThing;
use crate::schema::ClassLayout;
use crate::schema::Name;
use crate::schema::drawing;
use crate::schema::object;
use crate::schema::part;
use crate::value::Node;

/// The figures of a part.
const FIGURES: [(Name, FigureKind); 7] = [
    (Name::Polygons, FigureKind::Polygon),
    (Name::Rectangles, FigureKind::Rectangle),
    (Name::Ellipses, FigureKind::Ellipse),
    (Name::Lines, FigureKind::Straight),
    (Name::Arcs, FigureKind::Arc),
    (Name::DrawnStraights, FigureKind::Straight),
    (Name::DrawnCurves, FigureKind::Arc),
];

#[derive(Clone, Copy, Debug)]
enum FigureKind {
    Polygon,
    Rectangle,
    Ellipse,
    Straight,
    Arc,
}

/// What the drawings of a plan may still take, since many lines and parts may name the same figure.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawingBudget {
    /// The figures and corners that are read.
    corners: Budget,
    /// What is made of them, as [`drawn_size`] counts it.
    drawn: Budget,
}

impl DrawingBudget {
    /// The most figures and corners that are read, with the entries about the look of corners.
    const MOST_CORNERS: usize = 1_000_000;

    pub(crate) const fn new() -> Self {
        Self {
            corners: Budget::new(Self::MOST_CORNERS),
            drawn: Budget::new(ImportedLayout::MOST_DRAWN),
        }
    }

    /// Takes the corners of a figure or a line from what is left.
    fn read(&mut self, figure: Node<'_>) -> Result<(), Spent> {
        let corners = figure.count(Name::Points) + figure.count(Name::CornerStyles);
        self.corners.spend(corners)
    }
}

/// What a thing on a layer looks like.
#[derive(Clone, Debug, Default)]
pub(crate) struct Drawn {
    pub(crate) drawings: Vec<NewDrawing>,
    pub(crate) left_out: Vec<LeftOut>,
    /// Whether something in it makes no sense.
    pub(crate) is_damaged: bool,
}

/// Whether a part has figures of its own.
pub(crate) fn has_figures(part: Node<'_>) -> bool {
    FIGURES.iter().any(|(name, _)| part.count(*name) > 0)
}

/// Draws a thing. What consists of several figures is one object. Once the `budget` is spent,
/// figures are left out.
pub(crate) fn draw(thing: &DrawnThing<'_>, budget: &mut DrawingBudget) -> Drawn {
    let mut drawn = Drawn::default();
    for member in &thing.members {
        let class = member.class();
        if class == &part::PART {
            drawn.add_part(*member, budget);
        } else if drawn.add(class, *member, budget).is_none() {
            drawn.is_damaged = true;
        }
    }
    let unseen = drawn.drawings.extract_if(.., |one| !one.is_valid()).count();
    if unseen > 0 || (drawn.drawings.is_empty() && drawn.left_out.is_empty()) {
        drawn.left_out.push(LeftOut::Drawings);
    }
    if thing.title.is_none() && drawn.drawings.len() < 2 {
        for drawing in &mut drawn.drawings {
            if thing.purpose.fits(&drawing.shape) && drawing.purpose == Purpose::Sketch {
                drawing.purpose = thing.purpose;
            }
        }
        return drawn;
    }
    drawn.drawings = united(drawn.drawings, thing.title.as_ref(), thing.purpose);
    drawn
}

impl Drawn {
    /// Adds the figures of a part, the lowest first.
    fn add_part(&mut self, part: Node<'_>, budget: &mut DrawingBudget) {
        let count = FIGURES.iter().map(|(name, _)| part.count(*name)).sum();
        if budget.corners.spend(count).is_err() {
            self.left_out.push(LeftOut::Drawings);
            return;
        }
        let figures = FIGURES.into_iter();
        let figures = figures.flat_map(|(name, kind)| {
            let figures = part.objects(name);
            figures.map(move |figure| (figure, kind))
        });
        let mut figures: Vec<_> = figures.collect();
        let level = |figure: Node<'_>| figure.number(Name::Order).unwrap_or_default();
        figures.sort_by(|(one, _), (other, _)| level(*one).total_cmp(&level(*other)));
        for (figure, kind) in figures {
            if budget.read(figure).is_err() {
                self.left_out.push(LeftOut::Drawings);
            } else if self.add_figure(figure, kind, budget).is_none() {
                self.is_damaged = true;
            }
        }
    }

    fn add_figure(
        &mut self,
        figure: Node<'_>,
        kind: FigureKind,
        budget: &mut DrawingBudget,
    ) -> Option<()> {
        let shape = match kind {
            FigureKind::Polygon => {
                let corners = outline::corners(figure)?;
                let Some(shape) = outline::path(&corners, Course::of(figure)) else {
                    self.left_out.push(LeftOut::Drawings);
                    return Some(());
                };
                shape
            }
            FigureKind::Rectangle => {
                let radius = figure.number(Name::CornerRadius)?;
                outline::rectangle(outline::frame(figure)?, geometry::length(radius))?
            }
            FigureKind::Ellipse => DrawingShape::Ellipse(outline::frame(figure)?),
            FigureKind::Straight => {
                let end = |name| geometry::point(figure.object(name)?);
                DrawingShape::Line([end(Name::Start)?, end(Name::End)?])
            }
            FigureKind::Arc => curved(geometry::arc(figure)?)?,
        };
        let area = if figure.is_on(Name::IsFilled) {
            Paint::of_area(figure)
        } else {
            Paint::None
        };
        self.paint(figure, &shape, [Paint::of_line(figure), area], budget);
        Some(())
    }

    /// Adds something that stands on a layer itself.
    fn add(
        &mut self,
        class: &'static ClassLayout,
        node: Node<'_>,
        budget: &mut DrawingBudget,
    ) -> Option<()> {
        if class == &object::TEXT {
            self.add_text(node, budget)
        } else if class == &object::RULER {
            let end = |name| geometry::point(node.object(name)?);
            self.push(ruler([end(Name::Start)?, end(Name::End)?], node), budget);
            Some(())
        } else if class == &object::WORK_AREA {
            self.left_out.push(LeftOut::View);
            Some(())
        } else {
            self.add_line(class, node, budget)
        }
    }

    /// Adds a drawing unless there is too much to draw.
    fn push(&mut self, drawing: NewDrawing, budget: &mut DrawingBudget) {
        if budget.drawn.spend(drawn_size(&drawing.shape)).is_ok() {
            self.drawings.push(drawing);
        } else {
            self.left_out.push(LeftOut::Drawings);
        }
    }

    /// Adds a line or an area.
    fn add_line(
        &mut self,
        class: &'static ClassLayout,
        node: Node<'_>,
        budget: &mut DrawingBudget,
    ) -> Option<()> {
        let is_area = [
            &drawing::SURFACE,
            &drawing::HEIGHT_CONTOUR,
            &drawing::TABLETOP,
        ];
        let is_area = is_area.contains(&class);
        let course = if is_area {
            Course::Closed
        } else {
            Course::of(node)
        };
        if node.object(Name::Picture).is_some() {
            self.left_out.push(LeftOut::Attachments);
        }
        if budget.read(node).is_err() {
            self.left_out.push(LeftOut::Drawings);
            return Some(());
        }
        let Some(shape) = outline::path(&outline::corners(node)?, course) else {
            self.left_out.push(LeftOut::Drawings);
            return Some(());
        };
        let opacity = node.whole(Name::Alpha);
        let line = Paint::of_line(node);
        let first = self.drawings.len();
        let paints = match course {
            Course::Open => [line.with_opacity(opacity), Paint::None],
            Course::Closed => [line, Paint::of_area(node).with_opacity(opacity)],
        };
        self.paint(node, &shape, paints, budget);
        if class == &drawing::TABLETOP {
            for drawing in self.drawings.iter_mut().skip(first) {
                drawing.purpose = Purpose::TableEdge;
            }
        }
        Some(())
    }

    /// Adds a figure: its area and, in another colour, its outline, unless there is too much to
    /// draw. The paints are those of the outline and of the area.
    fn paint(
        &mut self,
        figure: Node<'_>,
        shape: &DrawingShape,
        [line, area]: [Paint; 2],
        budget: &mut DrawingBudget,
    ) {
        let is_seen_through = |paint| matches!(paint, Paint::Transparent(_));
        if [line, area].into_iter().any(is_seen_through) {
            self.left_out.push(LeftOut::Transparency);
        }
        let has_area = area.is_seen();
        let has_line = line.is_seen() && (!has_area || pen::has_width(figure));
        let is_one_colour = has_area && has_line && line.colour() == area.colour();
        if !has_line && !has_area {
            self.left_out.push(LeftOut::Drawings);
        }
        let has_own_line = has_line && !is_one_colour;
        let drawings = usize::from(has_area) + usize::from(has_own_line);
        if budget.drawn.spend(drawings * drawn_size(shape)).is_err() {
            self.left_out.push(LeftOut::Drawings);
            return;
        }
        let mut add = |look| {
            self.drawings.push(NewDrawing {
                look,
                ..shape.clone().into()
            });
        };
        if has_area {
            let look = if is_one_colour {
                pen::line(figure, line)
            } else {
                DrawingLook {
                    colour: area.colour(),
                    ..DrawingLook::default()
                }
            };
            add(DrawingLook {
                is_filled: true,
                ..look
            });
        }
        if has_own_line {
            add(pen::line(figure, line));
        }
    }

    fn add_text(&mut self, node: Node<'_>, budget: &mut DrawingBudget) -> Option<()> {
        let mut lines: Vec<_> = node.texts(Name::Texts).collect();
        if lines.is_empty() {
            lines.push(node.text(Name::Text));
        }
        let text = lines.join("\n");
        let text = text.trim_end();
        if text.trim().is_empty() {
            self.left_out.push(LeftOut::Drawings);
            return Some(());
        }
        let size = text_size(node)?;
        let place = Pose::new(
            geometry::point(node)?,
            geometry::direction(node.number(Name::Direction)?),
        );
        let label = Label {
            // The place is the top left corner of the first line.
            start: place.shifted(-size),
            text_size: size,
            text: text.to_owned(),
        };
        self.left_out.push(LeftOut::TextLook);
        let drawing = NewDrawing {
            look: DrawingLook {
                colour: Paint::of_line(node).colour(),
                ..DrawingLook::default()
            },
            ..DrawingShape::Text(label).into()
        };
        self.push(drawing, budget);
        Some(())
    }
}

/// The size of a text on the layout.
fn text_size(text: Node<'_>) -> Option<Length> {
    /// How many units of a fractional size a whole one has.
    const WHOLE_SIZE: f64 = 12.0;
    const UNITS_PER_INCH: f64 = 72.0;
    let size = text.number(Name::TextSize)?;
    let is_whole = text.whole(Name::TextSize).is_some();
    let units = if is_whole { size * WHOLE_SIZE } else { size };
    Some(Length::from_inches(units.abs() / UNITS_PER_INCH))
}

fn ruler(ends: [DVec2; 2], node: Node<'_>) -> NewDrawing {
    let dimension = Dimension {
        ends,
        anchors: [None; 2],
        offset: Length::ZERO,
        text_size: Dimension::USUAL_TEXT_SIZE,
    };
    NewDrawing {
        look: DrawingLook {
            colour: Paint::of_line(node).colour(),
            ..DrawingLook::default()
        },
        ..DrawingShape::Dimension(dimension).into()
    }
}

fn curved(curve: Curve) -> Option<DrawingShape> {
    DrawingPath::new(vec![curve]).map(DrawingShape::Path)
}
