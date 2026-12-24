// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that makes track by its measures and gives a piece another shape (R-TRK-2).

mod track_shape;

use std::ops::RangeInclusive;

use eframe::egui::Ui;
use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::choice::Choice;
use crate::inspector::FARTHEST;
use crate::inspector::FULL_TURN;
use crate::inspector::LONGEST_TRACK;
use crate::inspector::SHORTEST_TRACK;
use crate::inspector::SMALLEST_TURN;
use crate::measure_text::MeasureForm;
use crate::shape_dialog::track_shape::ArcMeasures;
use crate::shape_dialog::track_shape::Making;
use crate::shape_dialog::track_shape::SAME_WAY;
use crate::shape_dialog::track_shape::TrackShape;

const LENGTHS: RangeInclusive<Length> = SHORTEST_TRACK..=LONGEST_TRACK;
const ANGLES: RangeInclusive<Angle> = SMALLEST_TURN..=FULL_TURN;

/// What becomes of the shape.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ShapeUse {
    /// New track on this layer.
    New(ObjectId),
    /// The shape of this piece.
    Change(ObjectId),
}

/// What the user has entered so far.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShapeDialog {
    purpose: ShapeUse,
    /// The way of the piece now, or where new track would begin.
    before: Curve,
    shape: TrackShape,
}

impl ShapeDialog {
    pub(crate) fn new(purpose: ShapeUse, before: Curve) -> Self {
        Self {
            purpose,
            before,
            shape: TrackShape::of(&before),
        }
    }

    /// Shows the dialog until the user decides.
    pub(crate) fn show(&mut self, ui: &Ui, form: MeasureForm<'_>) -> DialogOutcome<Edit> {
        let translator = form.translator;
        let (title, action) = match self.purpose {
            ShapeUse::New(_) => (
                MessageId::new("shape-new-title"),
                MessageId::new("shape-lay"),
            ),
            ShapeUse::Change(_) => (
                MessageId::new("shape-change-title"),
                MessageId::new("shape-apply"),
            ),
        };
        let (title, action) = (translator.text(title), translator.text(action));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let mut curves = None;
        let outcome = Dialog::new("shape", &title, &cancel)
            .action(ActionKind::Default, &action, ())
            .show(ui, form.kit, |ui| {
                self.choice(ui, form);
                fields(ui, form, &mut self.shape);
                curves = self.result(ui, form);
            });
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => curves.map_or(DialogOutcome::Open, |curves| {
                DialogOutcome::Chosen(match self.purpose {
                    ShapeUse::New(layer) => Edit::PlaceFree { curves, layer },
                    ShapeUse::Change(piece) => Edit::Reshape { piece, curves },
                })
            }),
        }
    }

    /// Lets the user choose the kind of the shape, which keeps the way as far as it can.
    fn choice(&mut self, ui: &mut Ui, form: MeasureForm<'_>) {
        let is_offered = |making: &Making| match self.purpose {
            ShapeUse::New(_) => true,
            // A piece that closes on itself has no end to go on from.
            ShapeUse::Change(_) => *making != Making::Circle,
        };
        let kinds = Making::ALL.into_iter().filter(is_offered);
        let kinds = kinds.map(|making| (name(making, form.translator), making));
        let field = Choice::new(MessageId::new("shape-kind"));
        let look = (form.kit, form.translator);
        if let Some(making) = field.show(ui, look, kinds, self.shape.making()) {
            let now = self.shape.curves().ok().and_then(|curves| {
                let [curve] = curves.try_into().ok()?;
                Some(curve)
            });
            self.shape = TrackShape::like(making, &now.unwrap_or(self.before));
        }
    }

    /// Tells what the measures make; returns the curves if they make some.
    fn result(&self, ui: &mut Ui, form: MeasureForm<'_>) -> Option<Vec<Curve>> {
        let translator = form.translator;
        let curves = match self.shape.curves() {
            Ok(curves) => curves,
            Err(error) => {
                let text = translator.text(if error == GeometryError::RadiusTooSmall {
                    MessageId::new("shape-radius-too-small")
                } else {
                    MessageId::new("shape-impossible")
                });
                Paragraph::new("result", &text)
                    .kind(ParagraphKind::Error)
                    .show(ui, form.kit);
                return None;
            }
        };
        let with_unit = |length| translator.length_with_unit(length, form.unit);
        let length = with_unit(curves.iter().map(Curve::length).sum());
        let radii = curves.iter().filter_map(|curve| curve.tightest().radius());
        let text = if let Some(radius) = radii.min_by(Length::total_cmp) {
            let radius = with_unit(radius);
            let arguments = Arguments::new()
                .text("length", &length)
                .text("radius", &radius);
            translator.text_with(MessageId::new("shape-result-curve"), &arguments)
        } else {
            let arguments = Arguments::new().text("length", &length);
            translator.text_with(MessageId::new("shape-result-straight"), &arguments)
        };
        Paragraph::new("result", &text).show(ui, form.kit);
        if let (ShapeUse::Change(_), [curve]) = (self.purpose, curves.as_slice())
            && !curve.leads_like(&self.before, SAME_WAY)
        {
            let text = translator.text(MessageId::new("shape-other-way"));
            Paragraph::new("other-way", &text)
                .kind(ParagraphKind::Hint)
                .show(ui, form.kit);
        }
        Some(curves)
    }
}

