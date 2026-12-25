// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which place of the user guide belongs to what is on the screen (ADR-0019 rule 4).

use eframe::egui::Context;
use eframe::egui::Ui;

use super::OpenDialog;
use super::Workbench;
use crate::browser::GuideTopic;
use crate::browser::Page;
use crate::command::Command;
use crate::docking::panel::Panel;

impl OpenDialog {
    const fn topic(&self) -> GuideTopic {
        match self {
            Self::Settings(_) => GuideTopic::Settings,
            Self::ProjectSettings => GuideTopic::ProjectSettings,
            Self::Parallel(_) | Self::Shape(_) => GuideTopic::FreeTrack,
            Self::Easement(_) => GuideTopic::Easements,
            Self::Drawing(_) => GuideTopic::Drawing,
            Self::Article(_) => GuideTopic::ArticleDetails,
            Self::Update(_) => GuideTopic::ArticleUpdates,
            Self::Join(_) | Self::Cut(_) => GuideTopic::Joining,
            Self::Refit(_) => GuideTopic::StraightTrack,
            Self::Paste(_) => GuideTopic::Moving,
            Self::Gallery(_) => GuideTopic::Packs,
            Self::Vehicle(_) => GuideTopic::Collection,
        }
    }
}

/// The topic of the panel that the user works in.
const fn panel_topic(panel: Panel) -> GuideTopic {
    match panel {
        Panel::TrackPlan => GuideTopic::Plan,
        Panel::Objects => GuideTopic::Objects,
        Panel::Findings => GuideTopic::Findings,
        Panel::Layers => GuideTopic::Layers,
        Panel::Inspector => GuideTopic::Values,
        Panel::Catalogue => GuideTopic::Placing,
        Panel::Parts => GuideTopic::Parts,
        Panel::PartsFile => GuideTopic::PartsFile,
        Panel::RollingStock => GuideTopic::Collection,
        Panel::ControlPanel | Panel::Throttles | Panel::Documents | Panel::Decoders => {
            GuideTopic::Workbench
        }
    }
}

impl Workbench {
    /// Opens the guide from an open dialog, unless the dialog used the keys itself.
    pub(super) fn help_in_dialog(&mut self, ui: &Ui) {
        let key_map = &self.key_map;
        let is_help = |keys| key_map.command(keys).filter(|one| *one == Command::Guide);
        if spwk_ui_kit::api::take_shortcut(ui, &self.kit, is_help).is_some() {
            self.open_guide(ui);
        }
    }

    /// Opens the guide at the place for what is on the screen.
    pub(super) fn open_guide(&mut self, context: &Context) {
        let topic = if self.notices.is_empty() {
            let dialog = self.dialog.as_ref().map(OpenDialog::topic);
            let panel = || self.docks.entered_panel().map(panel_topic);
            let packs = self.packs.has_dialog().then_some(GuideTopic::Packs);
            let backups = self.backups.has_dialog().then_some(GuideTopic::Backups);
            let packs = packs.or(backups);
            let topic = self.project.topic().or(packs).or(dialog).or_else(panel);
            topic.unwrap_or(GuideTopic::Workbench)
        } else {
            GuideTopic::Data
        };
        let language = self.translator.tag().to_owned();
        self.pages.open(context, Page::Guide { topic, language });
    }
}
