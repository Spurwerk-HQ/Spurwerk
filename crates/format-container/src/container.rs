// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole containers: the parts of a file and what its next version can take over from it.

use std::collections::BTreeMap;

use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::WriteError;

use crate::archive;
use crate::archive::Entry;
use crate::frame;
use crate::frame::FrameError;
use crate::limits;
use crate::manifest;
use crate::manifest::Age;
use crate::manifest::Manifest;
use crate::manifest::Owner;
use crate::manifest::Part;
use crate::migration::History;
use crate::part_contents::Content;
use crate::part_contents::PartContents;

/// A part of the core as its format defines it.
#[derive(Clone, Copy, Debug)]
pub struct PartKind {
    /// The name in the manifest.
    pub name: PartName,
    /// How the part came to its present schema version.
    pub history: History,
}

/// The parts of one file as they were read or written last.
#[derive(Debug)]
pub struct Container {
    app_version: &'static str,
    /// The parts of the core in the order of the file.
    kinds: Vec<PartKind>,
    core: BTreeMap<PartName, StoredPart>,
    /// The parts of extensions, which stay as they are.
    extensions: Vec<ExtensionPart>,
}

/// The JSON of a part and its frame.
#[derive(Debug)]
struct StoredPart {
    json: Vec<u8>,
    frame: Vec<u8>,
}

#[derive(Debug)]
struct ExtensionPart {
    part: Part,
    frame: Vec<u8>,
    /// The CRC-32 from the archive, which shows damage in the frame also after a save.
    checksum: u32,
}

/// What a file holds.
#[derive(Debug)]
pub struct OpenedContainer<'a, M> {
    /// The parts for the next version of the file.
    pub container: Container,
    /// The manifest.
    pub manifest: M,
    /// Whether this program knows everything about the file.
    pub age: Age,
    /// The JSON of the parts of the core.
    pub contents: PartContents,
    /// The entries behind the parts, as [`Manifest::other_entries`] names them.
    pub others: Vec<Entry<'a>>,
}

impl<M> OpenedContainer<'_, M> {
    /// Whether the file may be saved over, after `reports` of parts that could not be read.
    #[must_use]
    pub fn access(&self, reports: Vec<PartReport>) -> Access {
        if reports.is_empty() && !self.contents.has_newer() && self.age == Age::Known {
            Access::Editable
        } else {
            Access::ReadOnly(reports)
        }
    }
}

impl Container {
    /// The container of a new file with these parts, written by the program in `app_version`.
    #[must_use]
    pub const fn new(app_version: &'static str, kinds: Vec<PartKind>) -> Self {
        Self {
            app_version,
            kinds,
            core: BTreeMap::new(),
            extensions: Vec::new(),
        }
    }

    /// The version of the program that writes the file.
    #[must_use]
    pub const fn app_version(&self) -> &'static str {
        self.app_version
    }

    /// Reads a file that anyone may have written, in place of the one that this container holds.
    ///
    /// # Errors
    ///
    /// The error says why the file is not opened.
    pub fn open<'a, M: Manifest>(
        &self,
        file: &'a [u8],
    ) -> Result<OpenedContainer<'a, M>, ReadError> {
        let mut entries = archive::read(file)?.into_iter();
        let first = entries.next().ok_or(ReadError::NotThisKind)?;
        if first.name != manifest::NAME || !first.is_intact {
            return Err(ReadError::NotThisKind);
        }
        if first.content.len() > limits::MANIFEST {
            return Err(ReadError::TooLarge);
        }
        let (manifest, age) = manifest::read::<M>(first.content, self.app_version)?;
        let mut entries: Vec<_> = entries.collect();
        check_names(&manifest, &entries)?;
        let others = entries.split_off(manifest.parts().len());
        check_sizes(manifest.parts(), &entries)?;

        let mut container = Self::new(self.app_version, self.kinds.clone());
        let mut contents = PartContents::default();
        for (part, entry) in manifest.parts().iter().zip(&entries) {
            if part.owner == Owner::Core {
                container.take_core(part, entry, age, &mut contents)?;
            } else {
                container.extensions.push(ExtensionPart {
                    part: part.clone(),
                    frame: entry.content.to_vec(),
                    checksum: entry.checksum,
                });
            }
        }
        if contents.count() != container.kinds.len() {
            return Err(ReadError::Refused("a part is missing"));
        }
        Ok(OpenedContainer {
            container,
            manifest,
            age,
            contents,
            others,
        })
    }

    fn take_core(
        &mut self,
        part: &Part,
        entry: &Entry<'_>,
        age: Age,
        contents: &mut PartContents,
    ) -> Result<(), ReadError> {
        let mut kinds = self.kinds.iter();
        let kind = kinds.find(|kind| kind.name.as_str() == part.name);
        let PartKind { name, history } = *kind.ok_or(match age {
            Age::Newer => ReadError::Newer,
            Age::Known => ReadError::Refused("a part of the core is not known"),
        })?;
        if part.schema_version > history.version() {
            contents.mark_newer(name);
        }
        let content = content(part, entry)?;
        if let Ok(json) = &content {
            let stored = StoredPart {
                json: json.clone(),
                frame: entry.content.to_vec(),
            };
            self.core.insert(name, stored);
        }
        contents.insert(name, content.and_then(|json| current(part, json, history)));
        Ok(())
    }

    /// Takes over the JSON of every part of the core, in the order of the file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file would break a limit or a part cannot be compressed.
    pub fn store(&mut self, contents: Vec<Vec<u8>>) -> Result<(), WriteError> {
        let mut size = 0;
        for json in &contents {
            size += json.len();
            if json.len() > limits::PART {
                return Err(WriteError::TooLarge);
            }
        }
        for extension in &self.extensions {
            size += frame::declared_size(&extension.frame).unwrap_or_default();
        }
        if size > limits::ALL_PARTS {
            return Err(WriteError::TooLarge);
        }
        for (kind, json) in self.kinds.iter().zip(contents) {
            // The frame of an unchanged part stays as it is.
            let known = self.core.get(&kind.name);
            if known.is_none_or(|part| part.json != json) {
                let frame = frame::compress(&json).or(Err(WriteError::Unwritable))?;
                self.core.insert(kind.name, StoredPart { json, frame });
            }
        }
        Ok(())
    }

    /// The parts as the manifest describes them, in the order of their entries.
    #[must_use]
    pub fn parts(&self) -> Vec<Part> {
        let core = self.kinds.iter().map(Part::from);
        let extensions = self.extensions.iter();
        core.chain(extensions.map(|extension| extension.part.clone()))
            .collect()
    }

    /// The file with `manifest`, the parts and then `others`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file would break a limit or the manifest cannot be written.
    pub fn write(
        &self,
        manifest: &impl Manifest,
        others: &[Entry<'_>],
    ) -> Result<Vec<u8>, WriteError> {
        let json = serde_json::to_vec(manifest).or(Err(WriteError::Unwritable))?;
        let names: Vec<_> = manifest.parts().iter().map(Part::entry_name).collect();
        let core = self.kinds.iter();
        let core = core.filter_map(|kind| self.core.get(&kind.name));
        let (core_names, extension_names) =
            names.split_at_checked(self.kinds.len()).unwrap_or_default();
        let core = core_names.iter().zip(core);
        let extensions = extension_names.iter().zip(&self.extensions);
        let mut entries = vec![Entry::new(manifest::NAME, &json)];
        entries.extend(core.map(|(name, part)| Entry::new(name, &part.frame)));
        entries
            .extend(extensions.map(|(name, part)| Entry::stored(name, &part.frame, part.checksum)));
        entries.extend_from_slice(others);
        archive::write(&entries).ok_or(WriteError::TooLarge)
    }
}

