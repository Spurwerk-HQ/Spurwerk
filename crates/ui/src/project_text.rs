// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about the open Project and its file.

use std::collections::BTreeSet;

use spwk_catalogue::api::ArticleId;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileLocation;
use spwk_project::api::ArticleUse;
use spwk_project::api::EditKind;
use spwk_project::api::EditSummary;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Platform;

use crate::attachment_text;
use crate::catalogue_text;
use crate::collection_text;
use crate::command;
use crate::layout_text;
use crate::price_text;
use crate::project_desk::Changes;
use crate::project_desk::MissingPart;
use crate::project_desk::MissingReason;
use crate::project_desk::OpenFailure;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectNotice;
use crate::project_desk::ProjectPart;
use crate::project_desk::ProjectState;
use crate::project_desk::SaveProblem;
use crate::project_flow::ArticleObstacle;
use crate::vehicle_import_text;

/// The content of a dialog that only tells something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NoticeText {
    pub(crate) title: String,
    pub(crate) paragraphs: Vec<String>,
}

/// The name of the shown Project.
pub(crate) fn name(state: &ProjectState, translator: &Translator) -> String {
    name_of(state.file.as_ref(), state.name.as_deref(), translator)
}

/// The name of a Project: that of its file, or what one without a file is called.
pub(crate) fn name_of(
    file: Option<&FileLocation>,
    name: Option<&str>,
    translator: &Translator,
) -> String {
    let stem = file.and_then(|file| file.as_path().file_stem());
    let stem = stem.map(|stem| stem.to_string_lossy().into_owned());
    stem.or_else(|| name.map(str::to_owned)).unwrap_or_else(|| {
        let untitled = MessageId::new("project-untitled");
        translator.text(untitled).into_owned()
    })
}

/// The title of the main window.
pub(crate) fn window_title(
    state: &ProjectState,
    translator: &Translator,
    platform: Platform,
) -> String {
    let name = name(state, translator);
    let is_editable = state.access == ProjectAccess::Editable;
    let status = match state.changes {
        Changes::Unsaved => "changed",
        Changes::None if is_editable => "saved",
        Changes::None => "read-only",
    };
    let arguments = Arguments::new()
        .text("name", &name)
        .text("state", status)
        .text("platform", command::platform_name(platform));
    translator.text_with(MessageId::new("window-title"), &arguments)
}

/// Says that the Project has changes that no file holds.
pub(crate) fn unsaved(state: &ProjectState, translator: &Translator) -> String {
    let name = name(state, translator);
    let arguments = Arguments::new().text("name", &name);
    translator.text_with(MessageId::new("project-unsaved"), &arguments)
}

/// The label of the command that undoes `edit`, or of the command as such.
pub(crate) fn undo_label(edit: Option<EditSummary>, translator: &Translator) -> String {
    edit_label(MessageId::new("command-undo"), edit, translator)
}

/// The label of the command that does `edit` again, or of the command as such.
pub(crate) fn redo_label(edit: Option<EditSummary>, translator: &Translator) -> String {
    edit_label(MessageId::new("command-redo"), edit, translator)
}

fn edit_label(id: MessageId, edit: Option<EditSummary>, translator: &Translator) -> String {
    let count = edit.map_or(0, |edit| edit.pieces);
    let arguments = Arguments::new()
        .text("edit", edit.map_or("none", |edit| edit_name(edit.kind)))
        .number("count", Number::whole(count));
    translator.text_with(id, &arguments)
}

/// The edit as messages select by it.
const fn edit_name(kind: EditKind) -> &'static str {
    match kind {
        EditKind::Settings => "settings",
        EditKind::Place => "place",
        EditKind::Remove => "remove",
        EditKind::Move => "move",
        EditKind::Arrange => "arrange",
        EditKind::Mirror => "mirror",
        EditKind::Connect => "connect",
        EditKind::Disconnect => "disconnect",
        EditKind::Bridge => "bridge",
        EditKind::UpdateArticles => "update-articles",
        EditKind::Split => "split",
        EditKind::Merge => "merge",
        EditKind::Insulate => "insulate",
        EditKind::SetHeight => "set-height",
        EditKind::ChangeBed => "change-bed",
        EditKind::Reshape => "reshape",
        EditKind::Refit => "refit",
        EditKind::Ease => "ease",
        EditKind::Annotate => "annotate",
        EditKind::Redraw => "redraw",
        EditKind::SetPurpose => "set-purpose",
        EditKind::Ungroup => "ungroup",
        EditKind::Attach => "attach",
        EditKind::Lock => "lock",
        EditKind::Unlock => "unlock",
        EditKind::MoveToLayer => "move-to-layer",
        EditKind::AddLayer => "add-layer",
        EditKind::ChangeLayer => "change-layer",
        EditKind::RemoveLayer => "remove-layer",
        _ => "none",
    }
}

