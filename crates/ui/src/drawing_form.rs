// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fields of a drawing object (R-TRK-12).

use eframe::egui::Ui;
use glam::DVec2;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::DrawingShape;
use spwk_ui_canvas::api::Figure;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::TextExtent;
use spwk_ui_kit::api::TextField;

use crate::measure_fields::CENTRE;
use crate::measure_fields::END;
use crate::measure_fields::LONGEST_TRACK;
use crate::measure_fields::PointLabels;
use crate::measure_fields::START;
use crate::measure_fields::point;
use crate::measure_fields::pose;
use crate::measure_fields::size;
use crate::measure_text::MeasureForm;

const PLACE: PointLabels = [
    MessageId::new("drawing-place-x"),
    MessageId::new("drawing-place-y"),
];
/// The size of a shape that takes the place of one without a size.
const USUAL_WIDTH: Length = Length::from_millimetres(200.0);
const USUAL_HEIGHT: Length = Length::from_millimetres(100.0);

/// What the user has entered for a drawing object so far.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawingForm {
    shape: DrawingShape,
    /// The link of a note as it was typed.
    link: String,
}

impl DrawingForm {
    pub(crate) fn new(shape: DrawingShape) -> Self {
        let link = match &shape {
            DrawingShape::Note(note) => note.link.as_ref().map(ToString::to_string),
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_)
            | DrawingShape::Text(_)
            | DrawingShape::Marker(_)
            | DrawingShape::Group(_) => None,
        };
        let link = link.unwrap_or_default();
        Self { shape, link }
    }

    /// The kind that the user can choose, or `None` for a path, a marker or a group.
    pub(crate) const fn figure(&self) -> Option<Figure> {
        Figure::of(&self.shape)
    }

    /// Goes on with an object of another kind at the same place and with the same words.
    pub(crate) fn turn_into(&mut self, figure: Figure) {
        let [from, to] = ends(&self.shape);
        let words = words(&mut self.shape).map(std::mem::take);
        self.shape = figure.shape(from, to);
        if let DrawingShape::Rectangle(_) | DrawingShape::Ellipse(_) = self.shape
            && !self.shape.is_valid()
        {
            // A level or upright line spans no rectangle.
            self.shape = figure.shape(from, opposite(from));
        }
        if let (Some(new), Some(words)) = (self::words(&mut self.shape), words) {
            *new = words;
        }
    }

    /// The object, or `None` while something is missing or wrong.
    pub(crate) fn shape(&self) -> Option<DrawingShape> {
        let mut shape = self.shape.clone();
        if let DrawingShape::Note(note) = &mut shape {
            let has_link = !self.link.trim().is_empty();
            note.link = WebAddress::parse(&self.link);
            if has_link && note.link.is_none() {
                return None;
            }
        }
        shape.is_valid().then_some(shape)
    }

    /// Adds the fields, and what is missing or wrong.
    pub(crate) fn show(&mut self, ui: &mut Ui, form: MeasureForm<'_>) {
        match &mut self.shape {
            DrawingShape::Line([start, end]) => {
                point(ui, form, START, start);
                point(ui, form, END, end);
            }
            DrawingShape::Dimension(dimension) => {
                let [start, end] = &mut dimension.ends;
                point(ui, form, START, start);
                point(ui, form, END, end);
                offset(ui, form, &mut dimension.offset);
                size(ui, form, TEXT_SIZE, &mut dimension.text_size);
            }
            DrawingShape::Rectangle(frame) | DrawingShape::Ellipse(frame) => {
                pose(ui, form, CENTRE, &mut frame.centre);
                size(ui, form, MessageId::new("drawing-width"), &mut frame.width);
                size(
                    ui,
                    form,
                    MessageId::new("drawing-height"),
                    &mut frame.height,
                );
            }
            DrawingShape::Path(_) | DrawingShape::Group(_) => {
                let old = self.shape.start().position;
                let mut new = old;
                point(ui, form, START, &mut new);
                if new != old {
                    let movement = Placement::new(new - old, Angle::ZERO);
                    self.shape = self.shape.clone().placed(movement);
                }
            }
            DrawingShape::Text(label) => {
                text(ui, form, &mut label.text);
                pose(ui, form, START, &mut label.start);
                size(ui, form, TEXT_SIZE, &mut label.text_size);
            }
            DrawingShape::Note(note) => {
                text(ui, form, &mut note.text);
                link(ui, form, &mut self.link);
                point(ui, form, PLACE, &mut note.at);
            }
            DrawingShape::Marker(marker) => point(ui, form, PLACE, &mut marker.at),
        }
        self.explain(ui, form);
    }

    /// Says why there is nothing to see yet.
    fn explain(&self, ui: &mut Ui, form: MeasureForm<'_>) {
        if self.shape.is_valid() {
            return;
        }
        let (text, kind) = match &self.shape {
            DrawingShape::Text(label) if label.text.trim().is_empty() => {
                (MessageId::new("drawing-text-missing"), ParagraphKind::Hint)
            }
            DrawingShape::Text(_) | DrawingShape::Note(_) => (
                MessageId::new("drawing-text-too-long"),
                ParagraphKind::Error,
            ),
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_)
            | DrawingShape::Marker(_)
            | DrawingShape::Group(_) => {
                (MessageId::new("drawing-impossible"), ParagraphKind::Error)
            }
        };
        let text = form.translator.text(text);
        Paragraph::new("missing", &text)
            .kind(kind)
            .show(ui, form.kit);
    }
}

