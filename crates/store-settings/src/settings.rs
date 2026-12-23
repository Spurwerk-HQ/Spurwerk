// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings and their names in the file.

use std::collections::BTreeMap;

use spwk_ports_platform::api::Shortcut;
use spwk_ports_platform::api::ShortcutError;
use toml::Table;
use toml::Value;

use crate::problem::SettingsProblem;

const LANGUAGE: &str = "language";
const THEME: &str = "theme";
const SCALE: &str = "scale";
const SHORTCUTS: &str = "shortcuts";
/// Stands for a command that no keys start.
const NO_SHORTCUT: &str = "";

/// What the user set; `None` leaves the choice to the program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The BCP 47 tag of the language.
    pub language: Option<String>,
    /// The ID of the theme.
    pub theme: Option<String>,
    /// The size of the user interface in per cent.
    pub scale: Option<u16>,
    /// The shortcuts that differ from the defaults, by command ID; `None` where no keys start the
    /// command.
    pub shortcuts: BTreeMap<String, Option<Shortcut>>,
}

impl Settings {
    /// Reads every setting it knows and adds a problem for each value it cannot use.
    pub(crate) fn read(table: &Table, problems: &mut Vec<SettingsProblem>) -> Self {
        let mut reader = Reader { table, problems };
        Self {
            language: reader.value(LANGUAGE, text),
            theme: reader.value(THEME, text),
            scale: reader.value(SCALE, |value| u16::try_from(value.as_integer()?).ok()),
            shortcuts: reader.shortcuts(),
        }
    }

    /// Puts every setting into `table` and leaves entries it does not know as they are.
    pub(crate) fn write(&self, table: &mut Table) {
        let shortcuts: Table = self
            .shortcuts
            .iter()
            .map(|(command, shortcut)| {
                let keys = shortcut.map_or_else(|| NO_SHORTCUT.to_owned(), |keys| keys.to_string());
                (command.clone(), Value::String(keys))
            })
            .collect();
        let values = [
            (LANGUAGE, self.language.clone().map(Value::String)),
            (THEME, self.theme.clone().map(Value::String)),
            (SCALE, self.scale.map(|scale| Value::Integer(scale.into()))),
            (
                SHORTCUTS,
                (!shortcuts.is_empty()).then_some(Value::Table(shortcuts)),
            ),
        ];
        for (name, value) in values {
            match value {
                Some(value) => table.insert(name.to_owned(), value),
                None => table.remove(name),
            };
        }
    }
}

struct Reader<'a> {
    table: &'a Table,
    problems: &'a mut Vec<SettingsProblem>,
}

impl Reader<'_> {
    /// The value called `name`, or a problem when `convert` cannot use it.
    fn value<T>(
        &mut self,
        name: &'static str,
        convert: impl FnOnce(&Value) -> Option<T>,
    ) -> Option<T> {
        let value = convert(self.table.get(name)?);
        if value.is_none() {
            self.problems.push(SettingsProblem::WrongValue { name });
        }
        value
    }

    /// Every shortcut that can be used, and one problem for those that cannot.
    fn shortcuts(&mut self) -> BTreeMap<String, Option<Shortcut>> {
        let Some(entries) = self.value(SHORTCUTS, |value| value.as_table().cloned()) else {
            return BTreeMap::new();
        };
        let count = entries.len();
        let shortcuts: BTreeMap<_, _> = entries
            .into_iter()
            .filter_map(|(command, keys)| Some((command, shortcut(&keys).ok()?)))
            .collect();
        if shortcuts.len() < count {
            let name = SHORTCUTS;
            self.problems.push(SettingsProblem::WrongValue { name });
        }
        shortcuts
    }
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn shortcut(value: &Value) -> Result<Option<Shortcut>, ShortcutError> {
    match value.as_str().ok_or(ShortcutError::UnknownKey)? {
        NO_SHORTCUT => Ok(None),
        keys => keys.parse().map(Some),
    }
}
