// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that eases the way from one piece into a tighter one (R-TRK-4).

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use eframe::egui::Ui;
use spwk_catalogue::api::EasementShift;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::EasedJoint;
use spwk_track::api::EasementPreset;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::choice::Choice;
use crate::measure_text::MeasureForm;
use crate::standard_text;

const LENGTHS: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(10_000.0);
/// The length that the user starts from where no usual one is known.
const OWN_LENGTH: Length = Length::from_millimetres(100.0);

/// Which easement the user wants.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wanted {
    None,
    Preset(EasementPreset),
    /// A clothoid of a length that the user enters.
    Clothoid,
}

/// What the user has chosen so far.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EasementDialog {
    wanted: Wanted,
    /// The length of the user's own clothoid.
    own: Length,
}

/// The place of an easement and how far a usual one shifts the track there, if that is known.
#[derive(Clone, Copy, Debug)]
struct Place<'a> {
    joint: &'a EasedJoint,
    shift: Option<EasementShift>,
}

impl<'a> Place<'a> {
    fn of(joint: &'a EasedJoint, settings: &ProjectSettings) -> Self {
        let shift = settings.gauge().and_then(EasementShift::of);
        Self { joint, shift }
    }

    fn preset(self, preset: EasementPreset) -> Option<Length> {
        self.joint.preset_length(preset, self.shift?.shift)
    }
}

impl EasementDialog {
    /// The dialog for the easement at `joint`, with what is there now or else the usual one.
    pub(crate) fn new(joint: &EasedJoint, settings: &ProjectSettings) -> Self {
        let usual = Place::of(joint, settings).preset(EasementPreset::Normal);
        let present = joint.transition_length();
        Self {
            wanted: match (present, usual) {
                (None, Some(_)) => Wanted::Preset(EasementPreset::Normal),
                (Some(_), _) | (None, None) => Wanted::Clothoid,
            },
            own: present.or(usual).unwrap_or(OWN_LENGTH),
        }
    }

    /// Shows the dialog for the joint that `pieces` name until the user decides.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        form: MeasureForm<'_>,
        project: &Project,
        pieces: &BTreeSet<ObjectId>,
    ) -> DialogOutcome<Edit> {
        let Some(joint) = project.track().eased_joint(pieces) else {
            return DialogOutcome::Cancelled;
        };
        let place = Place::of(&joint, project.settings());
        let translator = form.translator;
        let title = translator.text(MessageId::new("easement-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let apply = translator.text(MessageId::new("easement-apply"));
        let mut length = None;
        let outcome = Dialog::new("easement", &title, &cancel)
            .action(ActionKind::Default, &apply, ())
            .show(ui, form.kit, |ui| {
                self.fields(ui, form, place);
                length = self.result(ui, form, place);
            });
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => length.map_or(DialogOutcome::Open, |length| {
                let pieces = pieces.clone();
                DialogOutcome::Chosen(Edit::Ease { pieces, length })
            }),
        }
    }

    fn fields(&mut self, ui: &mut Ui, form: MeasureForm<'_>, place: Place<'_>) {
        let translator = form.translator;
        let presets = EasementPreset::ALL
            .into_iter()
            .filter(|_| place.shift.is_some())
            .map(Wanted::Preset);
        let kinds = [Wanted::None].into_iter().chain(presets);
        let kinds = kinds
            .chain([Wanted::Clothoid])
            .map(|wanted| (name(wanted, translator), wanted));
        let hint = place.shift.map_or_else(
            || {
                translator
                    .text(MessageId::new("easement-no-gauge"))
                    .into_owned()
            },
            |shift| {
                let id = MessageId::new("easement-kind-origin");
                standard_text::with_origin(id, shift.standard, translator)
            },
        );
        let field = Choice::new(MessageId::new("easement-kind")).hint(Some(&hint));
        if let Some(wanted) = field.show(ui, (form.kit, translator), kinds, self.wanted) {
            self.wanted = wanted;
        }
        if self.wanted == Wanted::Clothoid {
            let label = MessageId::new("easement-length");
            if let Some(length) = form.show(ui, label, Some(self.own), LENGTHS) {
                self.own = length;
            }
        }
    }

    /// Tells what becomes of the track; returns the length of the easement if it fits.
    fn result(&self, ui: &mut Ui, form: MeasureForm<'_>, place: Place<'_>) -> Option<Length> {
        let translator = form.translator;
        let length = match self.wanted {
            Wanted::None => Length::ZERO,
            Wanted::Preset(preset) => place.preset(preset)?,
            Wanted::Clothoid => self.own,
        };
        let Ok(eased) = place.joint.eased(length) else {
            let error = translator.text(MessageId::new("easement-too-long"));
            Paragraph::new("result", &error)
                .kind(ParagraphKind::Error)
                .show(ui, form.kit);
            return None;
        };
        let with_unit = |length| translator.length_with_unit(length, form.unit);
        let radius = eased.exit.tightest().radius()?;
        let (length_text, shift) = (with_unit(length), with_unit(eased.shift()));
        let radius = with_unit(radius);
        let arguments = Arguments::new()
            .text("length", &length_text)
            .text("offset", &shift)
            .text("radius", &radius);
        let result = translator.text_with(MessageId::new("easement-result"), &arguments);
        Paragraph::new("result", &result).show(ui, form.kit);
        Some(length)
    }
}

fn name(wanted: Wanted, translator: &Translator) -> String {
    let id = match wanted {
        Wanted::None => MessageId::new("easement-none"),
        Wanted::Preset(EasementPreset::Sharp) => MessageId::new("easement-sharp"),
        Wanted::Preset(EasementPreset::Normal) => MessageId::new("easement-normal"),
        Wanted::Preset(EasementPreset::Broad) => MessageId::new("easement-broad"),
        Wanted::Clothoid => MessageId::new("easement-clothoid"),
    };
    translator.text(id).into_owned()
}
