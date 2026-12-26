// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a layout of another program holds, before it becomes a Project (R-IO-2, R-IO-17, design
//! system 13 §13).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::PieceGroup;
use spwk_layout_import::api::Recognition;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::collection_desk::CollectionAccess;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::layout_preview::LayoutPreview;
use crate::layout_text;
use crate::vehicle_preview::VehiclePreview;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("layout-entry"), 1.4),
    DialogColumn {
        title: MessageId::new("layout-count"),
        kind: ColumnKind::Number,
        share: 0.6,
    },
    DialogColumn::text(MessageId::new("layout-result"), 2.0),
];

/// What the user does with the layout.
#[derive(Clone, Debug)]
pub(crate) enum LayoutChoice {
    /// Opens it as a Project and then chooses among the vehicles, if there are any to add.
    Open(Arc<LayoutPreview>, Suggestions, Option<Arc<VehiclePreview>>),
    /// Chooses among the vehicles, because the file holds nothing else.
    Vehicles(Arc<VehiclePreview>),
}

/// The dialog about one file.
#[derive(Debug)]
pub(crate) struct LayoutDialog {
    preview: Arc<LayoutPreview>,
    /// Whether the Collection can take the vehicles.
    collection: CollectionAccess,
    suggestions: Suggestions,
    /// The current row.
    current: usize,
}

