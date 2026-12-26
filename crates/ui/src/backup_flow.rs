// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backing data up and restoring it, step by step (R-NF-17).

use std::mem;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_document::api::Date;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;

use crate::backup_desk::BackupAnswer;
use crate::backup_desk::BackupDesk;
use crate::backup_desk::BackupRequest;
use crate::file_request::FileRequest;

mod restore;
mod save;

use restore::RestoreStep;
use save::SaveStep;

/// How often the window asks whether the disk is done.
const POLL: Duration = Duration::from_millis(50);

/// The extension of a backup.
const BACKUP_FILES: [&str; 1] = ["zip"];

/// What the user wants to do with backups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BackupCommand {
    Save,
    Restore,
}

/// What the user does, and how far that is.
#[derive(Debug, Default)]
enum Step {
    #[default]
    Idle,
    Saving(SaveStep),
    Restoring(RestoreStep),
}

/// What the workbench has to do for the dialogs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackupOrder {
    /// Tells the user this.
    Tell(String),
    /// Ends the program.
    Quit,
}

/// What comes after a step.
#[derive(Debug)]
enum Turn<S> {
    /// The same step waits for the user or the disk.
    Wait(S),
    /// Another step begins.
    Next(S),
    /// The way is done.
    Done(Option<BackupOrder>),
}

/// What the steps use.
struct Tools<'a> {
    ui: &'a Ui,
    kit: &'a Kit,
    translator: &'a Translator,
    files: &'a mut FileRequest,
    desk: &'a mut dyn BackupDesk,
    today: fn() -> Option<Date>,
}

impl Tools<'_> {
    fn text(&self, id: MessageId) -> String {
        self.translator.text(id).into_owned()
    }

    /// What became of the request; asks for another look soon while that is not known.
    fn answer(&mut self) -> Option<BackupAnswer> {
        let answer = self.desk.take_answer();
        if answer.is_none() {
            self.ui.request_repaint_after(POLL);
        }
        answer
    }

    fn backups(&self) -> FileKind {
        FileKind {
            name: self.text(MessageId::new("backup-file-kind")),
            extensions: BACKUP_FILES.to_vec(),
        }
    }
}

/// The dialogs about backups.
#[derive(Debug)]
pub(crate) struct BackupFlow {
    desk: Box<dyn BackupDesk>,
    today: fn() -> Option<Date>,
    step: Step,
}

impl BackupFlow {
    pub(crate) const fn new(desk: Box<dyn BackupDesk>, today: fn() -> Option<Date>) -> Self {
        Self {
            desk,
            today,
            step: Step::Idle,
        }
    }

    pub(crate) const fn has_dialog(&self) -> bool {
        !matches!(self.step, Step::Idle)
    }

    /// Lets the user choose what is backed up, `projects` among it as far as they exist. The data
    /// is that of the running program, or that in `source`.
    pub(crate) fn save(
        &mut self,
        context: &Context,
        source: Option<FileLocation>,
        projects: Vec<FileLocation>,
    ) {
        self.desk.ask(BackupRequest::FindProjects(projects));
        self.step = Step::Saving(SaveStep::new(source));
        context.request_repaint();
    }

    /// Lets the user choose a backup and what of it is restored.
    pub(crate) fn restore(&mut self, context: &Context) {
        self.desk.ask(BackupRequest::Look);
        self.step = Step::Restoring(RestoreStep::Looking);
        context.request_repaint();
    }

    /// Shows what the user has to answer or read; returns what the workbench has to do.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        files: &mut FileRequest,
    ) -> Option<BackupOrder> {
        let mut tools = Tools {
            ui,
            kit,
            translator,
            files,
            desk: self.desk.as_mut(),
            today: self.today,
        };
        let turn = match mem::take(&mut self.step) {
            Step::Idle => return None,
            Step::Saving(step) => step.show(&mut tools).map(Step::Saving),
            Step::Restoring(step) => step.show(&mut tools).map(Step::Restoring),
        };
        let (step, order) = match turn {
            Turn::Wait(step) => {
                self.step = step;
                return None;
            }
            Turn::Next(step) => (step, None),
            Turn::Done(order) => (Step::Idle, order),
        };
        self.step = step;
        ui.request_repaint();
        order
    }
}

impl<S> Turn<S> {
    fn map<T>(self, into: impl FnOnce(S) -> T) -> Turn<T> {
        match self {
            Self::Wait(step) => Turn::Wait(into(step)),
            Self::Next(step) => Turn::Next(into(step)),
            Self::Done(order) => Turn::Done(order),
        }
    }
}