impl From<&PartKind> for Part {
    fn from(kind: &PartKind) -> Self {
        Self {
            name: kind.name.as_str().to_owned(),
            schema_version: kind.history.version(),
            owner: Owner::Core,
        }
    }
}

/// The file that holds this manifest, the JSON of the parts of the core and `others` as they are, or
/// `None` if a bound forbids it.
#[cfg(any(test, feature = "fuzzing"))]
#[must_use]
pub fn file_of(
    manifest: &[u8],
    parts: &[(PartKind, &[u8])],
    others: &[Entry<'_>],
) -> Option<Vec<u8>> {
    let mut frames = Vec::new();
    for (kind, json) in parts {
        frames.push((Part::from(kind).entry_name(), frame::compress(json).ok()?));
    }
    let mut entries = vec![Entry::new(manifest::NAME, manifest)];
    entries.extend(frames.iter().map(|(name, frame)| Entry::new(name, frame)));
    entries.extend_from_slice(others);
    archive::write(&entries)
}

/// Checks that the manifest names the entries behind it, neither fewer nor more.
fn check_names(manifest: &impl Manifest, entries: &[Entry<'_>]) -> Result<(), ReadError> {
    let mut named: Vec<_> = manifest.parts().iter().map(Part::entry_name).collect();
    named.extend(manifest.other_entries());
    if named.iter().eq(entries.iter().map(|entry| entry.name)) {
        Ok(())
    } else {
        Err(ReadError::Refused("the manifest names other entries"))
    }
}

/// Checks what the frames declare before any of them is decompressed.
fn check_sizes(parts: &[Part], entries: &[Entry<'_>]) -> Result<(), ReadError> {
    let mut sum = 0;
    let parts = parts.iter().zip(entries);
    for (part, entry) in parts.filter(|(_, entry)| entry.is_intact) {
        match frame::declared_size(entry.content) {
            Ok(size) => sum += size,
            Err(FrameError::TooLarge) => return Err(ReadError::TooLarge),
            // The part of an extension stays as it is, even if it is damaged.
            Err(_) if part.owner != Owner::Core => {}
            Err(_) => return Err(ReadError::Refused("a part breaks the profile of its frame")),
        }
    }
    if sum > limits::ALL_PARTS {
        return Err(ReadError::TooLarge);
    }
    Ok(())
}

/// The JSON of `part` in the schema version that the program writes, or as it is if that is newer.
fn current(part: &Part, json: Vec<u8>, history: History) -> Content {
    match history.migrate(part.schema_version, &json) {
        Some(migrated) => migrated.or(Err(PartProblem::NotMigrated)),
        None => Ok(json),
    }
}

fn content(part: &Part, entry: &Entry<'_>) -> Result<Content, ReadError> {
    if part.schema_version == 0 {
        return Err(ReadError::Refused("a part has no version"));
    }
    if !entry.is_intact {
        return Ok(Err(PartProblem::Damaged));
    }
    match frame::decompress(entry.content) {
        Ok(json) => Ok(Ok(json)),
        Err(FrameError::Damaged) => Ok(Err(PartProblem::Damaged)),
        Err(FrameError::TooLarge) => Err(ReadError::TooLarge),
        Err(FrameError::Profile) => {
            Err(ReadError::Refused("a part breaks the profile of its frame"))
        }
    }
}

#[cfg(test)]
mod tests;
