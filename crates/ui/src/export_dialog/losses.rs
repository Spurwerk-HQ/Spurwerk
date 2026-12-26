// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What of the Project a format has no place for (design system 17 §4).

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ExportLoss;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Paragraph;

use crate::export_dialog::ExportContext;

/// What one Project loses in one format.
#[derive(Debug)]
pub(super) struct Losses {
    exporter: ComponentId,
    project: Arc<Project>,
    found: Vec<(MessageId, usize)>,
}

impl Losses {
    /// The losses of `project` in the format of `exporter`, counted anew only if one of them is
    /// another than in `kept`.
    pub(super) fn keep<'a>(
        kept: &'a mut Option<Self>,
        exporter: ExporterDescriptor,
        project: &Arc<Project>,
    ) -> &'a Self {
        let is_same = |one: &Self| {
            one.exporter == exporter.component.id && Arc::ptr_eq(&one.project, project)
        };
        let known = kept.take().filter(is_same);
        kept.insert(known.unwrap_or_else(|| Self {
            exporter: exporter.component.id,
            project: Arc::clone(project),
            found: found(exporter.losses, project),
        }))
    }

    pub(super) fn show(&self, ui: &mut Ui, context: ExportContext<'_>) {
        let (kit, translator) = context.look();
        if self.found.is_empty() {
            return;
        }
        let heading = translator.text(MessageId::new("export-losses"));
        Paragraph::new("losses", &heading).show(ui, kit);
        for (place, (message, count)) in self.found.iter().enumerate() {
            let count = Arguments::new().number("count", Number::whole(*count));
            let text = translator.text_with(*message, &count);
            Paragraph::new(("loss", place), &text).show(ui, kit);
        }
    }
}

fn found(losses: &[ExportLoss], project: &Project) -> Vec<(MessageId, usize)> {
    let counted = losses.iter().map(|loss| (loss, loss.count(project)));
    let there = counted.filter(|(_, count)| *count > 0);
    there
        .filter_map(|(loss, count)| Some((message(*loss)?, count)))
        .collect()
}

const fn message(loss: ExportLoss) -> Option<MessageId> {
    Some(match loss {
        ExportLoss::Articles => MessageId::new("export-loss-articles"),
        ExportLoss::UnknownShapes => MessageId::new("export-loss-shapes"),
        ExportLoss::UnknownHeights => MessageId::new("export-loss-heights"),
        ExportLoss::TrackBeds => MessageId::new("export-loss-beds"),
        ExportLoss::SingleRails => MessageId::new("export-loss-rails"),
        ExportLoss::Layers => MessageId::new("export-loss-layers"),
        ExportLoss::Drawings => MessageId::new("export-loss-drawings"),
        ExportLoss::Attachments => MessageId::new("export-loss-attachments"),
        ExportLoss::Settings => MessageId::new("export-loss-settings"),
        _ => return None,
    })
}
