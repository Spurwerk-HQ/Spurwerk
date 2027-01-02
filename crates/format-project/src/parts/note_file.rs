// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files that belong to a note, in the part `track`.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Text;
use spwk_format_article::deserialize_tagged;
use spwk_shared_kernel::api::ContentHash;
use spwk_track::api::Alternative;
use spwk_track::api::NoteFile;

/// A file that belongs to a note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FileValue {
    /// The SHA-256 of the attachment in lower-case hexadecimal digits.
    sha256: String,
    /// What the user calls it, at most 200 characters; it may be empty.
    title: Text,
    /// What stands for an image where it cannot be seen. Without it nobody has said yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alternative: Option<AlternativeValue>,
}

/// What stands for an image where it cannot be seen.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum AlternativeValue {
    /// Nothing, because the image says nothing that the text does not.
    Decorative,
    /// A text, which is not blank.
    Text {
        /// The text.
        text: Text,
    },
}

deserialize_tagged! {
    AlternativeValue by kind {
        text: Text,
    }
    Decorative {}
    Text { text }
}

impl From<&NoteFile> for FileValue {
    fn from(file: &NoteFile) -> Self {
        Self {
            sha256: file.content.to_string(),
            title: file.title.as_str().into(),
            alternative: match &file.alternative {
                Alternative::Missing => None,
                Alternative::Decorative => Some(AlternativeValue::Decorative),
                Alternative::Text(text) => Some(AlternativeValue::Text {
                    text: text.as_str().into(),
                }),
            },
        }
    }
}

impl TryFrom<FileValue> for NoteFile {
    type Error = Invalid;

    fn try_from(file: FileValue) -> Result<Self, Invalid> {
        Ok(Self {
            content: ContentHash::parse(&file.sha256).ok_or(Invalid)?,
            title: file.title.0,
            alternative: match file.alternative {
                None => Alternative::Missing,
                Some(AlternativeValue::Decorative) => Alternative::Decorative,
                Some(AlternativeValue::Text { text }) => Alternative::Text(text.0),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_member_is_refused_before_it_is_read() {
        let read = serde_json::from_str::<AlternativeValue>(r#"{"spare":[0,0"#);
        let error = read.expect_err("the JSON is refused").to_string();
        assert!(error.contains("unknown field `spare`"), "{error}");
    }
}
