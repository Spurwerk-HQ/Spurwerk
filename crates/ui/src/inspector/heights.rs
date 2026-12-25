// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The heights at the ends of the selected piece and its grades (R-TRK-7).

use eframe::egui::IdSalt;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::EndpointRef;
use spwk_track::api::FARTHEST_HEIGHT;
use spwk_track::api::Piece;
use spwk_track::api::Rise;
use spwk_ui_canvas::api::grade_in_words;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::TextField;

use super::Inspected;
use crate::measure_text::FieldText;

impl Inspected<'_> {
    /// A field for the height of each end, and the grade of each way through the piece.
    pub(super) fn heights(&self, ui: &mut Ui, piece: &Piece) -> Option<Edit> {
        piece.endpoints().next()?;
        self.section(ui, MessageId::new("inspector-heights"), |ui| {
            let mut edit = None;
            for (index, _) in piece.endpoints() {
                let set = piece.heights.get(&index).copied();
                let end = EndpointRef {
                    piece: piece.id,
                    index,
                };
                let typed = self.height(ui, end, set);
                edit = edit.or(typed);
            }
            for rise in self.heights.rises(piece) {
                self.grade(ui, rise);
            }
            edit
        })
    }

    /// The height that the user has set at `end`. An empty field shows the one that follows from the
    /// track around it.
    fn height(&self, ui: &mut Ui, end: EndpointRef, set: Option<Length>) -> Option<Edit> {
        let translator = self.context.translator;
        let number = Arguments::new().number("number", Number::whole(end.index.0 + 1));
        let name = translator.text_with(MessageId::new("inspector-height"), &number);
        let no_value = match self.heights.at(end) {
            Some(height) => {
                let height = translator.length(height, self.context.lengths);
                let height = Arguments::new().text("height", &height);
                translator.text_with(MessageId::new("inspector-height-worked-out"), &height)
            }
            None => translator
                .text(MessageId::new("inspector-height-unknown"))
                .into_owned(),
        };
        let field = FieldText {
            key: IdSalt::new(end.index),
            name: &name,
            no_value: &no_value,
        };
        let range = -FARTHEST_HEIGHT..=FARTHEST_HEIGHT;
        let height = self.form.show_clearable(ui, field, set, range)?;
        Some(Edit::SetHeight(end, height))
    }

    fn grade(&self, ui: &mut Ui, rise: Rise) {
        let translator = self.context.translator;
        let [from, to] = rise.ends.map(|end| Number::whole(end.0 + 1));
        let ends = Arguments::new().number("from", from).number("to", to);
        let label = translator.text_with(MessageId::new("inspector-grade"), &ends);
        let field = TextField::new(rise.ends, &label)
            .label_place(LabelPlace::Beside)
            .access(FieldAccess::ReadOnly);
        let grade = grade_in_words(rise.grade, translator);
        let _unchanged = field.show(ui, self.context.kit, &grade);
    }
}
