// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user says in the export dialog about images that nobody described (ADR-0013 rules 9
//! and 10).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use eframe::egui::Ui;
use spwk_document::api::Alternative;
use spwk_document::api::Document;
use spwk_document::api::Text;
use spwk_document_builder::api::NotePicture;
use spwk_document_builder::api::note_pictures;
use spwk_document_layout::api::Wording;
use spwk_l10n::api::Arguments;
use spwk_ports_platform::api::Marked;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Alternative as Said;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::TextExtent;
use spwk_ui_kit::api::TextField;

use crate::attachment_dialog;
use crate::export_dialog::ExportContext;

/// A note and the place of an image among its files.
type Place = (ObjectId, usize);

/// The descriptions that the user has entered so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Descriptions(BTreeMap<Place, Draft>);

/// What is entered for one image. The text stays while the image is marked as decorative.
#[derive(Clone, Debug, Default, PartialEq)]
struct Draft {
    text: String,
    is_decorative: Option<Marked>,
}

impl Draft {
    fn is_decorative(&self) -> Marked {
        self.is_decorative.unwrap_or(Marked::No)
    }

    fn said(&self) -> Said {
        let text = self.text.trim();
        match self.is_decorative() {
            Marked::Yes => Said::Decorative,
            Marked::No if text.is_empty() => Said::Missing,
            Marked::No => Said::Text(text.to_owned()),
        }
    }
}

const fn place(picture: &NotePicture<'_>) -> Place {
    (picture.note, picture.place)
}

impl Descriptions {
    /// Asks for a description of every image of `context` without one. `is_needed` says whether the
    /// format is written only with them.
    pub(super) fn fields(&mut self, ui: &mut Ui, context: ExportContext<'_>, is_needed: Marked) {
        let (kit, translator) = context.look();
        let wording = Wording::new(translator, context.lengths);
        let hint = translator.text(MessageId::new("export-picture-hint"));
        let needed = translator.text(MessageId::new("export-picture-needed"));
        let pictures = note_pictures(context.project).into_iter();
        for picture in pictures.filter(|picture| picture.file.alternative == Said::Missing) {
            let place = place(&picture);
            let mut draft = self.0.get(&place).cloned().unwrap_or_default();
            let caption = wording.words(&picture.caption());
            let arguments = Arguments::new().text("picture", &caption);
            let mut has_changed = false;
            if draft.is_decorative() == Marked::No {
                let label = MessageId::new("export-picture-description");
                let label = translator.text_with(label, &arguments);
                let is_open = is_needed == Marked::Yes && draft.said() == Said::Missing;
                let field = TextField::new((place, "text"), &label)
                    .extent(TextExtent::Lines)
                    .hint(&hint)
                    .error(is_open.then_some(needed.as_ref()));
                if let Some(text) = field.show(ui, kit, &draft.text) {
                    draft.text = text;
                    has_changed = true;
                }
            }
            let label = MessageId::new("export-picture-decorative");
            let label = translator.text_with(label, &arguments);
            let field = CheckBox::new((place, "decorative"), &label);
            if let Some(marked) = field.show(ui, kit, draft.is_decorative()) {
                draft.is_decorative = Some(marked);
                has_changed = true;
            }
            if has_changed {
                self.0.insert(place, draft);
            }
        }
    }

    /// Puts what is entered into `document`, a plan of `project` with the images of its notes.
    pub(super) fn describe(&self, document: &mut Document, project: &Project) {
        for picture in note_pictures(project) {
            let Some(draft) = self.0.get(&place(&picture)) else {
                continue;
            };
            let alternative = match draft.said() {
                Said::Missing => continue,
                Said::Decorative => Alternative::Decorative,
                Said::Text(text) => Alternative::Text(Text::Plain(text)),
            };
            document.describe_picture(picture.image, alternative);
        }
    }

    /// The edits by which `project` keeps what is entered, one for each note.
    pub(super) fn edits(&self, project: &Project) -> Vec<Edit> {
        let notes: BTreeSet<ObjectId> = self.0.keys().map(|(note, _)| *note).collect();
        let edit = |note| {
            let mut files = attachment_dialog::files_of(project, note).to_vec();
            let mut has_changed = false;
            for (place, file) in files.iter_mut().enumerate() {
                let said = self.0.get(&(note, place)).map(Draft::said);
                if let Some(said) = said.filter(|said| *said != Said::Missing) {
                    file.alternative = said;
                    has_changed = true;
                }
            }
            let edit = attachment_dialog::with_files(project, note, files);
            edit.filter(|_| has_changed)
        };
        notes.into_iter().filter_map(edit).collect()
    }
}
