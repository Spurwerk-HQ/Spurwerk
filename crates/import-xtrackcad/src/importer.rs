// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer behind its port.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin as ArticleOrigin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::SkipReason;
use spwk_ports_interchange::api::SkippedEntry;
use spwk_shared_kernel::api::MessageId;

use crate::digest;
use crate::entry::Entry;
use crate::parameter_file::ParameterFile;
use crate::scales;
use crate::shape;

const TOOL: &str = "XTrackCAD";
/// The language tag of names whose language the file does not tell (RFC 5646 §4.1).
const UNDETERMINED: &str = "und";

/// Reads XTrackCAD parameter files.
#[derive(Clone, Copy, Debug, Default)]
pub struct XtrackcadImporter;

impl CatalogueImporter for XtrackcadImporter {
    fn descriptor(&self) -> CatalogueImporterDescriptor {
        CatalogueImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-xtrackcad"),
                name: MessageId::new("import-xtrackcad-name"),
                description: MessageId::new("import-xtrackcad-description"),
                extension_point: ExtensionPoint::Importer,
                origin: Origin::BuiltIn,
            },
            file: FileType {
                name: MessageId::new("file-type-xtp"),
                extension: "xtp",
            },
        }
    }

    fn read(&self, file: &[u8]) -> Result<ImportedArticles, ImportError> {
        let version = digest::hexadecimal(file);
        let ParameterFile {
            title,
            entries,
            other_entries,
        } = ParameterFile::read(file)?;
        let origin = ArticleOrigin::ThirdParty(ThirdPartySource {
            tool: TOOL.to_owned(),
            collection: title.clone(),
            licence: None,
            version,
        });
        let ids = Ids::of(&entries);
        let mut known = BTreeSet::new();
        let mut articles = Vec::new();
        let mut skipped = Vec::new();
        for entry in &entries {
            match track(entry) {
                Ok(track) => {
                    let id = ids.id(entry);
                    // The same entry a second time says nothing new.
                    if known.insert(id) {
                        articles.push(article(entry, id, track, origin.clone()));
                    }
                }
                Err(reason) => skipped.push(SkippedEntry {
                    name: [&*entry.brand, &*entry.description, &*entry.number]
                        .join(" ")
                        .trim()
                        .to_owned(),
                    line: entry.line,
                    reason,
                }),
            }
        }
        Ok(ImportedArticles {
            title,
            articles,
            skipped,
            other_entries,
        })
    }
}

fn track(entry: &Entry) -> Result<TrackArticle, SkipReason> {
    if !entry.is_readable {
        return Err(SkipReason::Unreadable);
    }
    let (scale, gauge) = scales::scale(&entry.scale).ok_or(SkipReason::Scale)?;
    let geometry = shape::geometry(entry).map_err(|_unusable| SkipReason::Shape)?;
    Ok(TrackArticle {
        scale,
        gauge,
        measures: shape::measures(&geometry),
        geometry,
    })
}

fn article(entry: &Entry, id: ArticleId, track: TrackArticle, origin: ArticleOrigin) -> Article {
    let number = (!entry.number.is_empty()).then(|| ArticleNumber {
        brand: entry.brand.clone(),
        number: entry.number.clone(),
        status: NumberStatus::Current,
    });
    let name = if entry.description.is_empty() {
        &entry.number
    } else {
        &entry.description
    };
    Article {
        id,
        numbers: number.into_iter().collect(),
        names: BTreeMap::from([(UNDETERMINED.to_owned(), name.clone())]),
        origin,
        track,
    }
}

/// The IDs of the entries of a file, which are the same on every computer (ADR-0054 rule 3).
struct Ids<'a> {
    /// How often the file gives each number of a maker.
    counts: BTreeMap<(&'a str, &'a str), usize>,
}

impl<'a> Ids<'a> {
    fn of(entries: &'a [Entry]) -> Self {
        let mut counts = BTreeMap::new();
        for entry in entries {
            *counts.entry((&*entry.brand, &*entry.number)).or_default() += 1;
        }
        Self { counts }
    }

    /// The ID by the maker and the number, or by everything that the entry calls itself if the
    /// file does not tell its articles apart by their numbers.
    fn id(&self, entry: &Entry) -> ArticleId {
        let count = self.counts.get(&(&*entry.brand, &*entry.number));
        if !entry.number.is_empty() && count == Some(&1) {
            return ArticleId::imported(&[TOOL, &entry.brand, &entry.number]);
        }
        ArticleId::imported(&[
            TOOL,
            &entry.brand,
            &entry.number,
            &entry.scale,
            &entry.description,
        ])
    }
}
