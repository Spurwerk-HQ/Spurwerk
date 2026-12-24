// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole Project files.

use std::collections::BTreeMap;

use spwk_format_article::api::Invalid;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;

use crate::archive;
use crate::archive::Entry;
use crate::frame;
use crate::frame::FrameError;
use crate::limits;
use crate::manifest;
use crate::manifest::Age;
use crate::manifest::CONTAINER_VERSION;
use crate::manifest::FORMAT;
use crate::manifest::Manifest;
use crate::manifest::Owner;
use crate::manifest::Part;
use crate::migration::History;
use crate::parts;
use crate::parts::ARTICLES;
use crate::parts::CORE;
use crate::parts::HISTORIES;
use crate::parts::Histories;
use crate::parts::PROJECT;

use crate::parts::TRACK;

/// One Project file with what its next version can take over from the last one.
#[derive(Debug)]
pub struct ProjectFile {
    app_version: &'static str,
    histories: Histories,
    /// The parts of the core as they were read or written last.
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
}

/// The JSON of a part, or why it cannot be read.
type Content = Result<Vec<u8>, PartProblem>;

impl ProjectFile {
    /// The file of a new Project, written by the program in `app_version`.
    #[must_use]
    pub const fn new(app_version: &'static str) -> Self {
        Self::with_histories(app_version, HISTORIES)
    }

    const fn with_histories(app_version: &'static str, histories: Histories) -> Self {
        Self {
            app_version,
            histories,
            core: BTreeMap::new(),
            extensions: Vec::new(),
        }
    }

    /// The frame of a part, which is made anew only if its JSON changed.
    fn store(&mut self, name: PartName, json: Vec<u8>) -> Result<(), WriteError> {
        let is_known = self.core.get(&name).is_some_and(|part| part.json == json);
        if !is_known {
            let frame = frame::compress(&json).or(Err(WriteError::Unwritable))?;
            self.core.insert(name, StoredPart { json, frame });
        }
        Ok(())
    }

    /// The part of the core that `part` describes, with the history of its schema.
    fn core_part(&self, part: &Part, age: Age) -> Result<(PartName, History), ReadError> {
        let mut known = CORE.into_iter().zip(self.histories);
        known
            .find(|(name, _)| name.as_str() == part.name)
            .ok_or(match age {
                Age::Newer => ReadError::Newer,
                Age::Known => ReadError::Refused("a part of the core is not known"),
            })
    }

    fn manifest(&self) -> Manifest {
        let core = CORE.iter().zip(self.histories);
        let core = core.map(|(name, history)| Part {
            name: name.as_str().to_owned(),
            schema_version: history.version(),
            owner: Owner::Core,
        });
        let extensions = self
            .extensions
            .iter()
            .map(|extension| extension.part.clone());
        Manifest {
            format: FORMAT.to_owned(),
            container_version: CONTAINER_VERSION,
            app_version: self.app_version.to_owned(),
            parts: core.chain(extensions).collect(),
        }
    }
}

impl Storage for ProjectFile {
    type Scope = Project;

    fn size_limit(&self) -> u64 {
        limits::FILE as u64
    }

    fn read(&mut self, file: &[u8]) -> Result<Opened<Project>, ReadError> {
        let entries = archive::read(file)?;
        let (first, others) = entries.split_first().ok_or(ReadError::NotThisKind)?;
        if first.name != manifest::NAME || !first.is_intact {
            return Err(ReadError::NotThisKind);
        }
        if first.content.len() > limits::MANIFEST {
            return Err(ReadError::TooLarge);
        }
        let (manifest, age) = manifest::read(first.content, self.app_version)?;
        let parts = matched(&manifest, others)?;
        check_sizes(&parts)?;

        let mut read = Self::with_histories(self.app_version, self.histories);
        let mut contents = BTreeMap::new();
        let mut newer = Vec::new();
        for (part, entry) in parts {
            if part.owner == Owner::Core {
                let (name, history) = self.core_part(part, age)?;
                if part.schema_version > history.version() {
                    newer.push(name);
                }
                let content = content(part, entry)?;
                if let Ok(json) = &content {
                    let stored = StoredPart {
                        json: json.clone(),
                        frame: entry.content.to_vec(),
                    };
                    read.core.insert(name, stored);
                }
                contents.insert(name, content.and_then(|json| current(part, json, history)));
            } else {
                read.extensions.push(ExtensionPart {
                    part: part.clone(),
                    frame: entry.content.to_vec(),
                });
            }
        }
        if contents.len() != CORE.len() {
            return Err(ReadError::Refused("a part is missing"));
        }
        let (scope, reports) = assemble(&contents, &newer);
        let is_editable = reports.is_empty() && newer.is_empty() && age == Age::Known;
        *self = read;
        Ok(Opened {
            scope,
            access: if is_editable {
                Access::Editable
            } else {
                Access::ReadOnly(reports)
            },
        })
    }

