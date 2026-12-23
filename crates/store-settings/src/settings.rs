// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings and their names in the file.

use toml::Table;
use toml::Value;

use crate::problem::SettingsProblem;

const LANGUAGE: &str = "language";
const THEME: &str = "theme";

/// What the user set; `None` leaves the choice to the program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The BCP 47 tag of the language.
    pub language: Option<String>,
    /// The ID of the theme.
    pub theme: Option<String>,
}

impl Settings {
    /// Reads every setting it knows and adds a problem for each value it cannot use.
    pub(crate) fn read(table: &Table, problems: &mut Vec<SettingsProblem>) -> Self {
        let mut text = |name| match table.get(name) {
            None => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(_) => {
                problems.push(SettingsProblem::WrongValue { name });
                None
            }
        };
        Self {
            language: text(LANGUAGE),
            theme: text(THEME),
        }
    }

    /// Puts every setting into `table` and leaves entries it does not know as they are.
    pub(crate) fn write(&self, table: &mut Table) {
        for (name, value) in [(LANGUAGE, &self.language), (THEME, &self.theme)] {
            match value {
                Some(value) => table.insert(name.to_owned(), Value::String(value.clone())),
                None => table.remove(name),
            };
        }
    }
}
