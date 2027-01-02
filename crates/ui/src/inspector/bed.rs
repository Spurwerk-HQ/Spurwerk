// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the selected track lies on and what covers it (R-TRK-15).

use eframe::egui::Ui;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::Object;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use super::Inspected;
use super::fields::shared;

impl Inspected<'_> {
    /// The beds of the selected pieces, or nothing if no track is selected.
    pub(super) fn bed(&self, ui: &mut Ui) -> Option<Edit> {
        let beds = self.objects.iter().filter_map(|object| match object {
            Object::Piece(piece) => Some(piece.bed),
            Object::Drawing(_) => None,
        });
        let beds: Vec<_> = beds.collect();
        if beds.is_empty() {
            return None;
        }
        let change = self.section(ui, MessageId::new("inspector-bed"), |ui| {
            let support = self.support(ui, &beds);
            let cover = self.cover(ui, &beds);
            let sleepers = self.sleepers(ui, &beds);
            support.or(cover).or(sleepers)
        })?;
        Some(Edit::ChangeBed {
            pieces: self.ids(),
            change,
        })
    }

    fn support(&self, ui: &mut Ui, beds: &[TrackBed]) -> Option<BedChange> {
        let translator = self.context.translator;
        let names = Support::ALL.map(|support| translator.text(support_name(support)));
        let names = names.each_ref().map(AsRef::as_ref);
        let current = shared(beds.iter().map(|bed| bed.support));
        let shown = Support::ALL.iter().position(|one| Some(*one) == current);
        let label = translator.text(MessageId::new("inspector-support"));
        let chosen = self.choice(ui, "support", &label, &names, shown)?;
        Support::ALL.get(chosen).copied().map(BedChange::Support)
    }

    fn cover(&self, ui: &mut Ui, beds: &[TrackBed]) -> Option<BedChange> {
        let label = MessageId::new("inspector-hidden");
        let is_hidden = shared(beds.iter().map(|bed| bed.cover == Cover::Hidden));
        let is_hidden = self.check(ui, label, is_hidden, self.form.access)?;
        Some(BedChange::Cover(if is_hidden {
            Cover::Hidden
        } else {
            Cover::Open
        }))
    }

    fn sleepers(&self, ui: &mut Ui, beds: &[TrackBed]) -> Option<BedChange> {
        let label = MessageId::new("inspector-sleepers-covered");
        let are_covered = shared(beds.iter().map(|bed| bed.sleepers == Sleepers::Covered));
        let are_covered = self.check(ui, label, are_covered, self.form.access)?;
        Some(BedChange::Sleepers(if are_covered {
            Sleepers::Covered
        } else {
            Sleepers::Visible
        }))
    }
}

const fn support_name(support: Support) -> MessageId {
    match support {
        Support::Ground => MessageId::new("support-ground"),
        Support::Roadbed => MessageId::new("support-roadbed"),
        Support::Bridge => MessageId::new("support-bridge"),
    }
}
