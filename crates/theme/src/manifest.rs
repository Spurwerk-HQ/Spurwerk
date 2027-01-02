// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Profile metadata and the versioned Spurwerk namespace.

use std::collections::BTreeMap;

use flieder_design::ThemeDocument;
use flieder_design::ThemeDocumentError;
use flieder_design::ThemeExtension;
use flieder_design::ThemeFile;
use flieder_design::ThemeRegistry;
use flieder_design::theme_document::Table;
use serde::Deserialize;
use spwk_ports_storage::api::is_portable;
use spwk_shared_kernel::api::is_blank;
use spwk_shared_kernel::api::is_plain_line;

use crate::error::ThemeProblem;
use crate::limit::MAX_NAME_CHARS;
use crate::limit::MAX_TEXT_CHARS;

/// The single profile document in a theme pack.
pub const MANIFEST_NAME: &str = "profile.theme.toml";

/// The portable document schema.
pub const SCHEMA: u32 = 2;

/// What a portable profile says about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// Portable document schema.
    pub schema: u32,
    /// The stable Flieder ID.
    pub id: String,
    /// Product version, defaulting to "1".
    pub version: String,
    /// The name shared with every consumer.
    pub name: String,
    /// Optional localised names by language tag.
    pub names: BTreeMap<String, String>,
    /// ID of the profile that supplies missing tokens.
    pub base: Option<String>,
    /// The purpose of the profile default.
    pub mode: Mode,
    /// Who made the theme.
    pub author: String,
    /// The licence as an SPDX expression.
    pub licence: String,
}

/// What the profile default is made for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Light surfaces.
    Light,
    /// Dark surfaces.
    #[default]
    Dark,
    /// Text with a contrast of at least 7:1.
    HighContrast,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Metadata {
    version: Option<String>,
    names: BTreeMap<String, String>,
    base: Option<String>,
    mode: Mode,
    author: String,
    licence: String,
}

pub(crate) struct Spurwerk(Manifest);

impl ThemeExtension for Spurwerk {
    const NAMESPACE: &'static str = "org.spurwerk.spurwerk";
    const VERSION: u32 = 1;
    type Error = ThemeProblem;

    fn validate(theme: &ThemeFile, data: &Table) -> Result<Self, Self::Error> {
        // Token types and links need the original spans for the authoring report.
        if data.get("tokens").is_some_and(|tokens| !tokens.is_table()) {
            return Err(ThemeProblem::Value("a table of token groups"));
        }
        let fields: Table = data
            .iter()
            .filter(|(key, _)| *key != "tokens")
            .map(|(key, value)| (key.to_owned(), value.clone()))
            .collect();
        let metadata: Metadata = fields
            .try_into()
            .map_err(|error: toml::de::Error| ThemeProblem::Syntax(error.message().to_owned()))?;
        Ok(Self(Manifest::new(theme, metadata)))
    }
}

impl Manifest {
    fn new(theme: &ThemeFile, metadata: Metadata) -> Self {
        Self {
            schema: SCHEMA,
            id: theme.id().to_owned(),
            name: theme.name().to_owned(),
            version: metadata.version.unwrap_or_else(|| "1".to_owned()),
            names: metadata.names,
            base: metadata.base,
            mode: metadata.mode,
            author: metadata.author,
            licence: metadata.licence,
        }
    }

    pub(crate) fn of(document: &ThemeDocument) -> Self {
        document.extension::<Spurwerk>().map_or_else(
            || Self::new(document.theme(), Metadata::default()),
            |profile| profile.0.clone(),
        )
    }

    /// Checks what the program shows of the profile and what names its folder.
    pub(crate) fn check(&self) -> Result<(), ThemeProblem> {
        let expected = if !is_id(&self.id) || !self.base.as_deref().is_none_or(is_id) {
            "an ID of at most 64 characters that every platform allows as the name of a folder"
        } else if !is_shown(&self.name)
            || !self
                .names
                .iter()
                .all(|(tag, name)| is_shown(tag) && is_shown(name))
        {
            "names of 1 to 64 characters in one line"
        } else if !is_shown(&self.version) {
            "a version of 1 to 64 characters in one line"
        } else if ![&self.author, &self.licence]
            .into_iter()
            .all(|text| is_plain_line(text, MAX_TEXT_CHARS))
        {
            "an author and a licence of at most 256 characters in one line"
        } else {
            return Ok(());
        };
        Err(ThemeProblem::Value(expected))
    }
}

