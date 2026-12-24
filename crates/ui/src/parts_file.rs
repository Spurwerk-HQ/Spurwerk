// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts that a list from a file names, beside those of the plan (R-IO-7, design system
//! 13 §18).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Catalogue;
use spwk_document::api::Text;
use spwk_document_builder::api::balance_text;
use spwk_document_builder::api::compared_name;
use spwk_document_builder::api::listed_name;
use spwk_document_builder::api::quantity_text;
use spwk_document_builder::api::uncompared;
use spwk_document_layout::api::Wording;
use spwk_l10n::api::Arguments;
use spwk_project::api::ListedParts;
use spwk_project::api::PartComparison;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::choice::Choice;
use crate::layout_views::ViewContext;
use crate::list_columns;

/// What the user wants with the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PartsFileRequest {
    /// Opens another one.
    Import,
    /// Puts it away.
    Close,
}

/// What the panel shows of the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shown {
    #[default]
    List,
    Comparison,
}

/// The titles of columns, their kinds and their widths compared with each other.
type Columns = &'static [(MessageId, ColumnKind, f32)];

const LIST: Columns = &[
    (MessageId::new("parts-quantity"), ColumnKind::Number, 1.0),
    (MessageId::new("parts-name"), ColumnKind::Text, 2.0),
    (MessageId::new("parts-number"), ColumnKind::Text, 1.2),
    (MessageId::new("parts-brand"), ColumnKind::Text, 1.2),
];

const COMPARISON: Columns = &[
    (MessageId::new("parts-name"), ColumnKind::Text, 1.8),
    (MessageId::new("price-list-article"), ColumnKind::Text, 1.6),
    (MessageId::new("parts-needed"), ColumnKind::Number, 1.0),
    (MessageId::new("parts-held"), ColumnKind::Number, 1.0),
    (MessageId::new("parts-balance"), ColumnKind::Text, 1.4),
];

impl Shown {
    const fn columns(self) -> Columns {
        match self {
            Self::List => LIST,
            Self::Comparison => COMPARISON,
        }
    }
}

/// The rows in words, with everything that they were made of.
#[derive(Debug)]
struct Worded {
    project: Arc<Project>,
    catalogue: Arc<Catalogue>,
    listed: Arc<ListedParts>,
    language: String,
    shown: Shown,
    rows: Vec<Vec<String>>,
    /// What stands below the rows.
    note: Option<String>,
}

impl Worded {
    fn of(context: ViewContext<'_>, listed: &Arc<ListedParts>, shown: Shown) -> Self {
        let (state, translator) = (context.state, context.translator);
        let language = translator.tag();
        let words = Wording::new(translator, context.lengths);
        let mut note = None;
        let rows: Vec<Vec<Text>> = match shown {
            Shown::List => {
                let parts = listed.parts.iter();
                let row = parts.map(|part| {
                    vec![
                        quantity_text(part.quantity),
                        listed_name(part, language),
                        Text::Plain(part.number.clone()),
                        Text::Plain(part.brand.clone()),
                    ]
                });
                row.collect()
            }
            Shown::Comparison => {
                let needed = state.project.parts(&state.catalogue, |_| true);
                let comparison = PartComparison::new(&needed, listed);
                note = uncompared(&comparison).map(|text| words.words(&text));
                let parts = comparison.parts.iter();
                let row = parts.map(|part| {
                    let (brand, number) = part.article();
                    vec![
                        compared_name(part, language),
                        Text::Plain(list_columns::article_name(brand, number)),
                        quantity_text(part.needed),
                        quantity_text(part.held),
                        balance_text(part.balance()),
                    ]
                });
                row.collect()
            }
        };
        let rows = rows.iter();
        let rows = rows.map(|row| row.iter().map(|text| words.words(text)).collect());
        Self {
            project: Arc::clone(&state.project),
            catalogue: Arc::clone(&state.catalogue),
            listed: Arc::clone(listed),
            language: language.to_owned(),
            shown,
            rows: rows.collect(),
            note,
        }
    }

