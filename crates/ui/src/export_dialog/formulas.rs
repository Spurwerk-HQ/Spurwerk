// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What in a file a spreadsheet program could take for a formula (design system 17 §4).

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_prices::api::PriceList;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::quoted;
use spwk_ui_kit::api::Paragraph;

use crate::export_dialog::ExportContext;
use crate::export_dialog::ExportDialog;
use crate::exporters::Format;

/// How many of the texts the dialog shows.
const MOST_SHOWN: usize = 3;
/// How many characters of each text it shows.
const LONGEST_SHOWN: usize = 60;

/// What a file is written from, all of which is kept as it is until the user changes it.
#[derive(Debug)]
struct Origin {
    exporter: ComponentId,
    project: Arc<Project>,
    prices: Arc<PriceList>,
    listed: Option<Arc<ListedParts>>,
    language: String,
}

impl PartialEq for Origin {
    /// The same state of the Project, of the prices and of the opened list is the same object.
    fn eq(&self, other: &Self) -> bool {
        let list = |one: &Self| one.listed.as_ref().map(Arc::as_ptr);
        self.exporter == other.exporter
            && Arc::ptr_eq(&self.project, &other.project)
            && Arc::ptr_eq(&self.prices, &other.prices)
            && list(self) == list(other)
            && self.language == other.language
    }
}

/// The formulas of one file.
#[derive(Debug)]
pub(super) struct Formulas {
    origin: Origin,
    found: BTreeSet<String>,
}

impl ExportDialog {
    /// Names the formulas in the file or in the data that go into it.
    pub(super) fn formulas(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let exporter = match self.format(context.exporters) {
            Some(Format::Project(exporter)) => Some(exporter),
            Some(Format::Document(_)) => self.chosen_data(context),
            None => None,
        };
        let Some(exporter) = exporter else {
            return;
        };
        let origin = Origin {
            exporter: exporter.component.id,
            project: Arc::clone(context.project),
            prices: Arc::clone(context.prices),
            listed: context.listed.map(Arc::clone),
            language: self.language(context).to_owned(),
        };
        let kept = self.formulas.take().filter(|kept| kept.origin == origin);
        let formulas = kept.unwrap_or_else(|| Formulas::new(origin, exporter, context));
        formulas.show(ui, context);
        self.formulas = Some(formulas);
    }

    fn chosen_data(&self, context: ExportContext<'_>) -> Option<ExporterDescriptor> {
        let data = self.data?;
        let mut offered = self.offered_data(context.exporters).into_iter();
        offered.find(|one| one.component.id == data)
    }
}

impl Formulas {
    fn new(origin: Origin, exporter: ExporterDescriptor, context: ExportContext<'_>) -> Self {
        let no_list = ListedParts::default();
        let source = ExportSource {
            project: &origin.project,
            catalogue: context.catalogue,
            prices: &origin.prices,
            listed: origin.listed.as_deref().unwrap_or(&no_list),
            language: &origin.language,
        };
        let found = exporter.formulas.map(|formulas| formulas(source));
        Self {
            found: found.unwrap_or_default(),
            origin,
        }
    }

    fn show(&self, ui: &mut Ui, context: ExportContext<'_>) {
        let count = self.found.len();
        if count == 0 {
            return;
        }
        let (kit, translator) = context.look();
        let counted = |id, count| {
            let count = Arguments::new().number("count", Number::whole(count));
            translator.text_with(id, &count)
        };
        let warning = counted(MessageId::new("export-formulas"), count);
        Paragraph::new("formulas", &warning).show(ui, kit);
        for (place, text) in self.found.iter().take(MOST_SHOWN).enumerate() {
            let text = quoted(text, LONGEST_SHOWN);
            Paragraph::new(("formula", place), &text).show(ui, kit);
        }
        if let Some(rest) = count.checked_sub(MOST_SHOWN).filter(|rest| *rest > 0) {
            let rest = counted(MessageId::new("export-formulas-more"), rest);
            Paragraph::new("more-formulas", &rest).show(ui, kit);
        }
    }
}
