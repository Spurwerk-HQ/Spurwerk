// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bringing the settings of an older version up to date.

use spwk_ports_platform::api::ControlSize;
use toml::Table;
use toml::Value;

use crate::problem::SettingsProblem;
use crate::settings;

/// The name of the schema version in the file.
const SCHEMA: &str = "schema";
const FIRST_SCHEMA: usize = 1;

/// Changes the settings of one schema version into those of the next.
pub(crate) type Migration = fn(&mut Table) -> Result<(), MigrationFailed>;

/// An old value has no counterpart in the next schema version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MigrationFailed;

/// The migrations from the first schema version on, in order; each one raises the version by one.
pub(crate) const MIGRATIONS: &[Migration] = &[
    |table| {
        table
            .entry(settings::CONTROL_SIZE)
            .or_insert_with(|| settings::write_size(ControlSize::Automatic));
        Ok(())
    },
    // An absent mode key selects the profile default.
    |_| Ok(()),
];

/// The version of what the settings file holds.
#[must_use]
pub fn schema_version() -> u32 {
    let version = MIGRATIONS.len().saturating_add(FIRST_SCHEMA);
    u32::try_from(version).unwrap_or(u32::MAX)
}

/// Applies the migrations that `table` still needs.
pub(crate) fn migrate(table: &mut Table, migrations: &[Migration]) -> Result<(), SettingsProblem> {
    let schema = match table.get(SCHEMA) {
        Some(Value::Integer(schema)) => usize::try_from(*schema).ok(),
        _ => None,
    };
    let Some(done) = schema.and_then(|schema| schema.checked_sub(FIRST_SCHEMA)) else {
        return Err(SettingsProblem::Damaged { line: 1 });
    };
    let Some(needed) = migrations.get(done..) else {
        return Err(SettingsProblem::Newer);
    };
    for (migration, from) in needed.iter().zip(done.saturating_add(FIRST_SCHEMA)..) {
        if migration(table) == Err(MigrationFailed) {
            return Err(SettingsProblem::Migration { from });
        }
    }
    write_schema(table, migrations);
    Ok(())
}

/// Marks `table` with the version that follows the last migration.
pub(crate) fn write_schema(table: &mut Table, migrations: &[Migration]) {
    let schema = migrations.len().saturating_add(FIRST_SCHEMA);
    let schema = i64::try_from(schema).unwrap_or(i64::MAX);
    table.insert(SCHEMA.to_owned(), Value::Integer(schema));
}
