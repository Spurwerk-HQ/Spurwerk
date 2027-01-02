// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files that notes name, each as an entry of its own.

use serde::Deserialize;
use serde::Serialize;
use spwk_attachment::api::Attachment;
use spwk_attachment::api::MediaType;
use spwk_format_container::api::Entry;
use spwk_ports_storage::api::ReadError;
use spwk_shared_kernel::api::ContentHash;

/// The folder of the entries.
const FOLDER: &str = "attachments";

/// An attachment as the manifest describes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AttachmentValue {
    /// The name of the entry: `attachments/`, the SHA-256 of the content in lower-case hexadecimal
    /// digits, a point and the extension of the media type.
    pub(crate) name: String,
    /// The media type.
    media_type: String,
    /// The size in bytes.
    pub(crate) size: usize,
}

impl From<&Attachment> for AttachmentValue {
    fn from(attachment: &Attachment) -> Self {
        Self {
            name: entry_name(attachment.hash(), attachment.media_type()),
            media_type: attachment.media_type().name().to_owned(),
            size: attachment.content().len(),
        }
    }
}

impl AttachmentValue {
    /// The hash that the entry is named by, with the attachment in it unless it is damaged.
    pub(crate) fn read(
        &self,
        entry: &Entry<'_>,
    ) -> Result<(ContentHash, Option<Attachment>), ReadError> {
        let media_type = MediaType::from_name(&self.media_type)
            .ok_or(ReadError::Refused("an attachment has another media type"))?;
        let mut segments = self.name.split(['/', '.']);
        let hash = segments
            .nth(1)
            .and_then(ContentHash::parse)
            .filter(|hash| self.name == entry_name(*hash, media_type))
            .ok_or(ReadError::Refused("an attachment has another name"))?;
        if entry.content.len() != self.size {
            return Err(ReadError::Refused("an attachment has another size"));
        }
        if !entry.is_intact {
            return Ok((hash, None));
        }
        let attachment = Attachment::stored(media_type, entry.content.to_vec()).ok();
        Ok((hash, attachment.filter(|one| one.hash() == hash)))
    }
}

fn entry_name(hash: ContentHash, media_type: MediaType) -> String {
    format!("{FOLDER}/{hash}.{}", media_type.extension())
}
