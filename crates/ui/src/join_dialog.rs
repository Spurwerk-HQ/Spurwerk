// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that chooses the track between two free ends (design system 14 §4).

use eframe::egui::Ui;
use spwk_geometry::api::Curve;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Bridge;
use spwk_track::api::BridgeKind;
use spwk_track::api::EndpointRef;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Paragraph;

use crate::choice::Choice;
use crate::measure_text::MeasureForm;

/// What the user has chosen so far.
#[derive(Clone, Debug)]
pub(crate) struct JoinDialog {
    ends: [EndpointRef; 2],
    kind: BridgeKind,
    /// The track of the chosen kind.
    curves: Vec<Curve>,
}

impl JoinDialog {
    /// The dialog for the track between `ends`, which starts with `kind`.
    pub(crate) const fn new(ends: [EndpointRef; 2], kind: BridgeKind) -> Self {
        Self {
            ends,
            kind,
            curves: Vec::new(),
        }
    }

    /// The track that the user would get now.
    pub(crate) fn curves(&self) -> &[Curve] {
        &self.curves
    }

    /// Shows the dialog until the user joins the ends; closes it when nothing fits any more.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        form: MeasureForm<'_>,
        project: &Project,
    ) -> DialogOutcome<Edit> {
        let [one, other] = self.ends;
        let settings = project.settings();
        let (minimum, tolerance) = (settings.minimum_radius(), settings.tolerance());
        let Ok(bridges) = project.track().bridges(one, other, minimum, tolerance) else {
            return DialogOutcome::Cancelled;
        };
        let translator = form.translator;
        let title = translator.text(MessageId::new("join-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let join = translator.text(MessageId::new("join-apply"));
        let outcome = Dialog::new("join", &title, &cancel)
            .action(ActionKind::Default, &join, ())
            .show(ui, form.kit, |ui| self.fields(ui, form, &bridges));
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => DialogOutcome::Chosen(Edit::Bridge {
                ends: self.ends,
                kind: self.kind,
            }),
        }
    }

    fn fields(&mut self, ui: &mut Ui, form: MeasureForm<'_>, bridges: &[Bridge]) {
        let translator = form.translator;
        let kinds = bridges
            .iter()
            .map(|bridge| (name(bridge.kind, translator), bridge.kind));
        let field = Choice::new(MessageId::new("join-kind"));
        if let Some(kind) = field.show(ui, (form.kit, translator), kinds, self.kind) {
            self.kind = kind;
        }
        let Some(bridge) = bridges.iter().find(|bridge| bridge.kind == self.kind) else {
            return;
        };
        self.curves.clone_from(&bridge.curves);
        let with_unit = |length| translator.length_with_unit(length, form.unit);
        let length = with_unit(bridge.length());
        let Some(radius) = bridge.least_radius().map(with_unit) else {
            return;
        };
        let arguments = Arguments::new()
            .text("radius", &radius)
            .text("length", &length);
        let result = translator.text_with(MessageId::new("join-result"), &arguments);
        Paragraph::new("result", &result).show(ui, form.kit);
    }
}

fn name(kind: BridgeKind, translator: &Translator) -> String {
    let id = match kind {
        BridgeKind::Plain => MessageId::new("join-plain"),
        BridgeKind::StraightAndArc => MessageId::new("join-straight-and-arc"),
        BridgeKind::Bent => MessageId::new("join-bent"),
    };
    translator.text(id).into_owned()
}
