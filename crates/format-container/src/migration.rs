// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bringing a part of an earlier schema version up to date (ADR-0005 rule 2).

use serde_json::Value;

/// The version of every schema at its first publication.
const FIRST_VERSION: u32 = 1;

/// Changes a part of one schema version into one of the next.
pub type Migration = fn(Value) -> Result<Value, MigrationFailed>;

/// What a part holds has no counterpart in the next schema version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MigrationFailed;

/// The migrations of one part from its first schema version on, each of which raises the version by
/// one. So no version can rise without a migration.
#[derive(Clone, Copy, Debug)]
pub struct History(&'static [Migration]);

impl History {
    /// The history with these migrations, the oldest first.
    #[must_use]
    pub const fn new(migrations: &'static [Migration]) -> Self {
        Self(migrations)
    }

    /// The schema version that the program writes.
    #[must_use]
    pub fn version(self) -> u32 {
        let count = u32::try_from(self.0.len()).unwrap_or(u32::MAX);
        FIRST_VERSION.saturating_add(count)
    }

    /// The JSON of the present version from that of `version`, or `None` if it is present or newer.
    pub(crate) fn migrate(
        self,
        version: u32,
        json: &[u8],
    ) -> Option<Result<Vec<u8>, MigrationFailed>> {
        let done = usize::try_from(version.checked_sub(FIRST_VERSION)?).ok()?;
        let needed = self
            .0
            .get(done..)
            .filter(|migrations| !migrations.is_empty())?;
        Some(carry_forward(json, needed))
    }
}

fn carry_forward(json: &[u8], migrations: &[Migration]) -> Result<Vec<u8>, MigrationFailed> {
    let part = serde_json::from_slice(json).or(Err(MigrationFailed))?;
    let part = migrations
        .iter()
        .try_fold(part, |part, migration| migration(part))?;
    serde_json::to_vec(&part).or(Err(MigrationFailed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_STEPS: History = History::new(&[
        |part| Ok(Value::Array(vec![part])),
        |part| {
            let items = part.as_array().ok_or(MigrationFailed)?;
            let is_text = items.first().is_some_and(Value::is_string);
            is_text.then(|| items.len().into()).ok_or(MigrationFailed)
        },
    ]);

    #[test]
    fn every_migration_raises_the_version() {
        assert_eq!(History::new(&[]).version(), 1);
        assert_eq!(TWO_STEPS.version(), 3);
    }

    #[test]
    fn only_the_missing_migrations_run() {
        for (version, json, expected) in [
            (1, r#""a""#, Some(Ok(b"1".to_vec()))),
            (2, r#"["a","b"]"#, Some(Ok(b"2".to_vec()))),
            (1, "1", Some(Err(MigrationFailed))),
            (1, "{", Some(Err(MigrationFailed))),
            (3, "7", None),
            (9, "7", None),
            (0, "7", None),
        ] {
            assert_eq!(
                TWO_STEPS.migrate(version, json.as_bytes()),
                expected,
                "{version} {json}"
            );
        }
    }
}
