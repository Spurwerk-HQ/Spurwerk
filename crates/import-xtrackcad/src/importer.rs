// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer behind its port.

use std::collections::BTreeMap;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::GeometryOrigin;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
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
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::LONGEST_TEXT;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::is_storable_text;
use spwk_shared_kernel::api::plain_line;
use spwk_shared_kernel::api::shortened;

use crate::entry::Entry;
use crate::parameter_file::MOST_BYTES;
use crate::parameter_file::ParameterFile;
use crate::scales;
use crate::scales::OwnScale;
use crate::shape;

pub(crate) const TOOL: &str = "XTrackCAD";
/// The language tag of names whose language the file does not tell (RFC 5646 §4.1).
const UNDETERMINED: &str = "und";

/// Reads XTrackCAD parameter files.
#[derive(Clone, Copy, Debug, Default)]
pub struct XtrackcadImporter;

impl CatalogueImporter for XtrackcadImporter {
    fn descriptor(&self) -> CatalogueImporterDescriptor {
        const FILES: &[FileType] = &[
            FileType {
                name: MessageId::new("file-type-xtp"),
                extension: "xtp",
                media_type: "text/plain",
            },
            FileType {
                name: MessageId::new("file-type-cus"),
                extension: "cus",
                media_type: "text/plain",
            },
            FileType {
                name: MessageId::new("file-type-xtq"),
                extension: "xtq",
                media_type: "text/plain",
            },
        ];
        CatalogueImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-xtrackcad"),
                name: MessageId::new("import-xtrackcad-name"),
                description: MessageId::new("import-xtrackcad-description"),
                extension_point: ExtensionPoint::Importer,
                origin: Origin::BuiltIn,
            },
            files: FILES,
        }
    }

    fn size_limit(&self) -> u64 {
        MOST_BYTES
    }

    fn read(&self, file: &[u8], _name: &str) -> Result<ImportedArticles, ImportError> {
        let version = ContentHash::of(file).to_string();
        let ParameterFile {
            title,
            entries,
            scales,
            included,
            other_entries,
        } = ParameterFile::read(file)?;
        let title = plain_line(&title);
        let title = shortened(title.trim(), LONGEST_TEXT);
        let source = ThirdPartySource {
            tool: TOOL.to_owned(),
            collection: if title.is_empty() { TOOL } else { title }.to_owned(),
            licence: None,
            version,
        };
        let origin = ArticleOrigin::ThirdParty(source.clone());
        let ids = Ids::of(&entries);
        let mut articles = Vec::new();
        let unread = included.into_iter();
        let unread =
            unread.map(|(line, name)| SkippedEntry::new(&name, Some(line), SkipReason::OtherFile));
        let mut skipped: Vec<_> = unread.collect();
        for entry in &entries {
            match track(entry, &scales) {
                Ok(track) => articles.push(article(entry, ids.id(entry), track, origin.clone())),
                Err(reason) => {
                    let name = entry.title.fields().join(" ");
                    skipped.push(SkippedEntry::new(&name, Some(entry.line), reason));
                }
            }
        }
        skipped.sort_by_key(|entry| entry.line);
        Ok(ImportedArticles {
            set: ImportedSet::new(source, articles),
            skipped,
            other_entries,
        })
    }
}

fn track(entry: &Entry, own: &BTreeMap<String, OwnScale>) -> Result<TrackArticle, SkipReason> {
    if !entry.is_readable {
        return Err(SkipReason::Unreadable);
    }
    let positions = entry.track.paths.iter().map(|path| &*path.name);
    if !entry
        .title
        .fields()
        .into_iter()
        .chain(positions)
        .all(is_storable_text)
    {
        return Err(SkipReason::LongText);
    }
    let own = own.get(&entry.scale);
    let scale = scales::scale(&entry.scale).or(own.map(|own| (own.scale, own.gauge)));
    let (scale, gauge) = scale.ok_or(SkipReason::Scale)?;
    let geometry = shape::geometry(&entry.track).map_err(|_unusable| SkipReason::Shape)?;
    Ok(TrackArticle {
        scale,
        gauge,
        systems: Vec::new(),
        measures: Measures::of_shape(&geometry),
        geometry,
        geometry_origin: GeometryOrigin::Stated(None),
    })
}

fn article(entry: &Entry, id: ArticleId, track: TrackArticle, origin: ArticleOrigin) -> Article {
    let number = (!entry.title.number.is_empty()).then(|| ArticleNumber {
        brand: entry.title.brand.clone(),
        number: entry.title.number.clone(),
        status: NumberStatus::Current,
    });
    let name = if entry.title.description.is_empty() {
        &entry.title.number
    } else {
        &entry.title.description
    };
    Article {
        id,
        numbers: number.into_iter().collect(),
        names: BTreeMap::from([(UNDETERMINED.to_owned(), name.clone())]),
        origin,
        replaced_by: None,
        sources: Vec::new(),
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
            *counts
                .entry((&*entry.title.brand, &*entry.title.number))
                .or_default() += 1;
        }
        Self { counts }
    }

    /// The ID by the maker and the number, or by everything that the entry calls itself if the
    /// file does not tell its articles apart by their numbers.
    fn id(&self, entry: &Entry) -> ArticleId {
        let count = self
            .counts
            .get(&(&*entry.title.brand, &*entry.title.number));
        if !entry.title.number.is_empty() && count == Some(&1) {
            return ArticleId::imported(&[TOOL, &entry.title.brand, &entry.title.number]);
        }
        ArticleId::imported(&[
            TOOL,
            &entry.title.brand,
            &entry.title.number,
            &entry.scale,
            &entry.title.description,
        ])
    }
}
