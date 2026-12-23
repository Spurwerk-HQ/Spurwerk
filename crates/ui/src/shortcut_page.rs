// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The page of the settings that changes the shortcuts (R-UI-3).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_ports_platform::api::ShortcutError;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ShortcutField;
use spwk_ui_kit::api::ShortcutInput;

use crate::command::Command;
use crate::key_map::ShortcutProblem;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsView;
use crate::shortcut_text;

/// The shortcuts of all commands, each in a field that records new keys.
#[derive(Debug, Default)]
pub(crate) struct ShortcutPage {
    /// The last keys that could not be taken.
    refused: Option<(Command, ShortcutProblem)>,
}

impl ShortcutPage {
    /// Adds the page to `ui` and returns what the user changed.
    pub(crate) fn show(&mut self, ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
        let translator = view.translator;
        let platform = view.kit.platform();
        let help = translator.text(MessageId::new("shortcuts-help"));
        Paragraph::new("help", &help).show(ui, view.kit);

        let prompt = translator.text(MessageId::new("shortcuts-press-keys"));
        let mut change = None;
        for command in view.key_map.commands().iter().copied() {
            let label = command.label(translator, platform);
            let keys = view.key_map.shortcut(command);
            let keys = keys.map(|keys| shortcut_text::text(keys, platform, translator));
            let refused = self.refused.filter(|(refused, _)| *refused == command);
            let problem = refused.map(|(_, problem)| problem);
            let problem = problem.or_else(|| view.key_map.problem(command));
            let problem = problem.map(|problem| problem_text(problem, view));
            let field = ShortcutField::new(command.id().as_str(), &label, &prompt)
                .keys(keys.as_deref())
                .error(problem.as_deref());
            if let Some(input) = field.show(ui, view.kit) {
                change = self.follow(command, input, view);
            }
        }

        let restore = translator.text(MessageId::new("shortcuts-restore"));
        if Button::new("restore", &restore)
            .show(ui, view.kit)
            .clicked()
        {
            self.refused = None;
            change = Some(Change::RestoreShortcuts);
        }
        change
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
