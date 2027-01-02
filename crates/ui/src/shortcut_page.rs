// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The page of the settings that changes the shortcuts (R-UI-3).

use eframe::egui::FocusDirection;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_ports_platform::api::ShortcutError;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::TextToken;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::SearchField;
use spwk_ui_kit::api::SearchRequest;
use spwk_ui_kit::api::Section;
use spwk_ui_kit::api::ShortcutField;
use spwk_ui_kit::api::ShortcutInput;

use crate::command::Command;
use crate::key_map::ShortcutProblem;
use crate::menus::contents;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsView;
use crate::shortcut_text;

/// The width in body font sizes from which keys have room beside the name of their command.
const MIN_ROW_WIDTH: f32 = 32.0;

/// The shortcuts of all commands, each in a field that records new keys.
#[derive(Debug, Default)]
pub(crate) struct ShortcutPage {
    /// What the shown commands contain in their name or keys.
    filter: String,
    /// The last keys that could not be taken.
    refused: Option<(Command, ShortcutProblem)>,
    restoring: Restoring,
}

/// Whether the user was asked to confirm that all changes go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Restoring {
    #[default]
    No,
    Asked,
}

/// A command with its texts.
struct Row {
    command: Command,
    label: String,
    keys: Option<String>,
}

impl ShortcutPage {
    /// Adds the page to `ui` and returns what the user changed.
    pub(crate) fn show(&mut self, ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
        let translator = view.translator;
        let help = translator.text(MessageId::new("shortcuts-help"));
        Paragraph::new("help", &help).show(ui, view.kit);

        let menus = contents(view.key_map.commands()).map(|(title, commands)| {
            let commands = commands.into_iter().flatten();
            let rows = commands.map(|command| row(command, view));
            let rows: Vec<_> = rows.filter(|row| self.shows(row)).collect();
            (title, rows)
        });
        let count: usize = menus.iter().map(|(_, rows)| rows.len()).sum();
        self.search(ui, view, count);

        let mut change = self.restore(ui, view);
        for (title, rows) in menus.iter().filter(|(_, rows)| !rows.is_empty()) {
            let heading = translator.text(*title);
            Section::new(title.as_str(), &heading).show(ui, view.kit, |ui| {
                for row in rows {
                    if let Some(input) = self.field(ui, view, row) {
                        change = self.follow(row.command, input, view);
                    }
                }
            });
        }
        change
    }

    /// Whether what the user searches for is in the name or the keys of a command.
    fn shows(&self, row: &Row) -> bool {
        let wanted = self.filter.trim().to_lowercase();
        let texts = [Some(&row.label), row.keys.as_ref()];
        let mut texts = texts.into_iter().flatten();
        texts.any(|text| text.to_lowercase().contains(&wanted))
    }

    fn search(&mut self, ui: &mut Ui, view: &SettingsView<'_>, count: usize) {
        let translator = view.translator;
        let name = translator.text(MessageId::new("shortcuts-search"));
        let clear = translator.text(MessageId::new("shortcuts-search-clear"));
        let results = if count == 0 {
            translator
                .text(MessageId::new("shortcuts-none-found"))
                .into_owned()
        } else {
            let arguments = Arguments::new().number("count", Number::whole(count));
            translator.text_with(MessageId::new("shortcuts-found"), &arguments)
        };
        let field = SearchField::new("search", &name, &clear);
        let asked = ui.scope(|ui| field.show(ui, view.kit, &self.filter, &results));
        match asked.inner {
            Some(SearchRequest::Filter(filter)) => self.filter = filter,
            Some(SearchRequest::EnterResults) => {
                ui.memory_mut(|memory| memory.move_focus(FocusDirection::Next));
            }
            None => {}
        }
    }

