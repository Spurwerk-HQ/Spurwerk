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

use crate::error::ThemeProblem;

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
        let invalid = |value: &str| value.trim().is_empty() || value.chars().any(char::is_control);
        if metadata.names.values().any(|name| invalid(name))
            || metadata.version.as_deref().is_some_and(invalid)
            || metadata.base.as_deref().is_some_and(invalid)
        {
            return Err(ThemeProblem::Value(
                "non-blank single-line names, version and base",
            ));
        }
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
}

pub(crate) fn parse(text: &str) -> Result<ThemeDocument, ThemeDocumentError> {
    let mut registry = ThemeRegistry::default();
    registry
        .register::<Spurwerk>()
        .and_then(|()| registry.parse(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use crate::pack::Pack;
    use crate::test_pack::MANIFEST;

    #[test]
    fn refuses_invalid_ids_names_and_fields() {
        for (old, new) in [
            ("schema = 2", "schema = 1"),
            ("id = \"test\"\n", ""),
            ("id = \"test\"", "id = \"../test\""),
            ("id = \"test\"", "id = \"\""),
            ("id = \"test\"", "id = \"..\""),
            ("name = \"Test\"", "name = \"\""),
            ("name = \"Test\"", "name = \"line\\nbreak\""),
            ("mode = ", "names = { de = \" \" }\nmode = "),
            ("mode = ", "script = \"x\"\nmode = "),
        ] {
            let manifest = MANIFEST.replace(old, new);
            assert_ne!(manifest, MANIFEST);
            assert!(Pack::parse(&manifest).is_err(), "{manifest}");
        }
    }
}
