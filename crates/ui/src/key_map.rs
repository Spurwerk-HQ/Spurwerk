// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which keys start which command (R-UI-3).

use eframe::egui::Ui;
use spwk_ports_platform::api::Shortcut;
use spwk_ports_platform::api::ShortcutError;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

use crate::command::Command;
use crate::preferences::ShortcutChanges;
use crate::reserved_keys;

/// The shortcuts of all commands: the defaults of the platform and what the user changed.
#[derive(Clone, Debug)]
pub(crate) struct KeyMap {
    platform: Platform,
    commands: Vec<Command>,
    changes: ShortcutChanges,
}

/// Why keys cannot start a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShortcutProblem {
    /// The keys are no shortcut.
    Invalid(ShortcutError),
    /// The platform or the program needs the keys.
    Reserved,
    /// Another command has the keys.
    Taken(Command),
}

impl KeyMap {
    pub(crate) const fn new(
        platform: Platform,
        commands: Vec<Command>,
        changes: ShortcutChanges,
    ) -> Self {
        Self {
            platform,
            commands,
            changes,
        }
    }

    pub(crate) fn commands(&self) -> &[Command] {
        &self.commands
    }

    pub(crate) const fn changes(&self) -> &ShortcutChanges {
        &self.changes
    }

    /// The keys that start `command`.
    pub(crate) fn shortcut(&self, command: Command) -> Option<Shortcut> {
        let change = self.changes.get(command.id().as_str());
        change.map_or_else(|| command.default_shortcut(self.platform), |keys| *keys)
    }

    /// Takes the keys that the user pressed and returns the command that they start.
    ///
    /// While the user types text, the keys for editing text belong to the text.
    pub(crate) fn take_command(&self, ui: &Ui, kit: &Kit) -> Option<Command> {
        let is_typing = ui.text_edit_focused();
        spwk_ui_kit::api::take_shortcut(ui, kit, |keys| {
            let is_for_text = is_typing && reserved_keys::is_text_editing(keys);
            self.command(keys).filter(|_| !is_for_text)
        })
    }

    /// The command that `keys` start; what the user chose goes before a default.
    pub(crate) fn command(&self, keys: Shortcut) -> Option<Command> {
        let commands = self.commands.iter().copied();
        let mut started = commands.filter(|command| self.shortcut(*command) == Some(keys));
        let is_chosen = |command: &Command| self.changes.contains_key(command.id().as_str());
        let has_keys = started.clone().find(is_chosen).or_else(|| started.next());
        let has_second = |command: &Command| {
            !is_chosen(command) && command.second_shortcut(self.platform) == Some(keys)
        };
        has_keys.or_else(|| self.commands.iter().copied().find(has_second))
    }

    /// What is wrong with the present shortcut of `command`.
    pub(crate) fn problem(&self, command: Command) -> Option<ShortcutProblem> {
        let keys = self.shortcut(command)?;
        if let Some(other) = self.command(keys).filter(|other| *other != command) {
            return Some(ShortcutProblem::Taken(other));
        }
        self.is_reserved(command, keys)
            .then_some(ShortcutProblem::Reserved)
    }

    /// Finds out whether `keys` could start `command`.
    pub(crate) fn check(&self, command: Command, keys: Shortcut) -> Result<(), ShortcutProblem> {
        if self.is_reserved(command, keys) {
            return Err(ShortcutProblem::Reserved);
        }
        let mut others = self.commands.iter().filter(|other| **other != command);
        match others.find(|other| self.shortcut(**other) == Some(keys)) {
            Some(other) => Err(ShortcutProblem::Taken(*other)),
            None => Ok(()),
        }
    }

    /// Lets `keys` start `command`, or no keys at all.
    pub(crate) fn set(&mut self, command: Command, keys: Option<Shortcut>) {
        let id = command.id().as_str();
        if keys == command.default_shortcut(self.platform) {
            self.changes.remove(id);
        } else {
            self.changes.insert(id.to_owned(), keys);
        }
    }

    /// Gives every command its default shortcut again.
    pub(crate) fn restore(&mut self) {
        self.changes.clear();
    }

    /// A default is never reserved, since the command is what the platform keeps the keys for.
    fn is_reserved(&self, command: Command, keys: Shortcut) -> bool {
        command.default_shortcut(self.platform) != Some(keys)
            && reserved_keys::is_reserved(keys, self.platform)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::workspace::Workspace;

    const PLAN: Command = Command::Show(Workspace::Plan);
    const BUILD: Command = Command::Show(Workspace::Build);
    const PLATFORMS: [Platform; 3] = [Platform::Windows, Platform::MacOs, Platform::Linux];

    fn key_map(platform: Platform) -> KeyMap {
        let commands = Command::all(&Workspace::ALL);
        KeyMap::new(platform, commands, ShortcutChanges::new())
    }

    fn keys(text: &str) -> Shortcut {
        text.parse().unwrap()
    }

    #[test]
    fn the_defaults_start_their_commands_and_have_no_problem() {
        for platform in PLATFORMS {
            let map = key_map(platform);
            for command in map.commands() {
                assert_eq!(map.problem(*command), None, "{platform:?} {command:?}");
                if let Some(keys) = map.shortcut(*command) {
                    assert_eq!(map.command(keys), Some(*command), "{platform:?} {keys}");
                }
            }
            let ids: BTreeSet<_> = map.commands().iter().map(|command| command.id()).collect();
            assert_eq!(ids.len(), map.commands().len());
        }
    }

    #[test]
    fn a_change_replaces_the_default_until_it_is_restored() {
        let mut map = key_map(Platform::Windows);
        map.set(PLAN, Some(keys("Primary+K")));
        assert_eq!(map.command(keys("Primary+K")), Some(PLAN));
        assert_eq!(map.command(keys("Primary+1")), None);
        map.set(PLAN, None);
        assert_eq!(map.shortcut(PLAN), None);
        map.set(PLAN, Some(keys("Primary+1")));
        assert!(map.changes().is_empty(), "the default is no change");
        map.set(PLAN, None);
        map.restore();
        assert_eq!(map.shortcut(PLAN), Some(keys("Primary+1")));
    }

    #[test]
    fn keys_of_another_command_or_of_the_platform_are_refused() {
        let map = key_map(Platform::Windows);
        let check = |text| map.check(PLAN, keys(text));
        assert_eq!(check("Primary+3"), Err(ShortcutProblem::Taken(BUILD)));
        assert_eq!(check("Alt+F4"), Err(ShortcutProblem::Reserved));
        assert_eq!(check("Primary+1"), Ok(()));
        assert_eq!(check("F5"), Ok(()));
        assert_eq!(map.check(Command::Quit, keys("Alt+F4")), Ok(()));
    }

    #[test]
    fn a_conflict_in_the_stored_changes_is_shown_and_the_change_wins() {
        let changes = [("workspace-plan".to_owned(), Some(keys("Primary+3")))];
        let commands = Command::all(&Workspace::ALL);
        let map = KeyMap::new(Platform::Linux, commands, changes.into());
        assert_eq!(map.command(keys("Primary+3")), Some(PLAN));
        assert_eq!(map.problem(BUILD), Some(ShortcutProblem::Taken(PLAN)));
        assert_eq!(map.problem(PLAN), None);
    }
}
