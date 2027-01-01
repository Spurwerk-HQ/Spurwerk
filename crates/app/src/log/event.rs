// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One event of the log and the line it becomes (04 §6).

use std::error::Error;
use std::time::SystemTime;

use spwk_data_root::api::DataRootError;
use spwk_shared_kernel::api::is_disguising;
use spwk_store_settings::api::SettingsProblem;

use crate::utc_time;

/// An error whose text names no user, host or path, so that the log may hold it.
pub(crate) trait Loggable: Error {}

impl Loggable for DataRootError {}
impl Loggable for SettingsProblem {}

/// How much an event matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    /// Something expected happened.
    Info,
    /// The program goes on without something.
    Warning,
    /// The program cannot do what it was asked to.
    Error,
}

impl Level {
    const fn name(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "WARNING",
            Self::Error => "ERROR",
        }
    }
}

/// Something that happened, told in words of the program's own.
///
/// Messages and names are fixed in the code and values are numbers or [`Loggable`] errors, so that
/// no text of the user can get into the log.
#[derive(Clone, Debug)]
pub(crate) struct Event {
    time: SystemTime,
    level: Level,
    component: &'static str,
    message: &'static str,
    fields: Vec<(&'static str, String)>,
}

impl Event {
    fn new(level: Level, component: &'static str, message: &'static str) -> Self {
        Self {
            time: SystemTime::now(),
            level,
            component,
            message,
            fields: Vec::new(),
        }
    }

    pub(crate) fn info(component: &'static str, message: &'static str) -> Self {
        Self::new(Level::Info, component, message)
    }

    pub(crate) fn warning(component: &'static str, message: &'static str) -> Self {
        Self::new(Level::Warning, component, message)
    }

    pub(crate) fn error(component: &'static str, message: &'static str) -> Self {
        Self::new(Level::Error, component, message)
    }

    /// Adds a word that is fixed in the code.
    pub(crate) fn with_word(self, name: &'static str, word: &'static str) -> Self {
        self.with(name, word.to_owned())
    }

    /// Adds a number.
    pub(crate) fn with_number(self, name: &'static str, number: u64) -> Self {
        self.with(name, number.to_string())
    }

    /// Adds what an error says.
    pub(crate) fn with_cause(self, cause: &impl Loggable) -> Self {
        self.with("cause", cause.to_string())
    }

    fn with(mut self, name: &'static str, value: String) -> Self {
        self.fields.push((name, value));
        self
    }

    /// The line of the log, with its line break.
    pub(crate) fn line(&self) -> String {
        let time = utc_time::rfc_3339(self.time);
        let level = self.level.name();
        let mut line = format!("{time} {level} {}: ", self.component);
        push_escaped(&mut line, self.message);
        for (name, value) in &self.fields {
            line.push(' ');
            line.push_str(name);
            line.push_str("=\"");
            push_escaped(&mut line, value);
            line.push('"');
        }
        line.push('\n');
        line
    }
}

/// Keeps everything out of the line that changes how it is shown.
fn push_escaped(line: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '\n' => line.push_str("\\n"),
            '"' => line.push_str("\\\""),
            '\\' => line.push_str("\\\\"),
            _ if is_disguising(character) => line.extend(character.escape_unicode()),
            _ => line.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_is_one_line_in_the_documented_format() {
        let mut event = Event::warning("settings", "not all\nsettings are used")
            .with_number("count", 2)
            .with("cause", "a \"b\" \\ c\r\n\u{202e}".to_owned());
        event.time = SystemTime::UNIX_EPOCH;
        let expected = concat!(
            "1970-01-01T00:00:00.000Z WARNING settings: not all\\nsettings are used",
            r#" count="2" cause="a \"b\" \\ c\u{d}\n\u{202e}""#,
            "\n"
        );
        assert_eq!(event.line(), expected);
    }
}
