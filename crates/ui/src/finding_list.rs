// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of what the checks of the plan found (design system 14 §5).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_plan_check::api::Finding;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::finding_pieces;
use spwk_ui_canvas::api::finding_text;
use spwk_ui_canvas::api::severity_name;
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
    Severity,
    Text,
    Pieces,
}

impl Property {
    const ALL: [Self; 3] = [Self::Severity, Self::Text, Self::Pieces];

    const fn title(self) -> MessageId {
        match self {
            Self::Severity => MessageId::new("findings-severity"),
            Self::Text => MessageId::new("findings-text"),
            Self::Pieces => MessageId::new("findings-pieces"),
        }
    }

    /// The width compared with the other columns.
    const fn share(self) -> f32 {
        match self {
            Self::Severity => 1.6,
            Self::Text => 2.0,
            Self::Pieces => 1.5,
        }
    }
}

/// What the user wants to do with a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FindingRequest {
    /// Sees it on the plan and stays in the list.
    Show(usize),
    /// Goes to its place on the plan.
    Enter(usize),
}

/// The list as the user sees it, kept from frame to frame.
#[derive(Debug, Default)]
pub(crate) struct FindingList {
    findings: Arc<[Finding]>,
    /// The current row.
    focused: Option<usize>,
    /// The row that the user chose last.
    chosen: Option<usize>,
}

impl FindingList {
    /// Takes over new findings; the rows of those that remain stay current and chosen.
    pub(crate) fn follow(&mut self, findings: &Arc<[Finding]>) {
        if Arc::ptr_eq(&self.findings, findings) {
            return;
        }
        let place = |old: Option<usize>| {
            let old = self.findings.get(old?)?;
            findings.iter().position(|finding| finding == old)
        };
        (self.focused, self.chosen) = (place(self.focused), place(self.chosen));
        self.findings = Arc::clone(findings);
    }

    /// Makes the finding at `row` the current and chosen one; returns it if it is there.
    pub(crate) fn choose(&mut self, row: usize) -> Option<&Finding> {
        let finding = self.findings.get(row)?;
        self.focused = Some(row);
        self.chosen = Some(row);
        Some(finding)
    }

    /// Fills `ui` with the list and follows what the user does in it.
    pub(crate) fn show(&mut self, ui: &mut Ui, context: ViewContext<'_>) -> Option<FindingRequest> {
        let translator = context.translator;
        if self.findings.is_empty() {
            let text = translator.text(MessageId::new("findings-empty"));
            Paragraph::new("empty", &text).show(ui, context.kit);
            return None;
        }
        let titles = Property::ALL.map(|property| translator.text(property.title()));
        let columns: Vec<_> = Property::ALL
            .iter()
            .zip(&titles)
            .map(|(property, title)| Column {
                title,
                kind: ColumnKind::Text,
                share: property.share(),
            })
            .collect();
        let label = translator.text(MessageId::new("panel-findings"));
        let selected = translator.text(MessageId::new("piece-selected"));
        let rows = ShownRows {
            list: self,
            context,
        };
        let table = Table::new("findings", &label, &columns, &selected);
        match table.show_single(ui, context.kit, &rows, self.focused, |key| {
            usize::try_from(key)
                .ok()
                .filter(|&index| index < rows.count())
        })? {
            TableRequest::Focus(row) => {
                self.focused = Some(row);
                None
            }
            TableRequest::Choose(row) | TableRequest::Toggle(row) => {
                Some(FindingRequest::Show(row))
            }
            TableRequest::Extend { focused, .. } => Some(FindingRequest::Show(focused)),
            TableRequest::Open(row) => Some(FindingRequest::Enter(row)),
            TableRequest::Remove | TableRequest::Sort(_) | _ => None,
        }
    }
}

/// The rows with what their texts are made of.
struct ShownRows<'a> {
    list: &'a FindingList,
    context: ViewContext<'a>,
}

impl TableRows for ShownRows<'_> {
    fn count(&self) -> usize {
        self.list.findings.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let finding = self.list.findings.get(row);
        let (Some(finding), Some(property)) = (finding, Property::ALL.get(column)) else {
            return Cow::default();
        };
        let ViewContext {
            translator,
            state,
            lengths,
            ..
        } = self.context;
        match property {
            Property::Severity => severity_name(finding.severity, translator),
            Property::Text => finding_text(finding, translator, lengths).into(),
            Property::Pieces => finding_pieces(finding, &state.project, translator).into(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        self.list.chosen == Some(row)
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_plan_check::api::Severity;
    use spwk_ports_component::api::ComponentId;
    use spwk_shared_kernel::api::ObjectId;

    use super::*;

    fn at(x: f64) -> Finding {
        Finding {
            rule: ComponentId::new("test"),
            severity: Severity::Note,
            message: MessageId::new("finding-loose-end"),
            lengths: Vec::new(),
            piece: ObjectId::FIRST,
            other: None,
            place: DVec2::new(x, 0.0),
        }
    }

    #[test]
    fn the_chosen_finding_stays_chosen_while_it_is_there() {
        let mut list = FindingList::default();
        list.follow(&[at(0.0), at(1.0)].into());
        assert_eq!(list.choose(1), Some(&at(1.0)));
        assert_eq!(list.choose(2), None);
        list.follow(&[at(1.0), at(2.0)].into());
        assert_eq!((list.focused, list.chosen), (Some(0), Some(0)));
        list.follow(&[at(2.0)].into());
        assert_eq!((list.focused, list.chosen), (None, None));
    }
}
