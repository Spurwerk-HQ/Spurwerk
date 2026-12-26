// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The manifest: what the archive holds and who wrote it.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_container::api::Manifest as ContainerManifest;
use spwk_format_container::api::Part;

use crate::attachments::AttachmentValue;

/// The first entry of a Project file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Manifest {
    /// Always `org.spurwerk.project`, and always the first member.
    pub(crate) format: String,
    /// The version of the archive and of this manifest.
    pub(crate) container_version: u32,
    /// The version of the program that wrote the file.
    pub(crate) app_version: String,
    /// The parts, in the order of their entries.
    pub(crate) parts: Vec<Part>,
    /// The files that notes name, in the order of their entries, which follow those of the parts.
    pub(crate) attachments: Vec<AttachmentValue>,
}

impl ContainerManifest for Manifest {
    const FORMAT: &'static str = "org.spurwerk.project";
    const CONTAINER_VERSION: u32 = 1;

    fn parts(&self) -> &[Part] {
        &self.parts
    }

    fn other_entries(&self) -> impl Iterator<Item = String> {
        self.attachments.iter().map(|one| one.name.clone())
    }
}