    /// The button that gives up all changes, and the question before it.
    fn restore(&mut self, ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
        let translator = view.translator;
        let label = translator.text(MessageId::new("shortcuts-restore"));
        let has_changes = !view.key_map.changes().is_empty();
        let button = ui.add_enabled_ui(has_changes, |ui| {
            Button::new("restore", &label).show(ui, view.kit)
        });
        if button.inner.clicked() {
            self.restoring = Restoring::Asked;
        }
        if self.restoring == Restoring::No {
            return None;
        }

        let title = translator.text(MessageId::new("shortcuts-restore-title"));
        let effect = translator.text(MessageId::new("shortcuts-restore-effect"));
        let confirm = translator.text(MessageId::new("shortcuts-restore-confirm"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let question = Dialog::new("restore-question", &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&effect)
            .action(ActionKind::Destructive, &confirm, ());
        let outcome = question.show(ui, view.kit, |_| {});
        if outcome == DialogOutcome::Open {
            return None;
        }
        self.restoring = Restoring::No;
        if outcome == DialogOutcome::Cancelled {
            return None;
        }
        self.refused = None;
        Some(Change::RestoreShortcuts)
    }

    fn field(&self, ui: &mut Ui, view: &SettingsView<'_>, row: &Row) -> Option<ShortcutInput> {
        let prompt = view.translator.text(MessageId::new("shortcuts-press-keys"));
        let refused = self.refused.filter(|(refused, _)| *refused == row.command);
        let problem = refused.map(|(_, problem)| problem);
        let problem = problem.or_else(|| view.key_map.problem(row.command));
        let problem = problem.map(|problem| problem_text(problem, view));
        let least = MIN_ROW_WIDTH * view.kit.font(TextToken::Body).size;
        let place = if ui.available_width() < least {
            LabelPlace::Above
        } else {
            LabelPlace::Leading
        };
        ShortcutField::new(row.command.id().as_str(), &row.label, &prompt)
            .label_place(place)
            .keys(row.keys.as_deref())
            .error(problem.as_deref())
            .show(ui, view.kit)
    }
    /// Takes what the user pressed, or remembers why it cannot be taken.
    fn follow(
        &mut self,
        command: Command,
        input: ShortcutInput,
        view: &SettingsView<'_>,
    ) -> Option<Change> {
        let keys = match input {
            ShortcutInput::Pressed(keys) => view.key_map.check(command, keys).map(|()| Some(keys)),
            ShortcutInput::Refused(error) => Err(ShortcutProblem::Invalid(error)),
            ShortcutInput::Removed => Ok(None),
        };
        self.refused = keys.err().map(|problem| (command, problem));
        Some(Change::Shortcut(command, keys.ok()?))
    }
}

fn row(command: Command, view: &SettingsView<'_>) -> Row {
    let platform = view.kit.platform();
    let keys = view.key_map.shortcut(command);
    Row {
        command,
        label: command.label(view.translator, platform),
        keys: keys.map(|keys| shortcut_text::text(keys, platform, view.translator)),
    }
}

/// The sentence that says what is wrong and what to do.
fn problem_text(problem: ShortcutProblem, view: &SettingsView<'_>) -> String {
    let translator = view.translator;
    let platform = view.kit.platform();
    let id = match problem {
        ShortcutProblem::Taken(command) => {
            let command = command.label(translator, platform);
            let arguments = Arguments::new().text("command", &command);
            return translator.text_with(MessageId::new("shortcuts-taken"), &arguments);
        }
        ShortcutProblem::Invalid(ShortcutError::NeedsModifier) => {
            let modifier = shortcut_text::primary_name(platform, translator);
            let arguments = Arguments::new().text("modifier", &modifier);
            return translator.text_with(MessageId::new("shortcuts-needs-modifier"), &arguments);
        }
        ShortcutProblem::Reserved => MessageId::new("shortcuts-reserved"),
        ShortcutProblem::Invalid(ShortcutError::EmergencyStop) => {
            MessageId::new("shortcuts-emergency-stop")
        }
        ShortcutProblem::Invalid(ShortcutError::UnknownKey | _) => {
            MessageId::new("shortcuts-unknown-key")
        }
    };
    translator.text(id).into_owned()
}
