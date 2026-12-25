// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the selected drawing object stands for (R-TRK-13).

use eframe::egui::Ui;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::DrawingObject;
use spwk_track::api::Laid;
use spwk_track::api::Profile;
use spwk_track::api::Purpose;
use spwk_track::api::Timber;

use super::Inspected;
use crate::measure_fields::LONGEST_TRACK;
use crate::measure_text::MeasureForm;

const PURPOSES: [Purpose; 4] = [
    Purpose::Sketch,
    Purpose::TableEdge,
    Purpose::Benchwork(None),
    Purpose::Building,
];
/// The timber that the first value of the user completes.
const USUAL_TIMBER: Timber = Timber {
    profile: Profile::Rectangular,
    width: Length::from_millimetres(20.0),
    height: Length::from_millimetres(80.0),
    laid: Laid::OnEdge,
};
const THINNEST: Length = Length::from_millimetres(1.0);

impl Inspected<'_> {
    /// What the object stands for, or nothing if its shape can only explain the plan.
    pub(super) fn purpose(&self, ui: &mut Ui, drawing: &DrawingObject) -> Option<Edit> {
        let purposes = PURPOSES.iter().copied();
        let purposes: Vec<_> = purposes.filter(|one| one.fits(&drawing.shape)).collect();
        if purposes.len() < 2 {
            return None;
        }
        let purpose = self.section(ui, MessageId::new("inspector-purpose"), |ui| {
            let translator = self.context.translator;
            let names = purposes.iter().map(|one| translator.text(name(*one)));
            let names: Vec<_> = names.collect();
            let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
            let current = name(drawing.purpose);
            let shown = purposes.iter().position(|one| name(*one) == current);
            let label = translator.text(MessageId::new("inspector-stands-for"));
            let chosen = self.choice(ui, "purpose", &label, &names, shown);
            let chosen = chosen.and_then(|chosen| purposes.get(chosen).copied());
            // The same choice again keeps the timber.
            let chosen = chosen.filter(|one| name(*one) != current);
            let timber = match drawing.purpose {
                Purpose::Benchwork(timber) => self.timber(ui, timber),
                Purpose::Sketch | Purpose::TableEdge | Purpose::Building => None,
            };
            chosen.or(timber.map(|timber| Purpose::Benchwork(Some(timber))))
        })?;
        Some(Edit::SetPurpose {
            object: drawing.id,
            purpose,
        })
    }

    /// The fields of the timber; returns it with what the user has changed.
    fn timber(&self, ui: &mut Ui, timber: Option<Timber>) -> Option<Timber> {
        let shown = Self {
            form: MeasureForm {
                no_value: MessageId::new("value-not-set"),
                ..self.form
            },
            ..*self
        };
        let profile = shown.named(
            ui,
            MessageId::new("inspector-profile"),
            Profile::ALL.map(|one| (one, profile_name(one))),
            timber.map(|timber| timber.profile),
        );
        let mut size = |label, size| shown.form.show(ui, label, size, THINNEST..=LONGEST_TRACK);
        let width = size(
            MessageId::new("inspector-timber-width"),
            timber.map(|timber| timber.width),
        );
        let height = size(
            MessageId::new("inspector-timber-height"),
            timber.map(|timber| timber.height),
        );
        let laid = shown.named(
            ui,
            MessageId::new("inspector-laid"),
            Laid::ALL.map(|one| (one, laid_name(one))),
            timber.map(|timber| timber.laid),
        );
        let before = timber.unwrap_or(USUAL_TIMBER);
        let after = Timber {
            profile: profile.unwrap_or(before.profile),
            width: width.unwrap_or(before.width),
            height: height.unwrap_or(before.height),
            laid: laid.unwrap_or(before.laid),
        };
        (after != before || (timber.is_none() && (profile.is_some() || laid.is_some())))
            .then_some(after)
    }

    /// A list of values with their names, of which `current` holds.
    fn named<T: Copy + PartialEq, const N: usize>(
        &self,
        ui: &mut Ui,
        label: MessageId,
        values: [(T, MessageId); N],
        current: Option<T>,
    ) -> Option<T> {
        let translator = self.context.translator;
        let names = values.map(|(_, name)| translator.text(name));
        let names = names.each_ref().map(AsRef::as_ref);
        let shown = values.iter().position(|(one, _)| Some(*one) == current);
        let text = translator.text(label);
        let chosen = self.choice(ui, label.as_str(), &text, &names, shown)?;
        values.get(chosen).map(|(one, _)| *one)
    }
}

const fn name(purpose: Purpose) -> MessageId {
    match purpose {
        Purpose::Sketch => MessageId::new("purpose-sketch"),
        Purpose::TableEdge => MessageId::new("purpose-table-edge"),
        Purpose::Benchwork(_) => MessageId::new("purpose-benchwork"),
        Purpose::Building => MessageId::new("purpose-building"),
    }
}

const fn profile_name(profile: Profile) -> MessageId {
    match profile {
        Profile::Rectangular => MessageId::new("profile-rectangular"),
        Profile::LGirder => MessageId::new("profile-l-girder"),
        Profile::TGirder => MessageId::new("profile-t-girder"),
    }
}

const fn laid_name(laid: Laid) -> MessageId {
    match laid {
        Laid::OnEdge => MessageId::new("laid-on-edge"),
        Laid::Flat => MessageId::new("laid-flat"),
    }
}
