// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of the parts that the layout needs (R-BLD-1).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Catalogue;
use spwk_document_builder::api::part_name;
use spwk_document_builder::api::part_number;
use spwk_document_builder::api::part_quantity;
use spwk_document_layout::api::Wording;
use spwk_project::api::Part;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::Selection;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::layout_views::ViewContext;
use crate::part_filter::PartFilter;
use crate::part_filter::TakenPieces;
use crate::project_desk::ProjectState;

/// What a column of the list tells.
#[derive(Clone, Copy, Debug)]
enum Property {
    Quantity,
    Name,
    Number,
    Brand,
    Length,
}

impl Property {
    const ALL: [Self; 5] = [
        Self::Quantity,
        Self::Name,
        Self::Number,
        Self::Brand,
        Self::Length,
    ];

    const fn title(self) -> MessageId {
        match self {
            Self::Quantity => MessageId::new("parts-quantity"),
            Self::Name => MessageId::new("parts-name"),
            Self::Number => MessageId::new("parts-number"),
            Self::Brand => MessageId::new("parts-brand"),
            Self::Length => MessageId::new("parts-length"),
        }
    }

    const fn kind(self) -> ColumnKind {
        match self {
            Self::Quantity | Self::Length => ColumnKind::Number,
            Self::Name | Self::Number | Self::Brand => ColumnKind::Text,
        }
    }

    /// The width compared with the other columns.
    const fn share(self) -> f32 {
        match self {
            Self::Name => 3.5,
            Self::Quantity | Self::Number | Self::Brand | Self::Length => 1.0,
        }
    }
}

/// The parts with everything that they were counted from.
#[derive(Debug)]
struct Counted {
    project: Arc<Project>,
    catalogue: Arc<Catalogue>,
    pieces: TakenPieces,
    parts: Vec<Part>,
}

impl Counted {
    fn of(state: &ProjectState, pieces: TakenPieces) -> Self {
        let (project, catalogue) = (&state.project, &state.catalogue);
        let parts = project.parts(catalogue, |piece| pieces.takes(piece));
        Self {
            project: Arc::clone(project),
            catalogue: Arc::clone(catalogue),
            pieces,
            parts,
        }
    }

    fn is_current(&self, state: &ProjectState, pieces: &TakenPieces) -> bool {
        Arc::ptr_eq(&self.project, &state.project)
            && Arc::ptr_eq(&self.catalogue, &state.catalogue)
            && self.pieces == *pieces
    }
}

/// The list as the user sees it, kept from frame to frame.
#[derive(Debug, Default)]
pub(crate) struct PartList {
    filter: PartFilter,
    counted: Option<Counted>,
    /// The current row.
    focused: Option<usize>,
}

impl PartList {
    /// Fills `ui` with the list, which can be limited to a layer or to the `selection`.
    pub(crate) fn show(&mut self, ui: &mut Ui, context: ViewContext<'_>, selection: &Selection) {
        let ViewContext {
            translator, state, ..
        } = context;
        self.filter = self.filter.within(state.project.track());
        if let Some(chosen) = self.filter.show(ui, context) {
            self.filter = chosen;
        }
        let pieces = self.filter.pieces(selection);
        let counted = self.counted.take();
        let counted = counted.filter(|counted| counted.is_current(state, &pieces));
        let counted = counted.unwrap_or_else(|| Counted::of(state, pieces));
        let parts = &self.counted.insert(counted).parts;
        if parts.is_empty() {
            let text = translator.text(self.filter.reason_for_none(&state.project));
            Paragraph::new("empty", &text).show(ui, context.kit);
            return;
        }
        let titles = Property::ALL.map(|property| translator.text(property.title()));
        let columns: Vec<_> = Property::ALL
            .iter()
            .zip(&titles)
            .map(|(property, title)| Column {
                title,
                kind: property.kind(),
                share: property.share(),
            })
            .collect();
        let label = translator.text(MessageId::new("panel-parts"));
        let selected = translator.text(MessageId::new("piece-selected"));
        let table = Table::new("parts", &label, &columns, &selected);
        let rows = ShownRows { parts, context };
        self.focused = self.focused.filter(|row| *row < parts.len());
        let request = table.show(ui, context.kit, &rows, self.focused);
        if let Some(
            TableRequest::Focus(row) | TableRequest::Choose(row) | TableRequest::Toggle(row),
        ) = request
        {
            self.focused = Some(row);
        }
    }
}

/// The rows with what their texts are made of.
struct ShownRows<'a> {
    parts: &'a [Part],
    context: ViewContext<'a>,
}

impl TableRows for ShownRows<'_> {
    fn count(&self) -> usize {
        self.parts.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let part = self.parts.get(row);
        let (Some(part), Some(property)) = (part, Property::ALL.get(column)) else {
            return Cow::default();
        };
        let ViewContext {
            translator,
            lengths,
            ..
        } = self.context;
        let words = Wording::new(translator, lengths);
        match property {
            Property::Quantity => words.words(&part_quantity(part)).into(),
            Property::Name => words.words(&part_name(&part.kind, translator.tag())).into(),
            Property::Number => words.words(&part_number(&part.kind)).into(),
            Property::Brand => part.kind.brand().unwrap_or_default().into(),
            Property::Length => part.length.map_or(Cow::default(), |length| {
                translator.length_with_unit(length, lengths).into()
            }),
        }
    }

    fn is_selected(&self, _row: usize) -> bool {
        false
    }
}