fn fields(ui: &mut Ui, form: MeasureForm<'_>, shape: &mut TrackShape) {
    match shape {
        TrackShape::Straight { start, length } => {
            pose(ui, form, start);
            size(ui, form, MessageId::new("shape-length"), length);
        }
        TrackShape::Arc(ArcMeasures {
            start,
            radius,
            side,
            angle,
        }) => {
            pose(ui, form, start);
            size(ui, form, MessageId::new("shape-radius"), radius);
            turn(ui, form, angle);
            side_field(ui, form, side);
        }
        TrackShape::ArcAround {
            centre,
            radius,
            from,
            side,
            angle,
        } => {
            point(ui, form, CENTRE, centre);
            size(ui, form, MessageId::new("shape-radius"), radius);
            direction(ui, form, MessageId::new("shape-from"), from);
            turn(ui, form, angle);
            side_field(ui, form, side);
        }
        TrackShape::ArcOnChord {
            ends: [start, end],
            radius,
            side,
        } => {
            point(ui, form, START, start);
            point(ui, form, END, end);
            size(ui, form, MessageId::new("shape-radius"), radius);
            side_field(ui, form, side);
        }
        TrackShape::Circle { centre, radius } => {
            point(ui, form, CENTRE, centre);
            size(ui, form, MessageId::new("shape-radius"), radius);
        }
        TrackShape::Clothoid {
            start,
            length,
            radii: [from, to],
        } => {
            pose(ui, form, start);
            size(ui, form, MessageId::new("shape-length"), length);
            end_radius(ui, form, MessageId::new("shape-start-radius"), from);
            end_radius(ui, form, MessageId::new("shape-end-radius"), to);
            let hint = form.translator.text(MessageId::new("shape-radii-hint"));
            Paragraph::new("radii-hint", &hint)
                .kind(ParagraphKind::Hint)
                .show(ui, form.kit);
        }
        TrackShape::Bezier([start, first, second, end]) => {
            point(ui, form, START, start);
            point(ui, form, FIRST_HANDLE, first);
            point(ui, form, SECOND_HANDLE, second);
            point(ui, form, END, end);
        }
    }
}

/// The labels of both coordinates of a point.
type PointLabels = [MessageId; 2];

const START: PointLabels = [
    MessageId::new("shape-start-x"),
    MessageId::new("shape-start-y"),
];
const END: PointLabels = [MessageId::new("shape-end-x"), MessageId::new("shape-end-y")];
const CENTRE: PointLabels = [
    MessageId::new("shape-centre-x"),
    MessageId::new("shape-centre-y"),
];
const FIRST_HANDLE: PointLabels = [
    MessageId::new("shape-first-handle-x"),
    MessageId::new("shape-first-handle-y"),
];
const SECOND_HANDLE: PointLabels = [
    MessageId::new("shape-second-handle-x"),
    MessageId::new("shape-second-handle-y"),
];

fn point(ui: &mut Ui, form: MeasureForm<'_>, [x, y]: PointLabels, point: &mut DVec2) {
    for (label, value) in [(x, &mut point.x), (y, &mut point.y)] {
        let shown = Some(Length::from_millimetres(*value));
        if let Some(typed) = form.show(ui, label, shown, -FARTHEST..=FARTHEST) {
            *value = typed.millimetres();
        }
    }
}

fn pose(ui: &mut Ui, form: MeasureForm<'_>, pose: &mut Pose) {
    point(ui, form, START, &mut pose.position);
    direction(
        ui,
        form,
        MessageId::new("shape-direction"),
        &mut pose.direction,
    );
}

fn direction(ui: &mut Ui, form: MeasureForm<'_>, label: MessageId, value: &mut Angle) {
    let shown = Angle::from_degrees(value.degrees().rem_euclid(FULL_TURN.degrees()));
    if let Some(typed) = form.show(ui, label, Some(shown), -FULL_TURN..=FULL_TURN) {
        *value = typed;
    }
}

fn turn(ui: &mut Ui, form: MeasureForm<'_>, angle: &mut Angle) {
    let label = MessageId::new("shape-angle");
    if let Some(typed) = form.show(ui, label, Some(*angle), ANGLES) {
        *angle = typed;
    }
}

fn size(ui: &mut Ui, form: MeasureForm<'_>, label: MessageId, length: &mut Length) {
    if let Some(typed) = form.show(ui, label, Some(*length), LENGTHS) {
        *length = typed;
    }
}

fn end_radius(ui: &mut Ui, form: MeasureForm<'_>, label: MessageId, radius: &mut Length) {
    let range = -LONGEST_TRACK..=LONGEST_TRACK;
    if let Some(typed) = form.show(ui, label, Some(*radius), range) {
        *radius = typed;
    }
}

fn side_field(ui: &mut Ui, form: MeasureForm<'_>, side: &mut Side) {
    let text = |id| form.translator.text(id).into_owned();
    let sides = [
        (text(MessageId::new("shape-left")), Side::Left),
        (text(MessageId::new("shape-right")), Side::Right),
    ];
    let field = Choice::new(MessageId::new("shape-side"));
    if let Some(chosen) = field.show(ui, (form.kit, form.translator), sides, *side) {
        *side = chosen;
    }
}

fn name(making: Making, translator: &Translator) -> String {
    let id = match making {
        Making::Straight => MessageId::new("shape-straight"),
        Making::Arc => MessageId::new("shape-arc"),
        Making::ArcAround => MessageId::new("shape-arc-around"),
        Making::ArcOnChord => MessageId::new("shape-arc-on-chord"),
        Making::Circle => MessageId::new("shape-circle"),
        Making::Clothoid => MessageId::new("shape-clothoid"),
        Making::Bezier => MessageId::new("shape-bezier"),
    };
    translator.text(id).into_owned()
}
