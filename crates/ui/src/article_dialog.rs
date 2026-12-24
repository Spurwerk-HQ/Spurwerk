// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Everything that the Catalogue knows about an article, with the source of each value (R-LIB-1).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Article;
use spwk_l10n::api::Arguments;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::TableRows;

use crate::article_facts;
use crate::article_facts::Fact;
use crate::article_facts::FactContext;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;

const COLUMNS: [DialogColumn; 5] = [
    DialogColumn::text(MessageId::new("article-property"), 1.6),
    DialogColumn::text(MessageId::new("article-value"), 1.2),
    DialogColumn::text(MessageId::new("article-certainty"), 1.1),
    DialogColumn::text(MessageId::new("article-source"), 1.3),
    DialogColumn::text(MessageId::new("article-checked"), 1.3),
];

/// The details of one article.
#[derive(Debug)]
pub(crate) struct ArticleDialog {
    article: Arc<Article>,
    current: usize,
}

struct Rows<'a> {
    facts: &'a [Fact],
    current: usize,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.facts.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(fact) = self.facts.get(row) else {
            return Cow::default();
        };
        let text = match column {
            0 => &fact.property,
            1 => &fact.value,
            2 => &fact.certainty,
            3 => &fact.source,
            _ => &fact.checked,
        };
        Cow::Borrowed(text)
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl ArticleDialog {
    pub(crate) const fn new(article: Arc<Article>) -> Self {
        Self {
            article,
            current: 0,
        }
    }

    pub(crate) fn show(&mut self, ui: &Ui, context: FactContext<'_>) -> DialogOutcome<()> {
        let (kit, translator) = (context.kit, context.translator);
        let number = self.article.number();
        let number = number.map_or("", |number| number.number.as_str());
        let arguments = Arguments::new().text("number", number);
        let title = translator.text_with(MessageId::new("article-title"), &arguments);
        let close = translator.text(MessageId::new("dialog-close"));
        let dialog = Dialog::new("article", &title, &close).kind(DialogKind::Preview);
        dialog.show(ui, kit, |ui| {
            let facts = article_facts::of(&self.article, context);
            let rows = Rows {
                facts: &facts,
                current: self.current,
            };
            let table = DialogTable {
                id: "article",
                label: MessageId::new("article-values"),
                columns: &COLUMNS,
            };
            let asked = table.show(ui, (kit, translator), &rows, self.current);
            if let Some(RowRequest::Select(row) | RowRequest::Open(row)) = asked {
                self.current = row;
            }
        })
    }
}