    fn write(&mut self, project: &Project) -> Result<Vec<u8>, WriteError> {
        let contents = parts::write(project)?;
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
        for (name, json) in CORE.into_iter().zip(contents) {
            self.store(name, json)?;
        }
        let manifest = self.manifest();
        let json = serde_json::to_vec(&manifest).or(Err(WriteError::Unwritable))?;
        let names: Vec<_> = manifest.parts.iter().map(Part::entry_name).collect();
        let core = CORE.iter().filter_map(|name| self.core.get(name));
        let extensions = self.extensions.iter().map(|extension| &extension.frame);
        let frames = core.map(|part| &part.frame).chain(extensions);
        let first = Entry {
            name: manifest::NAME,
            content: &json,
            is_intact: true,
        };
        let others = names.iter().zip(frames).map(|(name, frame)| Entry {
            name,
            content: frame,
            is_intact: true,
        });
        let entries: Vec<_> = [first].into_iter().chain(others).collect();
        archive::write(&entries).ok_or(WriteError::TooLarge)
    }
}

/// The file that holds this manifest and the parts of the core as they are, or `None` if a bound
/// forbids it.
#[cfg(any(test, feature = "fuzzing"))]
#[must_use]
pub fn file_of(manifest: &[u8], parts: [&[u8]; 3]) -> Option<Vec<u8>> {
    let mut contents = vec![(manifest::NAME.to_owned(), manifest.to_vec())];
    for ((name, history), json) in CORE.into_iter().zip(HISTORIES).zip(parts) {
        let part = Part {
            name: name.as_str().to_owned(),
            schema_version: history.version(),
            owner: Owner::Core,
        };
        contents.push((part.entry_name(), frame::compress(json).ok()?));
    }
    let entries: Vec<_> = contents
        .iter()
        .map(|(name, content)| Entry {
            name,
            content,
            is_intact: true,
        })
        .collect();
    archive::write(&entries)
}

/// The parts of the manifest, each with its entry. Neither side may have more than the other.
fn matched<'a, 'b>(
    manifest: &'a Manifest,
    entries: &'a [Entry<'b>],
) -> Result<Vec<(&'a Part, &'a Entry<'b>)>, ReadError> {
    let has_same_names = manifest.parts.len() == entries.len()
        && manifest
            .parts
            .iter()
            .zip(entries)
            .all(|(part, entry)| part.entry_name() == entry.name);
    if !has_same_names {
        return Err(ReadError::Refused("the manifest names other entries"));
    }
    Ok(manifest.parts.iter().zip(entries).collect())
}

/// Checks what the frames declare before any of them is decompressed.
fn check_sizes(parts: &[(&Part, &Entry<'_>)]) -> Result<(), ReadError> {
    let mut sum = 0;
    for (part, entry) in parts.iter().filter(|(_, entry)| entry.is_intact) {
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

/// Puts the Project together from the parts that can be read and names the others.
fn assemble(
    contents: &BTreeMap<PartName, Content>,
    newer: &[PartName],
) -> (Project, Vec<PartReport>) {
    let mut reports = Vec::new();
    let settings = part(contents, newer, &mut reports, PROJECT, parts::read_settings);
    let articles = part(
        contents,
        newer,
        &mut reports,
        ARTICLES,
        parts::read_articles,
    );
    let has_articles = articles.is_some();
    let mut articles = articles.unwrap_or_default();
    let plan = part(contents, newer, &mut reports, TRACK, |json| {
        let plan = parts::read_track(json, &articles)?;
        let is_listed = |id| articles.iter().any(|article| article.id() == id);
        if has_articles && !parts::articles_of(&plan).all(is_listed) {
            return Err(Invalid);
        }
        Ok(plan)
    });
    let plan = plan.unwrap_or_default();
    if !has_articles {
        articles.extend(parts::articles_of(&plan).map(ArticleUse::Lost));
    }
    let settings = settings.unwrap_or_default();
    let project = Project::from_parts(settings, articles, plan).unwrap_or_default();
    (project, reports)
}

fn part<T>(
    contents: &BTreeMap<PartName, Content>,
    newer: &[PartName],
    reports: &mut Vec<PartReport>,
    name: PartName,
    read: impl FnOnce(&[u8]) -> Result<T, Invalid>,
) -> Option<T> {
    let problem = match contents.get(&name) {
        Some(Ok(json)) => match read(json) {
            Ok(part) => return Some(part),
            Err(Invalid) if newer.contains(&name) => PartProblem::Newer,
            Err(Invalid) => PartProblem::Damaged,
        },
        Some(Err(problem)) => *problem,
        None => PartProblem::Damaged,
    };
    reports.push(PartReport {
        part: name,
        problem,
    });
    None
}

#[cfg(test)]
mod tests;
