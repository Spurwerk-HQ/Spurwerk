// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The joints of the selected piece.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Piece;

use super::Inspected;
use crate::insulation_text;

impl Inspected<'_> {
    /// The joints at the ends of the piece, or nothing if all its ends are free.
    pub(super) fn joints(&self, ui: &mut Ui, piece: &Piece) -> Option<Edit> {
        let track = self.context.state.project.track();
        let ends: Vec<_> = track.connections_of(piece.id).map(|(end, _)| end).collect();
        if ends.is_empty() {
            return None;
        }
        self.section(ui, MessageId::new("inspector-joints"), |ui| {
            let mut edit = None;
            for end in ends {
                let chosen = self.joint(ui, end);
                edit = edit.or(chosen);
            }
            edit
        })
    }

    /// Which rails the joint at `end` interrupts.
    fn joint(&self, ui: &mut Ui, end: EndpointRef) -> Option<Edit> {
        let translator = self.context.translator;
        let number = Arguments::new().number("number", Number::whole(end.index.0 + 1));
        let label = translator.text_with(MessageId::new("inspector-joint"), &number);
        let names =
            Insulation::ALL.map(|insulation| translator.text(insulation_text::name(insulation)));
        let names = names.each_ref().map(AsRef::as_ref);
        let current = self.context.state.project.track().insulation(end);
        let shown = Insulation::ALL.iter().position(|one| *one == current);
        let chosen = self.choice(ui, end.index, &label, &names, shown)?;
        Some(Edit::Insulate(end, *Insulation::ALL.get(chosen)?))
    }
}
