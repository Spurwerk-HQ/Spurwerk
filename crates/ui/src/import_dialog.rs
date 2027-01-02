// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an import would bring, before it changes anything (R-IO-17, design system 13 §13).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ImportedSet;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::SkipReason;
use spwk_ports_interchange::api::SkippedEntry;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::catalogue_desk::ImportPreview;
use crate::catalogue_desk::KnownImport;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::track_text;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("import-entry"), 1.3),
    DialogColumn::text(MessageId::new("import-number"), 0.7),
    DialogColumn::text(MessageId::new("import-track-or-reason"), 2.0),
];

/// The dialog about one file.
#[derive(Debug)]
pub(crate) struct ImportDialog {
    preview: Arc<ImportPreview>,
    /// The articles by their numbers.
    articles: Vec<Arc<Article>>,
    /// The current row.
    current: usize,
}

struct Rows<'a> {
    dialog: &'a ImportDialog,
    translator: &'a Translator,
    unit: LengthUnit,
}

/// A row of the table; the entries that are left out come first.
enum Entry<'a> {
    LeftOut(&'a SkippedEntry),
    Taken(&'a Article),
}

impl Rows<'_> {
    fn entry(&self, row: usize) -> Option<Entry<'_>> {
        let skipped = &self.dialog.preview.skipped;
        if let Some(entry) = skipped.get(row) {
            return Some(Entry::LeftOut(entry));
        }
        let article = self.dialog.articles.get(row - skipped.len())?;
        Some(Entry::Taken(article))
    }

    fn reason(&self, entry: &SkippedEntry) -> String {
        let id = match entry.reason {
            SkipReason::Scale => MessageId::new("import-no-scale"),
            SkipReason::Unreadable => MessageId::new("import-unreadable-entry"),
            SkipReason::Shape => MessageId::new("import-no-shape"),
            SkipReason::OtherShapes => MessageId::new("import-other-shapes"),
            SkipReason::Flexible => MessageId::new("import-flexible"),
            SkipReason::OtherFile => MessageId::new("import-other-file"),
            SkipReason::LongText => MessageId::new("import-long-text"),
        };
        let arguments = Arguments::new();
        let arguments = match entry.line {
            Some(line) => arguments
                .text("place", "line")
                .number("line", Number::whole(line)),
            None => arguments.text("place", "none"),
        };
        self.translator.text_with(id, &arguments)
    }
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.dialog.preview.skipped.len() + self.dialog.articles.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        match (self.entry(row), column) {
            (Some(Entry::LeftOut(entry)), 0) => Cow::Borrowed(&entry.name),
            (Some(Entry::LeftOut(entry)), 2) => Cow::Owned(self.reason(entry)),
            (Some(Entry::Taken(article)), 0) => {
                Cow::Borrowed(article.name(self.translator.tag()).unwrap_or_default())
            }
            (Some(Entry::Taken(article)), 1) => {
                Cow::Borrowed(article.number().map_or("", |number| &number.number))
            }
            (Some(Entry::Taken(article)), 2) => Cow::Owned(track_text::summary(
                &article.track,
                self.translator,
                self.unit,
            )),
            _ => Cow::default(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.dialog.current
    }
}

impl ImportDialog {
    pub(crate) fn new(preview: Arc<ImportPreview>) -> Self {
        let mut articles: Vec<_> = preview.set.articles().map(Arc::clone).collect();
        articles.sort_by(|one, other| {
            let number = |article: &Arc<Article>| article.number().map(|one| one.number.clone());
            number(one).cmp(&number(other))
        });
        Self {
            preview,
            articles,
            current: 0,
        }
    }

    /// Shows the dialog until the user decides; the outcome holds what is imported.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        (translator, unit): (&Translator, LengthUnit),
    ) -> DialogOutcome<Arc<ImportedSet>> {
        let count = Arguments::new().number("count", Number::whole(self.articles.len()));
        let title = translator.text(MessageId::new("import-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let import = translator.text_with(MessageId::new("import-action"), &count);
        let summary = self.summary(translator);
        let mut dialog = Dialog::new("import", &title, &cancel).kind(DialogKind::List);
        if !self.articles.is_empty() {
            let set = Arc::clone(&self.preview.set);
            dialog = dialog.action(ActionKind::Default, &import, set);
        }
        dialog.show(ui, kit, |ui| {
            for (place, paragraph) in summary.iter().enumerate() {
                Paragraph::new(place, paragraph).show(ui, kit);
            }
            let rows = Rows {
                dialog: self,
                translator,
                unit,
            };
            if rows.count() == 0 {
                return;
            }
            let table = DialogTable {
                id: "import",
                label: MessageId::new("import-list"),
                columns: &COLUMNS,
            };
            if let Some(RowRequest::Select(row) | RowRequest::Open(row)) =
                table.show(ui, (kit, translator), &rows, self.current)
            {
                self.current = row;
            }
        })
    }

    /// The paragraphs above the table.
    fn summary(&self, translator: &Translator) -> Vec<String> {
        let ImportPreview {
            set,
            skipped,
            other_entries,
            known,
        } = &*self.preview;
        let name = Arguments::new().text("name", &set.source().collection);
        let counted = |id, count: usize| {
            let arguments = name.clone().number("count", Number::whole(count));
            translator.text_with(id, &arguments)
        };
        let known = match known {
            KnownImport::None => None,
            KnownImport::OtherVersion => Some(MessageId::new("import-other-version")),
            KnownImport::SameVersion => Some(MessageId::new("import-same-version")),
        };
        let found = if self.articles.is_empty() {
            translator.text_with(MessageId::new("import-nothing"), &name)
        } else {
            counted(MessageId::new("import-found"), self.articles.len())
        };
        let left_out = [
            (MessageId::new("import-left-out"), skipped.len()),
            (MessageId::new("import-other-entries"), *other_entries),
        ];
        let left_out = left_out.into_iter().filter(|(_, count)| *count > 0);
        [found]
            .into_iter()
            .chain(known.map(|id| translator.text(id).into_owned()))
            .chain(left_out.map(|(id, count)| counted(id, count)))
            .collect()
    }
}
