// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The user guide from inside the program (ADR-0019 rule 4).

use std::fmt::Debug;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

/// How often the window asks whether the guide is open.
const POLL: Duration = Duration::from_millis(100);

/// What the user wants to read about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GuideTopic {
    /// The main window with its workspaces and panels.
    Workbench,
    /// Opening and saving Projects.
    Project,
    /// Scale, gauge and limits of a Project.
    ProjectSettings,
    /// The track plan and how to change it.
    Plan,
    /// Language, theme and scale.
    Settings,
    /// Where the user's data is and what to do about damaged files.
    Data,
}

/// Opens the user guide outside the program.
pub trait Guide: Debug {
    /// Begins to open the page about `topic` in the language with the BCP 47 tag `language`, or in
    /// English, and returns at once.
    fn open(&mut self, topic: GuideTopic, language: &str);

    /// What became of the last call of [`open`](Self::open).
    fn state(&mut self) -> GuideState;
}

/// How far the guide is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GuideState {
    /// The platform has not answered yet.
    Opening,
    /// The platform took the page over.
    Opened,
    /// The guide does not open.
    Failed(GuideFailure),
}

/// Why the guide does not open.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GuideFailure {
    /// The installation has no guide.
    Missing,
    /// No program took the page, whose path is given for the user.
    NotOpened(String),
}

/// The guide and the dialog that says why it does not open.
#[derive(Debug)]
pub(crate) struct Help {
    guide: Box<dyn Guide>,
    state: GuideState,
}

impl Help {
    pub(crate) const fn new(guide: Box<dyn Guide>) -> Self {
        let state = GuideState::Opened;
        Self { guide, state }
    }

    /// Whether the dialog is open.
    pub(crate) const fn has_dialog(&self) -> bool {
        matches!(self.state, GuideState::Failed(_))
    }

    pub(crate) fn open(&mut self, context: &Context, topic: GuideTopic, translator: &Translator) {
        self.guide.open(topic, translator.tag());
        self.state = GuideState::Opening;
        context.request_repaint();
    }

    /// Follows the opening guide and shows the dialog when it failed.
    pub(crate) fn show(&mut self, ui: &Ui, kit: &Kit, translator: &Translator) {
        if self.state == GuideState::Opening {
            self.state = self.guide.state();
            ui.request_repaint_after(POLL);
        }
        let GuideState::Failed(failure) = &self.state else {
            return;
        };
        let text = match failure {
            GuideFailure::Missing => translator
                .text(MessageId::new("guide-missing"))
                .into_owned(),
            GuideFailure::NotOpened(file) => {
                let arguments = Arguments::new().text("file", file);
                translator.text_with(MessageId::new("guide-not-opened"), &arguments)
            }
        };
        let title = translator.text(MessageId::new("command-guide"));
        let close = translator.text(MessageId::new("dialog-close"));
        let dialog = Dialog::<()>::new("guide-failure", &title, &close);
        let outcome = dialog.show(ui, kit, |ui| {
            Paragraph::new("text", &text).show(ui, kit);
        });
        if outcome != DialogOutcome::Open {
            self.state = GuideState::Opened;
        }
    }
}