/// Whether `name` shows something and can be shown as it is.
fn is_shown(name: &str) -> bool {
    !is_blank(name) && is_plain_line(name, MAX_NAME_CHARS)
}

fn is_id(id: &str) -> bool {
    is_plain_line(id, MAX_NAME_CHARS) && is_portable(id)
}

pub(crate) fn parse(text: &str) -> Result<ThemeDocument, ThemeDocumentError> {
    let mut registry = ThemeRegistry::default();
    registry
        .register::<Spurwerk>()
        .and_then(|()| registry.parse(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limit::MAX_FILE_BYTES;
    use crate::pack::Pack;
    use crate::test_pack::MANIFEST;

    /// A manifest that also sets `field` in the namespace of Spurwerk.
    fn with(field: &str, value: &str) -> String {
        MANIFEST.replace("mode = ", &format!("{field} = \"{value}\"\nmode = "))
    }

    #[test]
    fn refuses_invalid_ids_names_and_fields() {
        let long = format!("name = \"{}\"", "x".repeat(MAX_NAME_CHARS + 1));
        for (old, new) in [
            ("schema = 2", "schema = 1"),
            ("id = \"test\"\n", ""),
            ("id = \"test\"", "id = \"../test\""),
            ("id = \"test\"", "id = \"\""),
            ("id = \"test\"", "id = \"..\""),
            ("name = \"Test\"", "name = \"\""),
            ("name = \"Test\"", &long),
            ("name = \"Test\"", "name = \"line\\nbreak\""),
            ("name = \"Test\"", "name = \"Te\\u202est\""),
            ("mode = ", "names = { de = \" \" }\nmode = "),
            ("mode = ", "names = { de = \"Te\\u202est\" }\nmode = "),
            ("mode = ", "names = { \"de\\u202e\" = \"Test\" }\nmode = "),
            ("mode = ", "version = \"1\\n\"\nmode = "),
            ("mode = ", "author = \"\\u2066Someone\"\nmode = "),
            ("mode = ", "licence = \"\\u0000\"\nmode = "),
            ("mode = ", "script = \"x\"\nmode = "),
        ] {
            let manifest = MANIFEST.replace(old, new);
            assert_ne!(manifest, MANIFEST, "{old}");
            assert!(Pack::parse(&manifest).is_err(), "{manifest}");
        }
    }

    #[test]
    fn every_text_has_a_largest_length() {
        for (field, largest) in [
            ("version", MAX_NAME_CHARS),
            ("author", MAX_TEXT_CHARS),
            ("licence", MAX_TEXT_CHARS),
            ("base", MAX_NAME_CHARS),
        ] {
            let text = |length: usize| with(field, &"x".repeat(length));
            assert!(Pack::parse(&text(largest)).is_ok(), "{field}");
            assert!(Pack::parse(&text(largest + 1)).is_err(), "{field}");
        }
    }

    #[test]
    fn an_id_names_a_folder_on_every_platform() {
        for id in ["con", "aux", "nul", "com1", "lpt9"] {
            let manifest = MANIFEST.replace("id = \"test\"", &format!("id = \"{id}\""));
            assert!(Pack::parse(&manifest).is_err(), "{id}");
        }
    }

    #[test]
    fn a_base_is_named_by_its_id() {
        for base in ["", "../dark", "con"] {
            assert!(Pack::parse(&with("base", base)).is_err(), "{base}");
        }
    }

    #[test]
    fn a_message_quotes_a_name_with_escapes_and_cut() {
        let long = "x".repeat(MAX_FILE_BYTES / 2);
        for name in ["\\u001b[2J\\u202e", &long] {
            let error = Pack::parse(&format!("\"{name}\" = 1\n{MANIFEST}")).unwrap_err();
            let error = error.to_string();
            assert!(
                is_plain_line(&error, 2 * MAX_TEXT_CHARS),
                "{}",
                error.escape_debug()
            );
        }
    }
}
