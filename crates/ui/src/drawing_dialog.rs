// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog for a drawing object by its measures and its text (R-TRK-12).

use eframe::egui::Ui;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingShape;
use spwk_ui_canvas::api::Figure;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;

use crate::choice::Choice;
use crate::drawing_form::DrawingForm;
use crate::measure_text::MeasureForm;

/// What becomes of the drawing object.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DrawingUse {
    /// A new one on this layer, whose kind the user chooses.
    New(ObjectId),
    /// A new one on this layer, whose kind and place the user has given on the plan.
    Placed(ObjectId),
    /// Another form of this one.
    Change(ObjectId),
}

const NEW_TITLE: MessageId = MessageId::new("drawing-new-title");

/// What the user has entered so far.
#[derive(Debug)]
pub(crate) struct DrawingDialog {
    purpose: DrawingUse,
    form: DrawingForm,
}

impl DrawingDialog {
    pub(crate) fn new(purpose: DrawingUse, shape: DrawingShape) -> Self {
        let form = DrawingForm::new(shape);
        Self { purpose, form }
    }

    /// Shows the dialog until the user decides.
    pub(crate) fn show(&mut self, ui: &Ui, form: MeasureForm<'_>) -> DialogOutcome<Edit> {
        let translator = form.translator;
        let title = match self.purpose {
            DrawingUse::New(_) => translator.text(NEW_TITLE),
            DrawingUse::Placed(_) => {
                translator.text(self.form.figure().map_or(NEW_TITLE, figure_name))
            }
            DrawingUse::Change(_) => translator.text(MessageId::new("drawing-change-title")),
        };
        let action = translator.text(match self.purpose {
            DrawingUse::New(_) | DrawingUse::Placed(_) => MessageId::new("drawing-add"),
            DrawingUse::Change(_) => MessageId::new("shape-apply"),
        });
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let outcome = Dialog::new("drawing", &title, &cancel)
            .action(ActionKind::Default, &action, ())
            .show(ui, form.kit, |ui| {
                if let DrawingUse::New(_) = self.purpose {
                    self.choice(ui, form);
                }
                self.form.show(ui, form);
            });
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => self.form.shape().map_or(DialogOutcome::Open, |shape| {
                DialogOutcome::Chosen(match self.purpose {
                    DrawingUse::New(layer) | DrawingUse::Placed(layer) => {
                        Edit::Annotate { shape, layer }
                    }
                    DrawingUse::Change(object) => Edit::Redraw { object, shape },
                })
            }),
        }
    }

    fn choice(&mut self, ui: &mut Ui, form: MeasureForm<'_>) {
        let name = |figure| form.translator.text(figure_name(figure)).into_owned();
        let kinds = Figure::ALL.map(|figure| (name(figure), figure));
        let field = Choice::new(MessageId::new("drawing-kind"));
        let look = (form.kit, form.translator);
        let chosen = self.form.figure();
        let chosen = chosen.and_then(|current| field.show(ui, look, kinds, current));
        if let Some(figure) = chosen {
            self.form.turn_into(figure);
        }
    }
}

/// What the user calls a kind of drawing object.
pub(crate) const fn figure_name(figure: Figure) -> MessageId {
    match figure {
        Figure::Line => MessageId::new("drawing-line"),
        Figure::Dimension => MessageId::new("drawing-dimension"),
        Figure::Rectangle => MessageId::new("drawing-rectangle"),
        Figure::Ellipse => MessageId::new("drawing-ellipse"),
        Figure::Text => MessageId::new("drawing-label"),
        Figure::Note => MessageId::new("drawing-note"),
    }
}