/// Says how `articles` of `project` kept a command from being carried out.
pub(crate) fn obstacle(
    obstacle: ArticleObstacle,
    articles: &BTreeSet<ArticleId>,
    project: &Project,
    translator: &Translator,
) -> NoticeText {
    let used = articles.iter().filter_map(|id| project.article(*id));
    let numbers = used.filter_map(ArticleUse::number);
    let numbers: BTreeSet<_> = numbers.map(|number| number.number.as_str()).collect();
    let numbers = Vec::from_iter(numbers).join(", ");
    let values = Arguments::new()
        .text("articles", &numbers)
        .number("count", Number::whole(articles.len()));
    let (title, text) = match obstacle {
        ArticleObstacle::NoCounterpart => (
            MessageId::new("mirror-failed-title"),
            MessageId::new("mirror-failed"),
        ),
        ArticleObstacle::OtherVersion => (
            MessageId::new("paste-failed-title"),
            MessageId::new("paste-failed"),
        ),
        ArticleObstacle::NotCopied => (
            MessageId::new("copy-failed-title"),
            MessageId::new("copy-failed"),
        ),
    };
    NoticeText {
        title: translator.text(title).into_owned(),
        paragraphs: vec![translator.text_with(text, &values)],
    }
}

/// Says that the export into the file called `file` is done.
pub(crate) fn exported(file: &str, translator: &Translator) -> String {
    let arguments = Arguments::new().text("file", file);
    translator.text_with(MessageId::new("export-done"), &arguments)
}

/// What the user reads about `notice`.
pub(crate) fn notice(
    notice: &ProjectNotice,
    state: &ProjectState,
    translator: &Translator,
) -> NoticeText {
    let (title, paragraphs) = match notice {
        ProjectNotice::OpenedReadOnly => (
            MessageId::new("project-read-only-title"),
            read_only(&state.access, translator),
        ),
        ProjectNotice::NotOpened(file, failure) => (
            MessageId::new("project-not-opened-title"),
            vec![not_opened(file, failure, translator)],
        ),
        ProjectNotice::NotSaved(file, problem) => {
            let arguments = Arguments::new().text("file", file);
            let text = translator.text_with(not_saved_id(*problem), &arguments);
            (MessageId::new("project-not-saved-title"), vec![text])
        }
        ProjectNotice::NotExported(file, problem) => {
            let id = match problem {
                SaveProblem::NoFolder => MessageId::new("export-no-folder"),
                SaveProblem::Denied => MessageId::new("export-denied"),
                SaveProblem::NoSpace => MessageId::new("export-no-space"),
                SaveProblem::OwnFile | SaveProblem::OtherProject => {
                    MessageId::new("export-open-project")
                }
                SaveProblem::TooLarge | SaveProblem::NotWritten => {
                    MessageId::new("export-not-written")
                }
            };
            let arguments = Arguments::new().text("file", file);
            let text = translator.text_with(id, &arguments);
            (MessageId::new("export-failed-title"), vec![text])
        }
        ProjectNotice::NotKept(problem) => {
            let text = translator.text(not_kept_id(*problem)).into_owned();
            (MessageId::new("autosave-failed-title"), vec![text])
        }
        ProjectNotice::FilesLost => {
            let texts = [
                MessageId::new("files-lost"),
                MessageId::new("files-lost-restart"),
            ];
            (
                MessageId::new("files-lost-title"),
                texts.map(|id| translator.text(id).into_owned()).into(),
            )
        }
        ProjectNotice::MissingArticles(missing) => (
            MessageId::new("missing-articles-title"),
            catalogue_text::missing(missing, translator),
        ),
        ProjectNotice::NotImported(file, failure) => (
            MessageId::new("import-failed-title"),
            vec![catalogue_text::not_imported(file, failure, translator)],
        ),
        ProjectNotice::LayoutNotImported(file, failure) => (
            MessageId::new("import-failed-title"),
            vec![layout_text::not_imported(file, failure, translator)],
        ),
        ProjectNotice::VehiclesNotImported(file, failure) => (
            MessageId::new("import-failed-title"),
            vec![vehicle_import_text::not_imported(file, failure, translator)],
        ),
        ProjectNotice::NotAttached(file, failure) => (
            MessageId::new("attach-failed-title"),
            vec![attachment_text::not_attached(file, *failure, translator)],
        ),
        ProjectNotice::CatalogueNotSaved(problem) => (
            MessageId::new("catalogue-not-changed-title"),
            vec![catalogue_text::not_changed(*problem, translator)],
        ),
        ProjectNotice::CatalogueUnread(sets) => (
            MessageId::new("catalogue-unread-title"),
            catalogue_text::unread(*sets, translator),
        ),
        ProjectNotice::ListNotImported(_, file, failure) => (
            MessageId::new("import-failed-title"),
            vec![price_text::not_imported(file, failure, translator)],
        ),
        ProjectNotice::PricesNotSaved(problem) => (
            MessageId::new("prices-not-changed-title"),
            vec![price_text::not_changed(*problem, translator)],
        ),
        ProjectNotice::Collection(notice) => {
            let versions = &state.collection.versions;
            let (title, text) = collection_text::notice(*notice, versions, translator);
            (title, vec![text])
        }
        ProjectNotice::PricesUnread => {
            let text = translator.text(MessageId::new("prices-unread"));
            (
                MessageId::new("prices-unread-title"),
                vec![text.into_owned()],
            )
        }
    };
    NoticeText {
        title: translator.text(title).into_owned(),
        paragraphs,
    }
}

