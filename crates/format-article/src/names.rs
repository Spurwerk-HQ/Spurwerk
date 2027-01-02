// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Names in several languages.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;

use crate::invalid::Invalid;
use crate::values::Text;

/// Names, one per language, in the order of the language tags.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub(crate) struct NamesValue(Vec<NameValue>);

/// A name in one language.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NameValue {
    /// The language tag (BCP 47).
    language: Text,
    /// The name.
    name: Text,
}

impl From<&BTreeMap<String, String>> for NamesValue {
    fn from(names: &BTreeMap<String, String>) -> Self {
        let names = names.iter().map(|(language, name)| NameValue {
            language: language.as_str().into(),
            name: name.as_str().into(),
        });
        Self(names.collect())
    }
}

impl TryFrom<NamesValue> for BTreeMap<String, String> {
    type Error = Invalid;

    fn try_from(value: NamesValue) -> Result<Self, Invalid> {
        let mut names = Self::new();
        for NameValue { language, name } in value.0 {
            if names.insert(language.0, name.0).is_some() {
                return Err(Invalid);
            }
        }
        Ok(names)
    }
}
