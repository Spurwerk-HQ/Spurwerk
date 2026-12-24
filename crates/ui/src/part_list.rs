// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of the parts that the layout needs (R-BLD-1).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_project::api::ArticleUse;
use spwk_project::api::Part;
use spwk_project::api::PartKind;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::layout_views::ViewContext;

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
            Self::Name => 2.5,
            Self::Quantity | Self::Number | Self::Brand | Self::Length => 1.0,
        }
    }
}

/// The list as the user sees it, kept from frame to frame.
#[derive(Debug, Default)]
pub(crate) struct PartList {
    /// The parts and the Project that needs them.
    parts: Option<(Arc<Project>, Vec<Part>)>,
    /// The current row.
    focused: Option<usize>,
}

impl PartList {
    /// Fills `ui` with the list.
    pub(crate) fn show(&mut self, ui: &mut Ui, context: ViewContext<'_>) {
        let translator = context.translator;
        let project = &context.state.project;
        let parts = self.parts.take();
        let parts = parts.filter(|(of, _)| Arc::ptr_eq(of, project));
        let (_, parts) = self
            .parts
            .insert(parts.unwrap_or_else(|| (Arc::clone(project), project.parts())));
        if parts.is_empty() {
            let text = translator.text(MessageId::new("parts-empty"));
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
        let number = part.kind.article().and_then(ArticleUse::number);
        match property {
            Property::Quantity => quantity(part, translator),
            Property::Name => part_name(&part.kind, translator),
            Property::Number => number.map_or("", |number| &number.number).into(),
            Property::Brand => number.map_or("", |number| &number.brand).into(),
            Property::Length => part.length.map_or(Cow::default(), |length| {
                translator.length_with_unit(length, lengths).into()
            }),
        }
    }

    fn is_selected(&self, _row: usize) -> bool {
        false
    }
}

/// How many are needed, in words where that cannot be told; track without an article has no number.
fn quantity<'a>(part: &Part, translator: &'a Translator) -> Cow<'a, str> {
    match part.quantity {
        Some(quantity) => {
            let count = Arguments::new().number("count", Number::whole(quantity));
            translator
                .text_with(MessageId::new("part-quantity"), &count)
                .into()
        }
        None if part.kind == PartKind::FreeTrack => Cow::default(),
        None => translator.text(MessageId::new("part-quantity-unknown")),
    }
}

/// What the user calls the part.
fn part_name<'a>(kind: &'a PartKind, translator: &'a Translator) -> Cow<'a, str> {
    let id = match kind {
        PartKind::Article(article) => {
            return article_name(article, MessageId::new("part-article"), translator);
        }
        PartKind::Flex(article) => {
            return article_name(article, MessageId::new("part-flex"), translator);
        }
        PartKind::FreeTrack => MessageId::new("part-free-track"),
        PartKind::RailJoiner => MessageId::new("part-rail-joiner"),
        PartKind::InsulatedRailJoiner => MessageId::new("part-insulated-rail-joiner"),
        _ => return Cow::default(),
    };
    translator.text(id)
}

/// The name of `article`, where its data comes from, or else what `kind` says.
fn article_name<'a>(
    article: &'a ArticleUse,
    kind: MessageId,
    translator: &'a Translator,
) -> Cow<'a, str> {
    match article {
        ArticleUse::Embedded(article) => article
            .name(translator.tag())
            .map_or_else(|| translator.text(kind), Cow::Borrowed),
        ArticleUse::Referenced(reference) => {
            let source = Arguments::new()
                .text("tool", &reference.source.tool)
                .text("collection", &reference.source.collection);
            translator
                .text_with(MessageId::new("part-of-third-party"), &source)
                .into()
        }
        ArticleUse::Lost(_) => translator.text(MessageId::new("part-lost")),
    }
}
