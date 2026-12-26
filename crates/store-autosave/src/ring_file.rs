// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file that says to which Project a ring belongs.

use std::cmp::Ordering;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_shared_kernel::api::check_toml_depth;
use toml::Table;
use toml::Value;

const SCHEMA: &str = "schema";
const NAME: &str = "name";
const FILE: &str = "file";
const SETTLED: &str = "settled";
/// The version of the format that this program writes and reads.
const CURRENT_SCHEMA: i64 = 1;
/// Many times what a name and a path need.
pub(crate) const SIZE_LIMIT: u64 = 64 * 1024;

/// What a ring knows about its Project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RingFile {
    pub(crate) name: String,
    /// The file of the Project; `None` for a Project without one, and for a path that is no Unicode,
    /// which TOML cannot hold.
    pub(crate) file: Option<FileLocation>,
    /// The last version whose changes are saved or given up.
    pub(crate) settled: u64,
}

/// Reads and writes the file of a ring.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RingStorage;

impl Storage for RingStorage {
    type Scope = RingFile;

    fn size_limit(&self) -> u64 {
        SIZE_LIMIT
    }

    fn read(&mut self, file: &[u8]) -> Result<Opened<RingFile>, ReadError> {
        if file.len() as u64 > SIZE_LIMIT {
            return Err(ReadError::TooLarge);
        }
        // A number that lost its last digits still is one; only the end of its line tells.
        if !file.ends_with(b"\n") {
            return Err(ReadError::NotThisKind);
        }
        check_toml_depth(file).or(Err(ReadError::NotThisKind))?;
        let table: Table = toml::from_slice(file).or(Err(ReadError::NotThisKind))?;
        let schema = table.get(SCHEMA).and_then(Value::as_integer);
        match schema.ok_or(ReadError::NotThisKind)?.cmp(&CURRENT_SCHEMA) {
            Ordering::Greater => return Err(ReadError::Newer),
            Ordering::Less => return Err(ReadError::NotThisKind),
            Ordering::Equal => {}
        }
        Ok(Opened {
            scope: of_table(&table).ok_or(ReadError::Refused("a value is missing or wrong"))?,
            access: Access::Editable,
        })
    }

    fn write(&mut self, scope: &RingFile) -> Result<Vec<u8>, WriteError> {
        let file = scope.file.as_ref();
        let file = file.and_then(|file| file.as_path().to_str());
        let settled = i64::try_from(scope.settled).or(Err(WriteError::Unwritable))?;
        let mut table = Table::new();
        table.insert(SCHEMA.to_owned(), Value::Integer(CURRENT_SCHEMA));
        table.insert(NAME.to_owned(), Value::String(scope.name.clone()));
        table.insert(SETTLED.to_owned(), Value::Integer(settled));
        if let Some(file) = file {
            table.insert(FILE.to_owned(), Value::String(file.to_owned()));
        }
        let text = table.to_string();
        if text.len() as u64 > SIZE_LIMIT {
            return Err(WriteError::TooLarge);
        }
        Ok(text.into_bytes())
    }
}

fn of_table(table: &Table) -> Option<RingFile> {
    let file = match table.get(FILE) {
        Some(file) => Some(FileLocation::new(PathBuf::from(file.as_str()?))),
        None => None,
    };
    Some(RingFile {
        name: table.get(NAME)?.as_str()?.to_owned(),
        file,
        settled: u64::try_from(table.get(SETTLED)?.as_integer()?).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::MAX_TOML_DEPTH;
    use spwk_testkit::api::check_storage;

    use super::*;

    #[test]
    fn it_keeps_the_rules_of_the_port() {
        let ring = |file: Option<&str>| RingFile {
            name: "Hafen \"alt\"".to_owned(),
            file: file.map(|file| FileLocation::new(PathBuf::from(file))),
            settled: 7,
        };
        let scopes = [None, Some("C:\\Layouts\\Hafen \"alt\".spwk")].map(ring);
        assert_eq!(check_storage(|| RingStorage, &scopes), Ok(()));
    }

    #[test]
    fn another_schema_or_a_damaged_file_is_not_read() {
        let refused = ReadError::Refused("a value is missing or wrong");
        // The parser limits each key by itself, but not both together.
        let key = "a.".repeat(MAX_TOML_DEPTH - 1);
        let deep = format!("schema = 1\nname = \"\"\nsettled = 0\n{key}a = {{ {key}a = 1 }}\n");
        for (content, problem) in [
            ("schema = 2\nname = \"\"\nsettled = 0\n", ReadError::Newer),
            ("schema = 1\nname = \"\"\nsettled = -1\n", refused.clone()),
            ("schema = 1\nname = 3\nsettled = 0\n", refused.clone()),
            ("schema = 1\nname = \"\"\nsettled = 0\nfile = 1\n", refused),
            ("schema\n", ReadError::NotThisKind),
            ("", ReadError::NotThisKind),
            (&deep, ReadError::NotThisKind),
        ] {
            let read = RingStorage.read(content.as_bytes());
            assert_eq!(read, Err(problem), "{content}");
        }
        assert_eq!(RingStorage.read(b"\xff\n"), Err(ReadError::NotThisKind));
    }
}
