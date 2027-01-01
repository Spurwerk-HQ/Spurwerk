// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole Project files.

use spwk_format_container::api::Age;
use spwk_format_container::api::Container;
use spwk_format_container::api::Entry;
use spwk_format_container::api::Manifest as ContainerManifest;
use spwk_format_container::api::PartKind;
use spwk_ports_storage::api::MAX_ARCHIVE_BYTES;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::Project;

use crate::assembly::Attachments;
use crate::assembly::assemble;
use crate::attachments::AttachmentValue;
use crate::manifest::Manifest;
use crate::parts;
use crate::parts::CORE;
use crate::parts::HISTORIES;
use crate::parts::Histories;

/// One Project file with what its next version can take over from the last one.
#[derive(Debug)]
pub struct ProjectFile(Container);

impl ProjectFile {
    /// The file of a new Project, written by the program in `app_version`.
    #[must_use]
    pub fn new(app_version: &'static str) -> Self {
        Self::with_histories(app_version, HISTORIES)
    }

    fn with_histories(app_version: &'static str, histories: Histories) -> Self {
        Self(Container::new(app_version, kinds(histories).into()))
    }

    fn manifest(&self, project: &Project) -> Manifest {
        Manifest {
            format: Manifest::FORMAT.to_owned(),
            container_version: Manifest::CONTAINER_VERSION,
            app_version: self.0.app_version().to_owned(),
            parts: self.0.parts(),
            attachments: project
                .used_attachments()
                .map(AttachmentValue::from)
                .collect(),
        }
    }
}

/// The parts of the core with their histories, in the order of the file.
fn kinds(histories: Histories) -> [PartKind; CORE.len()] {
    let [settings, articles, track] = CORE;
    let [of_settings, of_articles, of_track] = histories;
    [
        (settings, of_settings),
        (articles, of_articles),
        (track, of_track),
    ]
    .map(|(name, history)| PartKind { name, history })
}

impl Storage for ProjectFile {
    type Scope = Project;

    fn size_limit(&self) -> u64 {
        MAX_ARCHIVE_BYTES as u64
    }

    fn read(&mut self, file: &[u8]) -> Result<Opened<Project>, ReadError> {
        let opened = self.0.open::<Manifest>(file)?;
        let attached = &opened.manifest.attachments;
        if !Project::has_room_for(attached.iter().map(|value| value.size)) {
            return Err(ReadError::TooLarge);
        }
        let attached = attached.iter().zip(&opened.others);
        let attached = attached.map(|(value, entry)| value.read(entry));
        let attachments: Attachments = attached.collect::<Result<_, _>>().map_err(|error| {
            if opened.age == Age::Newer {
                ReadError::Newer
            } else {
                error
            }
        })?;
        let (scope, reports) = assemble(&opened.contents, attachments);
        let access = opened.access(reports);
        self.0 = opened.container;
        Ok(Opened { scope, access })
    }

    fn write(&mut self, project: &Project) -> Result<Vec<u8>, WriteError> {
        self.0.store(parts::write(project)?.into())?;
        let manifest = self.manifest(project);
        let attached = manifest.attachments.iter().zip(project.used_attachments());
        let attached: Vec<_> = attached
            .map(|(value, attachment)| Entry::new(&value.name, attachment.content()))
            .collect();
        self.0.write(&manifest, &attached)
    }
}

/// The file that holds this manifest, the parts of the core and the attachments that the manifest
/// names as they are, or `None` if a bound forbids it.
#[cfg(any(test, feature = "fuzzing"))]
#[must_use]
pub fn file_of(manifest: &[u8], parts: [&[u8]; 3], attachments: &[&[u8]]) -> Option<Vec<u8>> {
    let named = serde_json::from_slice::<Manifest>(manifest).ok();
    let named = named.map(|manifest| manifest.attachments);
    let named = named.unwrap_or_default();
    let attached = named.iter().zip(attachments);
    let attached: Vec<_> = attached
        .map(|(value, content)| Entry::new(&value.name, content))
        .collect();
    let parts: Vec<_> = kinds(HISTORIES).into_iter().zip(parts).collect();
    spwk_format_container::api::file_of(manifest, &parts, &attached)
}

#[cfg(test)]
mod tests;