/// A row of the table.
enum Entry<'a> {
    Problem(&'a LayoutProblem),
    /// A piece that no track fits, with its line.
    Unshaped(usize),
    Pieces(&'a PieceGroup),
    /// Drawings or notes with this name.
    Drawn(MessageId, usize),
    /// So many vehicles, with what becomes of them.
    Vehicles(usize, MessageId),
    LeftOut(LeftOut, usize),
}

struct Rows<'a> {
    entries: Vec<Entry<'a>>,
    places: Places,
    current: usize,
    translator: &'a Translator,
    unit: LengthUnit,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.entries.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let translator = self.translator;
        let count = |count| {
            let count = translator.conventions().format_number(Number::whole(count));
            Cow::Owned(count)
        };
        let place = |line| Cow::Owned(layout_text::place(self.places, line, translator));
        let Some(entry) = self.entries.get(row) else {
            return Cow::default();
        };
        match (entry, column) {
            (Entry::Problem(problem), 0) => place(problem.line),
            (Entry::Problem(problem), 2) => {
                Cow::Owned(layout_text::problem(&problem.kind, translator, self.unit))
            }
            (Entry::Unshaped(line), 0) => place(Some(*line)),
            (Entry::Unshaped(_), 2) => translator.text(MessageId::new("layout-unshaped")),
            (Entry::Pieces(group), 0) => Cow::Owned(layout_text::piece(group, translator)),
            (Entry::Pieces(group), 1) => count(group.count),
            (Entry::Pieces(group), 2) => translator.text(layout_text::result(group)),
            (Entry::Drawn(name, _), 0) => translator.text(*name),
            (Entry::Drawn(..), 2) => translator.text(MessageId::new("layout-taken-over")),
            (Entry::LeftOut(kind, _), 0) => translator.text(layout_text::left_out(*kind)),
            (Entry::Vehicles(..), 0) => translator.text(MessageId::new("layout-vehicles")),
            (Entry::Vehicles(_, result), 2) => translator.text(*result),
            (
                Entry::Drawn(_, number) | Entry::Vehicles(number, _) | Entry::LeftOut(_, number),
                1,
            ) => count(*number),
            (Entry::LeftOut(..), 2) => translator.text(MessageId::new("layout-left-out")),
            _ => Cow::default(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl LayoutDialog {
    pub(crate) const fn new(preview: Arc<LayoutPreview>, collection: CollectionAccess) -> Self {
        Self {
            preview,
            collection,
            suggestions: Suggestions::Unconfirmed,
            current: 0,
        }
    }

    /// Shows the dialog until the user decides; the outcome holds what is opened.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        (translator, unit): (&Translator, LengthUnit),
    ) -> DialogOutcome<LayoutChoice> {
        let title = translator.text(MessageId::new("layout-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let open = translator.text(MessageId::new("layout-open"));
        let choose = translator.text(MessageId::new("layout-choose-vehicles"));
        let preview = Arc::clone(&self.preview);
        let import = preview.chosen(self.suggestions);
        let summary = summary(&preview, import, translator);
        let addable = match self.collection {
            CollectionAccess::Editable => preview.vehicles.as_ref(),
            CollectionAccess::ReadOnly(_) => None,
        };
        let mut dialog = Dialog::new("layout", &title, &cancel).kind(DialogKind::Preview);
        if !import.is_empty() {
            let vehicles = addable.map(Arc::clone);
            let chosen = LayoutChoice::Open(Arc::clone(&preview), self.suggestions, vehicles);
            dialog = dialog.action(ActionKind::Default, &open, chosen);
        } else if let Some(vehicles) = addable {
            let chosen = LayoutChoice::Vehicles(Arc::clone(vehicles));
            dialog = dialog.action(ActionKind::Default, &choose, chosen);
        }
        dialog.show(ui, kit, |ui| {
            for (place, paragraph) in summary.iter().enumerate() {
                Paragraph::new(place, paragraph).show(ui, kit);
            }
            if preview.confirmed.is_some() {
                self.confirmation(ui, kit, translator);
            }
            let rows = Rows {
                entries: entries(import, self.vehicles()),
                places: import.places(),
                current: self.current,
                translator,
                unit,
            };
            if rows.count() == 0 {
                return;
            }
            let table = DialogTable {
                id: "layout",
                label: MessageId::new("layout-list"),
                columns: &COLUMNS,
            };
            if let Some(RowRequest::Select(row) | RowRequest::Open(row)) =
                table.show(ui, (kit, translator), &rows, self.current)
            {
                self.current = row;
            }
        })
    }

    /// The row about the vehicles, if there are any.
    fn vehicles(&self) -> Option<Entry<'static>> {
        let vehicles = self.preview.vehicles.as_ref()?;
        let result = match self.collection {
            CollectionAccess::Editable => MessageId::new("layout-vehicles-offered"),
            CollectionAccess::ReadOnly(_) => MessageId::new("layout-vehicles-left-out"),
        };
        Some(Entry::Vehicles(vehicles.read.vehicles.len(), result))
    }

    /// Asks whether the suggested articles are right; the list shows what follows from it.
    fn confirmation(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let label = translator.text(MessageId::new("layout-confirm"));
        let hint = translator.text(MessageId::new("layout-confirm-hint"));
        let marked = match self.suggestions {
            Suggestions::Unconfirmed => Marked::No,
            Suggestions::Confirmed => Marked::Yes,
        };
        let field = CheckBox::new("suggestions", &label).hint(&hint);
        if let Some(marked) = field.show(ui, kit, marked) {
            self.suggestions = match marked {
                Marked::No => Suggestions::Unconfirmed,
                Marked::Yes => Suggestions::Confirmed,
            };
            self.current = 0;
            ui.request_repaint();
        }
    }
}

/// What needs attention comes first, then the pieces and drawings, then the `vehicles`, then what is
/// left out.
fn entries<'a>(import: &'a LayoutImport, vehicles: Option<Entry<'a>>) -> Vec<Entry<'a>> {
    let problems = import.problems().iter().map(Entry::Problem);
    let unshaped = import.unshaped().iter().copied().map(Entry::Unshaped);
    let pieces = import.groups().iter().map(Entry::Pieces);
    let drawn = [
        (MessageId::new("layout-drawings"), import.drawings()),
        (MessageId::new("layout-notes"), import.notes()),
        (MessageId::new("layout-markers"), import.markers()),
    ];
    let drawn = drawn.into_iter().filter(|(_, count)| *count > 0);
    let drawn = drawn.map(|(name, count)| Entry::Drawn(name, count));
    let left_out = import.left_out().iter();
    let left_out = left_out.map(|(kind, count)| Entry::LeftOut(*kind, *count));
    let track = problems.chain(unshaped).chain(pieces);
    let taken_over = track.chain(drawn).chain(vehicles);
    taken_over.chain(left_out).collect()
}

/// The paragraphs above the table.
fn summary(preview: &LayoutPreview, import: &LayoutImport, translator: &Translator) -> Vec<String> {
    let name = Arguments::new().text("name", &preview.name);
    let counted = |id, count: usize| {
        let arguments = name.clone().number("count", Number::whole(count));
        translator.text_with(id, &arguments)
    };
    let groups = import.groups();
    let all: usize = groups.iter().map(|group| group.count).sum();
    let recognised = |group: &&PieceGroup| matches!(group.recognition, Recognition::Article(_));
    let recognised = groups.iter().filter(recognised);
    let recognised = recognised.map(|group| group.count).sum();
    let mut summary = Vec::new();
    if all == 0 {
        let id = if import.is_empty() && preview.vehicles.is_some() {
            MessageId::new("layout-only-vehicles")
        } else if import.is_empty() {
            MessageId::new("layout-empty")
        } else {
            MessageId::new("layout-only-drawings")
        };
        summary.push(translator.text_with(id, &name));
    } else {
        summary.push(counted(MessageId::new("layout-found"), all));
        summary.push(if recognised == 0 {
            translator.text(MessageId::new("layout-no-articles")).into()
        } else if recognised == all {
            translator
                .text(MessageId::new("layout-all-articles"))
                .into()
        } else {
            counted(MessageId::new("layout-some-articles"), recognised)
        });
    }
    let suggested = import.suggested();
    if suggested > 0 {
        summary.push(counted(MessageId::new("layout-suggestions"), suggested));
    }
    let is_unknown = |group: &PieceGroup| group.recognition == Recognition::Unknown;
    if groups.iter().any(is_unknown) {
        summary.push(translator.text(MessageId::new("layout-advice")).into());
    }
    let problems = import.problems().len() + import.unshaped().len();
    if problems > 0 {
        summary.push(counted(MessageId::new("layout-problems"), problems));
    }
    summary
}
