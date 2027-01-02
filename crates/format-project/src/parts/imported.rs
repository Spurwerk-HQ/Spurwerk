// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the file of another program said about an object.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_article::api::Text;
use spwk_track::api::ImportedAs;

/// What the file of another program says about an object that no article matches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ImportedValue {
    /// The program that wrote the file.
    tool: Text,
    /// The brand, which may be empty.
    brand: Text,
    /// The article number, which may be empty.
    number: Text,
    /// The name, which may be empty.
    name: Text,
}

impl From<ImportedValue> for ImportedAs {
    fn from(own: ImportedValue) -> Self {
        Self {
            tool: own.tool.0,
            brand: own.brand.0,
            number: own.number.0,
            name: own.name.0,
        }
    }
}

impl From<&ImportedAs> for ImportedValue {
    fn from(own: &ImportedAs) -> Self {
        let text = |text: &String| Text::from(text.clone());
        Self {
            tool: text(&own.tool),
            brand: text(&own.brand),
            number: text(&own.number),
            name: text(&own.name),
        }
    }
}
