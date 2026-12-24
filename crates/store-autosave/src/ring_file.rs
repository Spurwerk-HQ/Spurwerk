// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file that says to which Project a ring belongs.

use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;
use toml::Table;
use toml::Value;

const SCHEMA: &str = "schema";
const NAME: &str = "name";
const FILE: &str = "file";
const SETTLED: &str = "settled";
/// The version of the format that this program writes and reads.
const CURRENT_SCHEMA: i64 = 1;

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

impl RingFile {
    /// Reads the file, or `None` where this program does not understand it.
    pub(crate) fn read(content: &[u8]) -> Option<Self> {
        let table: Table = toml::from_slice(content).ok()?;
        if table.get(SCHEMA)?.as_integer() != Some(CURRENT_SCHEMA) {
            return None;
        }
        let file = match table.get(FILE) {
            Some(file) => Some(FileLocation::new(PathBuf::from(file.as_str()?))),
            None => None,
        };
        Some(Self {
            name: table.get(NAME)?.as_str()?.to_owned(),
            file,
            settled: u64::try_from(table.get(SETTLED)?.as_integer()?).ok()?,
        })
    }

    pub(crate) fn write(&self) -> String {
        let file = self.file.as_ref();
        let file = file.and_then(|file| file.as_path().to_str());
        let settled = i64::try_from(self.settled).unwrap_or(i64::MAX);
        let mut table = Table::new();
        table.insert(SCHEMA.to_owned(), Value::Integer(CURRENT_SCHEMA));
        table.insert(NAME.to_owned(), Value::String(self.name.clone()));
        table.insert(SETTLED.to_owned(), Value::Integer(settled));
        if let Some(file) = file {
            table.insert(FILE.to_owned(), Value::String(file.to_owned()));
        }
        table.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_file_returns_as_it_was_written() {
        for file in [None, Some("C:\\Layouts\\Hafen \"alt\".spwk")] {
            let ring = RingFile {
                name: "Hafen \"alt\"".to_owned(),
                file: file.map(|file| FileLocation::new(PathBuf::from(file))),
                settled: 7,
            };
            assert_eq!(RingFile::read(ring.write().as_bytes()), Some(ring));
        }
    }

    #[test]
    fn another_schema_or_a_damaged_file_is_not_read() {
        for content in [
            "schema = 2\nname = \"\"\nsettled = 0\n",
            "schema = 1\nname = \"\"\nsettled = -1\n",
            "schema = 1\nname = 3\nsettled = 0\n",
            "schema = 1\nname = \"\"\nsettled = 0\nfile = 1\n",
            "schema",
            "",
        ] {
            assert_eq!(RingFile::read(content.as_bytes()), None, "{content}");
        }
        assert_eq!(RingFile::read(b"\xff"), None);
    }
}
