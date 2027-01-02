// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Comparing what the code writes with the published specifications in `docs/spec`.

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::Value;

use crate::contract::Violation;

/// With this environment variable, a check writes the published file instead of comparing it.
pub(crate) const UPDATE: &str = "SPWK_UPDATE_SPEC";

const LICENCE: &str = "SPDX-License-Identifier: MIT OR Apache-2.0. \
    SPDX-FileCopyrightText: The Spurwerk contributors";

/// The published schemas and examples of one format.
#[derive(Clone, Debug)]
pub struct Specification {
    name: &'static str,
    folder: PathBuf,
}

impl Specification {
    /// The specification in the folder `name` of `docs/spec`.
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        let specifications = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec");
        Self {
            name,
            folder: specifications.join(name),
        }
    }

    /// The JSON Schema of `T`, which is published in `file`, such as `schemas/track-1.json`.
    #[must_use]
    pub fn schema<T: JsonSchema>(&self, file: &str) -> Value {
        let generator = SchemaSettings::draft2020_12().into_generator();
        let mut schema = generator.into_root_schema_for::<T>();
        let file = file.trim_start_matches("schemas/");
        let id = format!("https://spurwerk.org/schemas/{}/{file}", self.name);
        schema.insert("$id".to_owned(), id.into());
        schema.insert("$comment".to_owned(), LICENCE.into());
        schema.to_value()
    }

    /// The published `file`, such as `1/examples/empty/project.json`.
    ///
    /// # Errors
    ///
    /// Returns an error if there is none.
    pub fn read(&self, file: &str) -> io::Result<String> {
        fs::read_to_string(self.folder.join(file))
    }

    /// The names of what lies in `folder`, in order, without any if there is no such folder.
    #[must_use]
    pub fn names(&self, folder: &str) -> Vec<String> {
        let entries = fs::read_dir(self.folder.join(folder));
        let entries = entries.into_iter().flatten().filter_map(Result::ok);
        let mut names: Vec<_> = entries
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort_unstable();
        names
    }

    /// Checks that the published `file` holds `value`.
    ///
    /// # Errors
    ///
    /// Returns a violation if it does not, or if it cannot be written.
    pub fn check_json(&self, file: &str, value: &Value) -> Result<(), Violation> {
        self.check(file, &format!("{value:#}\n"))
    }

    /// Checks that the published `file` holds `text`.
    ///
    /// # Errors
    ///
    /// Returns a violation if it does not, or if it cannot be written.
    pub fn check(&self, file: &str, text: &str) -> Result<(), Violation> {
        let path = self.folder.join(file);
        if env::var_os(UPDATE).is_some() {
            return write(&path, text).map_err(|error| Violation {
                rule: "the published file can be written",
                observed: format!("{}: {error}", path.display()),
            });
        }
        if fs::read_to_string(&path).is_ok_and(|published| published == text) {
            return Ok(());
        }
        Err(Violation {
            rule: "a published file is what the code writes",
            observed: format!(
                "{} differs. A version that a release holds stays as it is; before that, run the \
                 test with {UPDATE}=1",
                path.display()
            ),
        })
    }
}

fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}
