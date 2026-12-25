// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The questions about deleting data and what became of it (design system 13 §24).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::removal_desk::RemovableFolder;
use crate::removal_desk::RemovableKind;
use crate::removal_desk::RemovalObstacle;
use crate::removal_desk::RemovedFolder;
use crate::size_text;

/// What is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemovalPurpose {
    /// A start found the data of other pre-releases.
    PreReleases,
    /// The user wants to delete the data of the program.
    Everything,
}

/// What the user wants to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemovalChoice {
    BackUp,
    Delete,
}

/// The folders to choose from, and what is chosen.
#[derive(Debug)]
pub(crate) struct RemovalDialog {
    purpose: RemovalPurpose,
    folders: Vec<(RemovableFolder, Marked)>,
    may_miss_some: bool,
    /// Whether the next start asks again.
    asks_again: Marked,
    /// What the user reads about the backups of this question.
    backups: Vec<String>,
}

impl RemovalDialog {
    /// Asks about `folders`, of which only the data of this version is chosen.
    pub(crate) fn new(
        purpose: RemovalPurpose,
        folders: Vec<RemovableFolder>,
        may_miss_some: bool,
    ) -> Self {
        let folders = folders.into_iter().map(|folder| {
            let is_own = matches!(folder.kind, RemovableKind::Own(_));
            let is_chosen = is_own && folder.obstacle.is_none();
            let mark = if is_chosen { Marked::Yes } else { Marked::No };
            (folder, mark)
        });
        Self {
            purpose,
            folders: folders.collect(),
            may_miss_some,
            asks_again: Marked::Yes,
            backups: Vec::new(),
        }
    }

    pub(crate) fn chosen(&self) -> impl Iterator<Item = &RemovableFolder> {
        let chosen = self.folders.iter();
        let chosen = chosen.filter(|(_, mark)| *mark == Marked::Yes);
        chosen.map(|(folder, _)| folder)
    }

    pub(crate) const fn asks_again(&self) -> Marked {
        self.asks_again
    }

    /// Tells the user about a backup that was saved.
    pub(crate) fn note_backup(&mut self, text: String) {
        self.backups.push(text);
    }

    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<RemovalChoice> {
        let text = |id| translator.text(id);
        let (title, hint, cancel) = match self.purpose {
            RemovalPurpose::PreReleases => (
                MessageId::new("removal-pre-releases-title"),
                MessageId::new("removal-pre-releases-hint"),
                MessageId::new("removal-keep-all"),
            ),
            RemovalPurpose::Everything => (
                MessageId::new("removal-title"),
                MessageId::new("removal-hint"),
                MessageId::new("dialog-cancel"),
            ),
        };
        let (title, hint, cancel) = (text(title), text(hint), text(cancel));
        let delete = text(MessageId::new("removal-delete"));
        let mut dialog = Dialog::new("removal", &title, &cancel).description(&hint);
        let has_choice = self.chosen().next().is_some();
        if has_choice {
            dialog = dialog.action(ActionKind::Destructive, &delete, RemovalChoice::Delete);
        }
        let mut choice = None;
        let outcome = dialog.show(ui, kit, |ui| {
            for (index, (folder, mark)) in self.folders.iter_mut().enumerate() {
                show_folder(ui, (kit, translator), index, folder, mark);
            }
            if self.may_miss_some {
                let text = text(MessageId::new("removal-may-miss-some"));
                Paragraph::new("missed", &text).show(ui, kit);
            }
            let back_up = text(MessageId::new("removal-back-up"));
            if has_choice && Button::new("back-up", &back_up).show(ui, kit).clicked() {
                choice = Some(RemovalChoice::BackUp);
            }
            for (index, saved) in self.backups.iter().enumerate() {
                Paragraph::new(("saved", index), saved).show(ui, kit);
            }
            if self.purpose == RemovalPurpose::PreReleases {
                let label = text(MessageId::new("removal-ask-again"));
                let check = CheckBox::new("ask-again", &label);
                self.asks_again = check
                    .show(ui, kit, self.asks_again)
                    .unwrap_or(self.asks_again);
            }
        });
        choice.map_or(outcome, DialogOutcome::Chosen)
    }
}

/// Offers one folder, or says why it stays.
fn show_folder(
    ui: &mut Ui,
    (kit, translator): (&Kit, &Translator),
    key: usize,
    folder: &RemovableFolder,
    mark: &mut Marked,
) {
    if let Some(obstacle) = folder.obstacle {
        let text = left(&folder.folder, obstacle, translator);
        Paragraph::new(key, &text).show(ui, kit);
        return;
    }
    let size = size_text::size(folder.bytes, translator);
    let arguments = Arguments::new().text("size", &size);
    let name = folder.folder.name();
    let label = match &folder.kind {
        RemovableKind::Own(_) => translator.text_with(MessageId::new("removal-own"), &arguments),
        RemovableKind::PreRelease => {
            let id = MessageId::new("removal-pre-release");
            translator.text_with(id, &arguments.text("version", &name))
        }
        RemovableKind::Chosen => translator.text_with(MessageId::new("removal-chosen"), &arguments),
    };
    let place = path(&folder.folder);
    let check = CheckBox::new(key, &label).hint(&place);
    *mark = check.show(ui, kit, *mark).unwrap_or(*mark);
    if let RemovableKind::Own(pre_releases) = &folder.kind
        && !pre_releases.is_empty()
    {
        let versions = pre_releases.join(", ");
        let arguments = Arguments::new().text("versions", &versions);
        let text = translator.text_with(MessageId::new("removal-with-pre-releases"), &arguments);
        let text = Paragraph::new("pre-releases", &text).kind(ParagraphKind::Hint);
        text.show(ui, kit);
    }
}

/// Says which folders are gone, and which are not and why.
pub(crate) fn show_result(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    folders: &[RemovedFolder],
) -> DialogOutcome<()> {
    let title = translator.text(MessageId::new("removal-done-title"));
    let close = translator.text(MessageId::new("dialog-close"));
    Dialog::new("removal-done", &title, &close).show(ui, kit, |ui| {
        for (index, one) in folders.iter().enumerate() {
            let text = match one.obstacle {
                Some(obstacle) => left(&one.folder, obstacle, translator),
                None => with_folder(MessageId::new("removal-deleted"), &one.folder, translator),
            };
            Paragraph::new(index, &text).show(ui, kit);
        }
    })
}

fn left(folder: &FileLocation, obstacle: RemovalObstacle, translator: &Translator) -> String {
    let id = match obstacle {
        RemovalObstacle::InUse => MessageId::new("removal-in-use"),
        RemovalObstacle::Foreign => MessageId::new("removal-foreign"),
        RemovalObstacle::Disk => MessageId::new("removal-disk"),
    };
    with_folder(id, folder, translator)
}

fn with_folder(id: MessageId, folder: &FileLocation, translator: &Translator) -> String {
    let path = path(folder);
    let arguments = Arguments::new().text("folder", &path);
    translator.text_with(id, &arguments)
}

fn path(folder: &FileLocation) -> String {
    folder.as_path().display().to_string()
}