const TEXT_SIZE: MessageId = MessageId::new("drawing-text-size");

/// The corner opposite to `corner` in a shape of the usual size.
fn opposite(corner: DVec2) -> DVec2 {
    corner + DVec2::X * USUAL_WIDTH.millimetres() + DVec2::Y * USUAL_HEIGHT.millimetres()
}

/// Two points that give an object of another kind the place of `shape`.
fn ends(shape: &DrawingShape) -> [DVec2; 2] {
    match shape {
        DrawingShape::Line(ends) => *ends,
        DrawingShape::Dimension(dimension) => dimension.ends,
        DrawingShape::Rectangle(frame) | DrawingShape::Ellipse(frame) => {
            let [one, _, other, _] = frame.corners();
            [one, other]
        }
        DrawingShape::Path(_)
        | DrawingShape::Text(_)
        | DrawingShape::Note(_)
        | DrawingShape::Marker(_)
        | DrawingShape::Group(_) => {
            let start = shape.start().position;
            [start, opposite(start)]
        }
    }
}

const fn words(shape: &mut DrawingShape) -> Option<&mut String> {
    match shape {
        DrawingShape::Text(label) => Some(&mut label.text),
        DrawingShape::Note(note) => Some(&mut note.text),
        DrawingShape::Line(_)
        | DrawingShape::Dimension(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Path(_)
        | DrawingShape::Marker(_)
        | DrawingShape::Group(_) => None,
    }
}

fn text(ui: &mut Ui, form: MeasureForm<'_>, text: &mut String) {
    let label = form.translator.text(MessageId::new("drawing-text"));
    let field = TextField::new("text", &label)
        .extent(TextExtent::Lines)
        .access(form.access);
    if let Some(typed) = field.show(ui, form.kit, text) {
        *text = typed;
    }
}

fn link(ui: &mut Ui, form: MeasureForm<'_>, link: &mut String) {
    let translator = form.translator;
    let label = translator.text(MessageId::new("drawing-link"));
    let wrong = translator.text(MessageId::new("drawing-link-wrong"));
    let is_wrong = !link.trim().is_empty() && WebAddress::parse(link).is_none();
    let field = TextField::new("link", &label)
        .label_place(LabelPlace::Beside)
        .error(is_wrong.then_some(wrong.as_ref()))
        .access(form.access);
    if let Some(typed) = field.show(ui, form.kit, link) {
        *link = typed;
    }
}

fn offset(ui: &mut Ui, form: MeasureForm<'_>, offset: &mut Length) {
    let label = MessageId::new("drawing-offset");
    let range = -LONGEST_TRACK..=LONGEST_TRACK;
    if let Some(typed) = form.show(ui, label, Some(*offset), range) {
        *offset = typed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_line_becomes_a_rectangle_with_a_height() {
        let mut form = DrawingForm::new(Figure::Line.shape(DVec2::ZERO, DVec2::X));
        for figure in [Figure::Rectangle, Figure::Ellipse] {
            form.turn_into(Figure::Line);
            form.turn_into(figure);
            assert!(form.shape().is_some(), "{form:?}");
        }
    }

    #[test]
    fn another_kind_keeps_place_and_words() {
        let mut form = DrawingForm::new(Figure::Note.shape(DVec2::X, DVec2::ZERO));
        if let Some(words) = words(&mut form.shape) {
            "Signal".clone_into(words);
        }
        form.turn_into(Figure::Text);
        let Some(DrawingShape::Text(label)) = form.shape() else {
            panic!("{form:?}");
        };
        assert_eq!(
            (label.text.as_str(), label.start.position),
            ("Signal", DVec2::X)
        );
        for figure in Figure::ALL {
            form.turn_into(figure);
            assert_eq!(form.figure(), Some(figure));
            let start = form.shape.points()[0];
            assert!(start.distance(DVec2::X) < 300.0, "{form:?}");
        }
    }

    #[test]
    fn a_link_that_is_none_is_not_taken() {
        let mut form = DrawingForm::new(Figure::Note.shape(DVec2::ZERO, DVec2::ZERO));
        assert!(form.shape().is_some());
        "somewhere".clone_into(&mut form.link);
        assert_eq!(form.shape(), None);
        "https://example.org".clone_into(&mut form.link);
        assert!(form.shape().is_some());
    }
}