    fn is_current(
        &self,
        context: ViewContext<'_>,
        listed: &Arc<ListedParts>,
        shown: Shown,
    ) -> bool {
        Arc::ptr_eq(&self.project, &context.state.project)
            && Arc::ptr_eq(&self.catalogue, &context.state.catalogue)
            && Arc::ptr_eq(&self.listed, listed)
            && self.language == context.translator.tag()
            && self.shown == shown
    }
}

impl TableRows for Worded {
    fn count(&self) -> usize {
        self.rows.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let row = self.rows.get(row);
        let text = row.and_then(|row| row.get(column));
        text.map_or_else(Cow::default, Cow::from)
    }

    fn is_selected(&self, _row: usize) -> bool {
        false
    }
}

/// The panel as the user sees it, kept from frame to frame.
#[derive(Debug, Default)]
pub(crate) struct PartsFile {
    shown: Shown,
    worded: Option<Worded>,
    /// The current row.
    focused: Option<usize>,
}

impl PartsFile {
    /// Fills `ui` with the opened list; returns what the user wants with it.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
    ) -> Option<PartsFileRequest> {
        let (kit, translator) = (context.kit, context.translator);
        let text = |id| translator.text(id).into_owned();
        let Some(listed) = context.listed else {
            self.worded = None;
            let empty = text(MessageId::new("parts-file-empty"));
            Paragraph::new("empty", &empty).show(ui, kit);
            ui.add_space(kit.length(LengthToken::Space2));
            let import = text(MessageId::new("parts-file-import"));
            let button = Button::new("import", &import).show(ui, kit);
            return button.clicked().then_some(PartsFileRequest::Import);
        };
        let source = Arguments::new().text("file", &listed.file);
        let source = translator.text_with(MessageId::new("parts-file-source"), &source);
        Paragraph::new("source", &source).show(ui, kit);
        let options = [
            (MessageId::new("parts-file-view-list"), Shown::List),
            (
                MessageId::new("parts-file-view-comparison"),
                Shown::Comparison,
            ),
        ];
        let options = options.map(|(name, shown)| (text(name), shown));
        let field = Choice::new(MessageId::new("parts-file-view")).label_beside();
        if let Some(shown) = field.show(ui, (kit, translator), options, self.shown) {
            self.shown = shown;
            self.focused = None;
        }
        let close = text(MessageId::new("parts-file-close"));
        let close = Button::new("close", &close).show(ui, kit);
        let request = close.clicked().then_some(PartsFileRequest::Close);

        let worded = self.worded.take();
        let worded = worded.filter(|worded| worded.is_current(context, listed, self.shown));
        let worded = worded.unwrap_or_else(|| Worded::of(context, listed, self.shown));
        let worded = self.worded.insert(worded);
        if let Some(note) = &worded.note {
            Paragraph::new("note", note).show(ui, kit);
        }
        self.focused = self.focused.filter(|row| *row < worded.rows.len());
        if let Some(row) = table(ui, context, worded, self.focused) {
            self.focused = Some(row);
        }
        request
    }
}

/// Shows the rows; returns the one that becomes the current one.
fn table(
    ui: &mut Ui,
    context: ViewContext<'_>,
    worded: &Worded,
    focused: Option<usize>,
) -> Option<usize> {
    let translator = context.translator;
    let columns = worded.shown.columns().iter();
    let titles: Vec<_> = columns
        .map(|(title, kind, share)| (translator.text(*title), *kind, *share))
        .collect();
    let columns = titles.iter().map(|(title, kind, share)| Column {
        title,
        kind: *kind,
        share: *share,
    });
    let columns: Vec<_> = columns.collect();
    let label = translator.text(MessageId::new("panel-parts-file"));
    let selected = translator.text(MessageId::new("piece-selected"));
    let table = Table::new("parts-file", &label, &columns, &selected);
    match table.show(ui, context.kit, worded, focused)? {
        TableRequest::Focus(row)
        | TableRequest::Choose(row)
        | TableRequest::Toggle(row)
        | TableRequest::Open(row) => Some(row),
        TableRequest::Extend { .. } | TableRequest::Remove | TableRequest::Sort(_) | _ => None,
    }
}