fn read_only(access: &ProjectAccess, translator: &Translator) -> Vec<String> {
    let missing = match access {
        ProjectAccess::Editable => &[],
        ProjectAccess::ReadOnly(missing) => missing.as_slice(),
    };
    let parts = missing.iter().map(|part| {
        let arguments = Arguments::new().text("part", part_name(*part));
        let id = match part.reason {
            MissingReason::Damaged => MessageId::new("project-part-damaged"),
            MissingReason::Newer => MessageId::new("project-part-newer"),
            MissingReason::NotMigrated => MessageId::new("project-part-not-migrated"),
        };
        translator.text_with(id, &arguments)
    });
    let advice = if access.allows_copy() {
        MessageId::new("project-read-only-damaged")
    } else {
        MessageId::new("project-read-only-newer")
    };
    let advice = translator.text(advice).into_owned();
    parts.chain([advice]).collect()
}

/// The part as messages select by it.
const fn part_name(missing: MissingPart) -> &'static str {
    match missing.part {
        ProjectPart::Settings => "settings",
        ProjectPart::Articles => "articles",
        ProjectPart::Track => "track",
        ProjectPart::Attachments => "attachments",
    }
}

fn not_opened(file: &str, failure: &OpenFailure, translator: &Translator) -> String {
    let arguments = Arguments::new().text("file", file);
    let (id, arguments) = match failure {
        OpenFailure::Missing => (MessageId::new("project-open-missing"), arguments),
        OpenFailure::Denied => (MessageId::new("project-open-denied"), arguments),
        OpenFailure::TooLarge => (MessageId::new("project-open-too-large"), arguments),
        OpenFailure::NoProject => (MessageId::new("project-open-no-project"), arguments),
        OpenFailure::Broken => (MessageId::new("project-open-broken"), arguments),
        OpenFailure::OtherPreRelease(version) => (
            MessageId::new("project-open-other-pre-release"),
            arguments.text("version", version),
        ),
        OpenFailure::Newer => (MessageId::new("project-open-newer"), arguments),
        OpenFailure::Unreadable => (MessageId::new("project-open-unreadable"), arguments),
    };
    translator.text_with(id, &arguments)
}

const fn not_kept_id(problem: SaveProblem) -> MessageId {
    match problem {
        SaveProblem::NoSpace => MessageId::new("autosave-no-space"),
        SaveProblem::TooLarge => MessageId::new("autosave-too-large"),
        SaveProblem::NoFolder
        | SaveProblem::Denied
        | SaveProblem::OwnFile
        | SaveProblem::OtherProject
        | SaveProblem::NotWritten => MessageId::new("autosave-not-written"),
    }
}

const fn not_saved_id(problem: SaveProblem) -> MessageId {
    match problem {
        SaveProblem::NoFolder => MessageId::new("project-save-no-folder"),
        SaveProblem::Denied => MessageId::new("project-save-denied"),
        SaveProblem::NoSpace => MessageId::new("project-save-no-space"),
        SaveProblem::TooLarge => MessageId::new("project-save-too-large"),
        SaveProblem::OwnFile => MessageId::new("project-save-damaged-original"),
        SaveProblem::OtherProject => MessageId::new("project-save-other-project"),
        SaveProblem::NotWritten => MessageId::new("project-save-not-written"),
    }
}
