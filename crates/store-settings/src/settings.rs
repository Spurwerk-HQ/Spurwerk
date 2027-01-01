// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings and their names in the file.

use std::collections::BTreeMap;

use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::ProfileChoice;
use spwk_ports_platform::api::Shortcut;
use spwk_ports_platform::api::ShortcutError;
use spwk_shared_kernel::api::is_plain_line;
use toml::Table;
use toml::Value;

use crate::docking::StoredArrangement;
use crate::docking::StoredPlace;
use crate::full_screen::FULL_SCREEN;
use crate::full_screen::StoredMonitor;
use crate::problem::SettingsProblem;

const LANGUAGE: &str = "language";
const THEME: &str = "theme";
const THEME_MODE: &str = "theme-mode";
pub(crate) const CONTROL_SIZE: &str = "control-size";
const SCALE: &str = "scale";
const SHORTCUTS: &str = "shortcuts";
const WINDOW: &str = "window";
const ARRANGEMENTS: &str = "arrangements";
const FLOATING_NOTICE: &str = "floating-notice";
const XWAYLAND: &str = "xwayland";
/// Stands for a command that no keys start.
const NO_SHORTCUT: &str = "";
/// The longest tag of a language and the longest ID of a theme, in characters.
const MAX_NAME_CHARS: usize = 64;

/// What the user set; `None` leaves the choice to the program.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// The BCP 47 tag of the language.
    pub language: Option<String>,
    /// The ID of the theme.
    pub theme: Option<String>,
    /// The personal profile mode for the fixed theme.
    pub theme_mode: ProfileChoice,
    /// The user's choice before accounting for the current input devices.
    pub control_size: ControlSize,
    /// The size of the user interface in per cent.
    pub scale: Option<u16>,
    /// The shortcuts that differ from the defaults, by command ID; `None` where no keys start the
    /// command.
    pub shortcuts: BTreeMap<String, Option<Shortcut>>,
    /// Where the main window is while it does not fill a monitor.
    pub window: Option<StoredPlace>,
    /// The monitor that the main window fills.
    pub full_screen: Option<StoredMonitor>,
    /// The panels of the workspaces, by the ID of the workspace.
    pub arrangements: BTreeMap<String, StoredArrangement>,
    /// Whether a floating window comes with the notice for screen-reader users.
    pub floating_notice: Option<bool>,
    /// Whether the program runs as an X11 client in a Wayland session.
    pub xwayland: Option<bool>,
}

impl Settings {
    /// Reads every setting it knows and adds a problem for each value it cannot use.
    pub(crate) fn read(table: &Table, problems: &mut Vec<SettingsProblem>) -> Self {
        let mut reader = Reader { table, problems };
        Self {
            language: reader.value(LANGUAGE, name),
            theme: reader.value(THEME, name),
            theme_mode: reader.value(THEME_MODE, read_mode).unwrap_or_default(),
            control_size: reader.value(CONTROL_SIZE, read_size).unwrap_or_default(),
            scale: reader.value(SCALE, |value| u16::try_from(value.as_integer()?).ok()),
            shortcuts: reader.entries(SHORTCUTS, |keys| shortcut(keys).ok()),
            window: reader.value(WINDOW, StoredPlace::read),
            full_screen: reader.value(FULL_SCREEN, StoredMonitor::read),
            arrangements: reader.entries(ARRANGEMENTS, StoredArrangement::read),
            floating_notice: reader.value(FLOATING_NOTICE, Value::as_bool),
            xwayland: reader.value(XWAYLAND, Value::as_bool),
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
        let arrangements = self.arrangements.iter();
        let arrangements: Table = arrangements
            .map(|(workspace, arrangement)| (workspace.clone(), arrangement.write()))
            .collect();
        let unless_empty = |table: Table| (!table.is_empty()).then_some(Value::Table(table));
        let values = [
            (LANGUAGE, self.language.clone().map(Value::String)),
            (THEME, self.theme.clone().map(Value::String)),
            (THEME_MODE, write_mode(self.theme_mode)),
            (CONTROL_SIZE, Some(write_size(self.control_size))),
            (SCALE, self.scale.map(|scale| Value::Integer(scale.into()))),
            (SHORTCUTS, unless_empty(shortcuts)),
            (WINDOW, self.window.map(|place| Value::Table(place.write()))),
            (FULL_SCREEN, self.full_screen.map(StoredMonitor::write)),
            (ARRANGEMENTS, unless_empty(arrangements)),
            (FLOATING_NOTICE, self.floating_notice.map(Value::Boolean)),
            (XWAYLAND, self.xwayland.map(Value::Boolean)),
        ];
        for (name, value) in values {
            match value {
                Some(value) => table.insert(name.to_owned(), value),
                None => table.remove(name),
            };
        }
    }
}

fn read_mode(value: &Value) -> Option<ProfileChoice> {
    match value.as_str()? {
        "dark" => Some(ProfileChoice::Dark),
        "light" => Some(ProfileChoice::Light),
        "dark-contrast" => Some(ProfileChoice::DarkContrast),
        "light-contrast" => Some(ProfileChoice::LightContrast),
        _ => None,
    }
}

fn write_mode(choice: ProfileChoice) -> Option<Value> {
    let name = match choice {
        ProfileChoice::AsProfile => return None,
        ProfileChoice::Dark => "dark",
        ProfileChoice::Light => "light",
        ProfileChoice::DarkContrast => "dark-contrast",
        ProfileChoice::LightContrast => "light-contrast",
    };
    Some(Value::String(name.to_owned()))
}

fn read_size(value: &Value) -> Option<ControlSize> {
    match value.as_str()? {
        "automatic" => Some(ControlSize::Automatic),
        "comfortable" => Some(ControlSize::Comfortable),
        "compact" => Some(ControlSize::Compact),
        "touch" => Some(ControlSize::Touch),
        _ => None,
    }
}

pub(crate) fn write_size(size: ControlSize) -> Value {
    let name = match size {
        ControlSize::Automatic => "automatic",
        ControlSize::Comfortable => "comfortable",
        ControlSize::Compact => "compact",
        ControlSize::Touch => "touch",
    };
    Value::String(name.to_owned())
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

    /// Every entry of the table called `name` that `convert` can use, and one problem for those
    /// that it cannot.
    fn entries<T>(
        &mut self,
        name: &'static str,
        convert: impl Fn(&Value) -> Option<T>,
    ) -> BTreeMap<String, T> {
        let Some(entries) = self.value(name, |value| value.as_table().cloned()) else {
            return BTreeMap::new();
        };
        let count = entries.len();
        let usable: BTreeMap<_, _> = entries
            .into_iter()
            .filter_map(|(key, value)| Some((key, convert(&value)?)))
            .collect();
        if usable.len() < count {
            self.problems.push(SettingsProblem::WrongValue { name });
        }
        usable
    }
}

/// The name of a pack, which a notice shows when there is no such pack.
fn name(value: &Value) -> Option<String> {
    let name = value.as_str()?;
    is_plain_line(name, MAX_NAME_CHARS).then(|| name.to_owned())
}

fn shortcut(value: &Value) -> Result<Option<Shortcut>, ShortcutError> {
    match value.as_str().ok_or(ShortcutError::UnknownKey)? {
        NO_SHORTCUT => Ok(None),
        keys => keys.parse().map(Some),
    }
}
