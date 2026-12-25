// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Pages that open in the web browser: the user guide (ADR-0019 rule 4) and the links of notes.

use std::fmt::Debug;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::WebAddress;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

/// How often the window asks whether the page is open.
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
    /// Files that belong to notes.
    ProjectFiles,
    /// Versions that the program kept.
    Versions,
    /// Opening layouts of other programs.
    ImportedLayouts,
    /// The track plan and how to change it.
    Plan,
    /// Laying articles.
    Placing,
    /// Track without an article, and track beside other track.
    FreeTrack,
    /// Curves between straights and arcs.
    Easements,
    /// Lines, texts and notes.
    Drawing,
    /// Joining and cutting track.
    Joining,
    /// Fitting turnouts and lengths into straight track.
    StraightTrack,
    /// Selecting, and the list of the objects.
    Objects,
    /// Moving, copying and deleting.
    Moving,
    /// The values of the selection.
    Values,
    /// The layers of the plan.
    Layers,
    /// What the checks of the plan found.
    Findings,
    /// Importing articles from other programs, and removing them.
    Imports,
    /// The details of an article.
    ArticleDetails,
    /// Articles that this computer does not have.
    MissingArticles,
    /// Taking over changed articles.
    ArticleUpdates,
    /// The parts that a layout needs.
    Parts,
    /// The parts of a list from a file.
    PartsFile,
    /// The prices of the user.
    Prices,
    /// The vehicles of the user.
    Collection,
    /// Printing and exporting.
    Export,
    /// Language, theme and scale.
    Settings,
    /// Installing and removing themes and languages.
    Packs,
    /// Backing up and restoring.
    Backups,
    /// Where the user's data is and what to do about damaged files.
    Data,
}

/// Something that the browser can show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// A page of the user guide in the language of the window, or in English.
    Guide {
        /// What it is about.
        topic: GuideTopic,
        /// The BCP 47 tag of the language.
        language: String,
    },
    /// A page of the web.
    Web(WebAddress),
}

/// Opens pages outside the program.
pub trait Browser: Debug {
    /// Begins to open `page` and returns at once.
    fn open(&mut self, page: Page);

    /// What became of the last call of [`open`](Self::open).
    fn state(&mut self) -> PageState;
}

/// How far a page is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PageState {
    /// The platform has not answered yet.
    Opening,
    /// The platform took the page over.
    Opened,
    /// The page does not open.
    Failed(PageFailure),
}

/// Why a page does not open.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PageFailure {
    /// The installation has no guide.
    NoGuide,
    /// No program took the page of the guide, whose path is given for the user.
    GuideNotOpened(String),
    /// No program took the page of the web.
    WebNotOpened(WebAddress),
}

/// The page that opens and the dialog that says why it does not.
#[derive(Debug)]
pub(crate) struct PageFlow {
    browser: Box<dyn Browser>,
    state: PageState,
}

impl PageFlow {
    pub(crate) const fn new(browser: Box<dyn Browser>) -> Self {
        let state = PageState::Opened;
        Self { browser, state }
    }

    /// Whether the dialog is open.
    pub(crate) const fn has_dialog(&self) -> bool {
        matches!(self.state, PageState::Failed(_))
    }

    pub(crate) fn open(&mut self, context: &Context, page: Page) {
        self.browser.open(page);
        self.state = PageState::Opening;
        context.request_repaint();
    }

    /// Follows the opening page and shows the dialog when it failed.
    pub(crate) fn show(&mut self, ui: &Ui, kit: &Kit, translator: &Translator) {
        if self.state == PageState::Opening {
            self.state = self.browser.state();
            ui.request_repaint_after(POLL);
        }
        let PageState::Failed(failure) = &self.state else {
            return;
        };
        let guide = MessageId::new("command-guide");
        let (title, text) = match failure {
            PageFailure::NoGuide => {
                let text = translator.text(MessageId::new("guide-missing"));
                (guide, text.into_owned())
            }
            PageFailure::GuideNotOpened(file) => {
                let arguments = Arguments::new().text("file", file);
                let text = MessageId::new("guide-not-opened");
                (guide, translator.text_with(text, &arguments))
            }
            PageFailure::WebNotOpened(address) => {
                let arguments = Arguments::new().text("address", address.as_str());
                let text = MessageId::new("link-not-opened");
                let title = MessageId::new("command-open-link");
                (title, translator.text_with(text, &arguments))
            }
        };
        let title = translator.text(title);
        let close = translator.text(MessageId::new("dialog-close"));
        let dialog = Dialog::<()>::new("page-failure", &title, &close);
        let outcome = dialog.show(ui, kit, |ui| {
            Paragraph::new("text", &text).show(ui, kit);
        });
        if outcome != DialogOutcome::Open {
            self.state = PageState::Opened;
        }
    }
}
