// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fields that say what the columns of a list of articles hold.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_list_import::api::Brand;
use spwk_list_import::api::column_titles;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::Separator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::TextField;

use crate::choice::Choice;

/// The columns of a list with the separator between them.
#[derive(Debug)]
pub(crate) struct ListColumns {
    separator: Separator,
    /// What stands at the top of each column.
    titles: Vec<String>,
}

impl ListColumns {
    pub(crate) fn of(list: &ImportedList) -> Self {
        let titles = column_titles(list).into_iter();
        Self {
            separator: list.separator,
            titles: titles.map(str::to_owned).collect(),
        }
    }

    /// Adds the field for the separator to `ui`; returns another one once the user chooses it.
    pub(crate) fn separator_field(
        &self,
        ui: &mut Ui,
        look: (&Kit, &Translator),
    ) -> Option<Separator> {
        let separators = Separator::ALL.map(|separator| {
            let name = match separator {
                Separator::Semicolon => MessageId::new("list-semicolon"),
                Separator::Comma => MessageId::new("list-comma"),
                Separator::Tab => MessageId::new("list-tab"),
            };
            (look.1.text(name).into_owned(), separator)
        });
        let field = Choice::new(MessageId::new("list-separator"));
        field.show(ui, look, separators, self.separator)
    }

    /// Adds the field `label` for a column to `ui`; returns another one once the user chooses it.
    pub(crate) fn field(
        &self,
        ui: &mut Ui,
        look: (&Kit, &Translator),
        label: MessageId,
        chosen: Option<usize>,
    ) -> Option<usize> {
        let choose = look.1.text(MessageId::new("list-choose-column"));
        let columns = self
            .names(look.1)
            .map(|(name, column)| (name, Some(column)));
        let field = Choice::new(label).no_choice(&choose);
        field.show(ui, look, columns, chosen).flatten()
    }

    /// Adds the field `label` for a column that the file need not have to `ui`; `without` says so.
    pub(crate) fn optional_field(
        &self,
        ui: &mut Ui,
        look: (&Kit, &Translator),
        (label, without): (MessageId, MessageId),
        column: &mut Option<usize>,
    ) {
        let without = look.1.text(without).into_owned();
        let columns = self.names(look.1);
        let columns = columns.map(|(name, column)| (name, Some(column)));
        let options = [(without, None)].into_iter().chain(columns);
        if let Some(chosen) = Choice::new(label).show(ui, look, options, *column) {
            *column = chosen;
        }
    }

    /// Adds the fields for the column with the brands, or for the brand of all articles, to `ui`.
    pub(crate) fn brand_fields(&self, ui: &mut Ui, look: (&Kit, &Translator), brand: &mut Brand) {
        if let Some(chosen) = self.brand_field(ui, look, brand) {
            *brand = chosen;
        }
        if let Brand::Same(name) = brand {
            let label = look.1.text(MessageId::new("list-brand-name"));
            if let Some(entered) = TextField::new("brand-name", &label).show(ui, look.0, name) {
                *name = entered;
            }
        }
    }

    /// Adds the field for the brand to `ui`; returns another choice once the user makes it.
    fn brand_field(&self, ui: &mut Ui, look: (&Kit, &Translator), chosen: &Brand) -> Option<Brand> {
        let same = look.1.text(MessageId::new("list-one-brand")).into_owned();
        let columns = self
            .names(look.1)
            .map(|(name, column)| (name, Some(column)));
        let options = [(same, None)].into_iter().chain(columns);
        let chosen = match chosen {
            Brand::Column(column) => Some(*column),
            Brand::Same(_) => None,
        };
        let field = Choice::new(MessageId::new("parts-brand"));
        let column = field.show(ui, look, options, chosen)?;
        Some(column.map_or_else(|| Brand::Same(String::new()), Brand::Column))
    }

    /// Each column by its place and title.
    fn names(&self, translator: &Translator) -> impl Iterator<Item = (String, usize)> {
        self.titles.iter().enumerate().map(|(column, title)| {
            let place = Arguments::new().number("place", Number::whole(column + 1));
            let name = if title.is_empty() {
                translator.text_with(MessageId::new("list-column"), &place)
            } else {
                let place = place.text("title", title);
                translator.text_with(MessageId::new("list-column-title"), &place)
            };
            (name, column)
        })
    }
}

/// How a row names its article, as far as it does.
pub(crate) fn article_name(brand: &str, number: &str) -> String {
    [brand, number].join(" ").trim().to_owned()
}

/// The message about how many rows share a fate, for each fate that some have.
pub(crate) fn counted_rows(
    counts: impl IntoIterator<Item = (MessageId, usize)>,
    translator: &Translator,
) -> impl Iterator<Item = String> {
    let counts = counts.into_iter().filter(|(_, count)| *count > 0);
    counts.map(|(id, count)| {
        let count = Arguments::new().number("count", Number::whole(count));
        translator.text_with(id, &count)
    })
}
