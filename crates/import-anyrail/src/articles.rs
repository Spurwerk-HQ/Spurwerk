// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The articles of the track in a plan, each once.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::GeometryOrigin;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_layout_import::api::is_shape_of;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::SkipReason;
use spwk_ports_interchange::api::SkippedEntry;
use spwk_shared_kernel::api::Angle;

use crate::geometry;
use crate::label;
use crate::label::TOOL;
use crate::part;
use crate::part::PartTrack;
use crate::plan::Plan;
use crate::plan::ThingKind;
use crate::scale;
use crate::schema::Name;
use crate::schema::part::PART;
use crate::value::Node;

/// The language tag of names whose language the file does not tell (RFC 5646 §4.1).
const UNDETERMINED: &str = "und";
/// The most libraries that the name of a data set tells.
const NAMED_LIBRARIES: usize = 4;
/// How many digits of its hash tell the data sets of two plans apart.
const HASH_DIGITS: usize = 8;

/// The library and the article number of a part.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Label {
    library: String,
    number: String,
}

impl Label {
    fn of(part: Node<'_>) -> Self {
        let text = |name| label::clean(part.text(name));
        Self {
            library: text(Name::Library),
            number: text(Name::Article),
        }
    }
}

/// The articles of a plan whose file has the hash `version`.
pub(crate) fn articles(node: Node<'_>, version: String) -> ImportedArticles {
    let mut found = BTreeMap::new();
    let mut without_track = BTreeSet::new();
    for thing in Plan::new(node).things {
        match thing.kind {
            ThingKind::Track(part) => add(&mut found, part),
            ThingKind::Drawing(drawn) => {
                let parts = drawn.members.into_iter();
                let parts = parts.filter(|member| member.class() == &PART);
                without_track.extend(parts.map(Label::of));
            }
        }
    }
    let source = ThirdPartySource {
        tool: TOOL.to_owned(),
        collection: collection(found.keys(), &version),
        licence: None,
        version,
    };
    let mut articles = Vec::new();
    let mut skipped = Vec::new();
    for (label, track) in found {
        match track {
            Ok(track) => articles.push(article(label, track, &source)),
            Err(reason) => skipped.push(SkippedEntry {
                name: format!("{} {}", label.library, label.number)
                    .trim()
                    .to_owned(),
                line: None,
                reason,
            }),
        }
    }
    ImportedArticles {
        set: ImportedSet::new(source, articles),
        skipped,
        other_entries: without_track.len(),
    }
}

/// Adds the article of a part, which needs a number. Parts with one label have to agree on its track.
fn add(found: &mut BTreeMap<Label, Result<TrackArticle, SkipReason>>, part: Node<'_>) {
    let label = Label::of(part);
    let track = if label.number.is_empty() {
        Err(SkipReason::Unreadable)
    } else {
        track(part)
    };
    match found.entry(label) {
        Entry::Vacant(place) => {
            place.insert(track);
        }
        Entry::Occupied(mut known) => {
            let is_same = match (known.get(), &track) {
                (Ok(known), Ok(track)) => is_same_track(known, track),
                (Err(known), Err(reason)) => known == reason,
                (Ok(_), Err(_)) | (Err(_), Ok(_)) => false,
            };
            if !is_same {
                *known.get_mut() = Err(SkipReason::OtherShapes);
            }
        }
    }
}

fn is_same_track(one: &TrackArticle, other: &TrackArticle) -> bool {
    one.scale == other.scale
        && one.gauge == other.gauge
        && is_shape_of(&ImportedShape::Ways(one.geometry.clone()), &other.geometry)
        && is_shape_of(&ImportedShape::Ways(other.geometry.clone()), &one.geometry)
}

fn track(part: Node<'_>) -> Result<TrackArticle, SkipReason> {
    if part::is_flexible(part) {
        return Err(SkipReason::Flexible);
    }
    let line = part::first_line(part);
    let scale = line.and_then(|line| scale::scale(line.text(Name::Scale)));
    let gauge = line.and_then(|line| line.number(Name::Gauge));
    let gauge = gauge.filter(|gauge| *gauge > 0.0).map(geometry::length);
    let (scale, gauge) = scale.zip(gauge).ok_or(SkipReason::Scale)?;
    let track = PartTrack::read(part, &BTreeSet::new()).ok_or(SkipReason::Unreadable)?;
    let geometry = track.geometry.as_ref().and_then(at_origin);
    let geometry = geometry.ok_or(SkipReason::Shape)?;
    Ok(TrackArticle {
        scale,
        gauge,
        systems: Vec::new(),
        measures: Measures::of_shape(&geometry),
        geometry,
        geometry_origin: GeometryOrigin::Stated(None),
    })
}

/// The shape with the end that most ways share as its first one, from which the track leads
/// along the x axis.
fn at_origin(shape: &TrackGeometry) -> Option<TrackGeometry> {
    let ways_of = |end| {
        let ways = shape.routes();
        ways.filter(|way| [way.from(), way.to()].contains(&Some(EndpointIndex(end))))
            .count()
    };
    let mut ends = shape.endpoints().to_vec();
    let first = (0..ends.len()).rev().max_by_key(|end| ways_of(*end))?;
    ends.get_mut(..=first)?.rotate_right(1);
    let origin = Pose::new(DVec2::ZERO, Angle::HALF_TURN);
    let placement = Placement::aligning(*ends.first()?, origin);
    let positions = shape.positions().iter().map(|position| {
        let ways = position.routes.iter().map(|way| way.curves().to_vec());
        (position.name.clone(), ways.collect())
    });
    let turned = TrackGeometry::new(ends, positions).ok()?;
    Some(turned.placed(placement))
}

fn article(label: Label, track: TrackArticle, source: &ThirdPartySource) -> Article {
    let Label { library, number } = label;
    Article {
        id: ArticleId::imported(&[TOOL, &library, &number]),
        names: BTreeMap::from([(UNDETERMINED.to_owned(), number.clone())]),
        numbers: vec![ArticleNumber {
            brand: library,
            number,
            status: NumberStatus::Current,
        }],
        origin: Origin::ThirdParty(source.clone()),
        replaced_by: None,
        sources: Vec::new(),
        track,
    }
}

/// The name of the data set. A plan has none of its own, so its libraries and the start of its
/// hash tell it.
fn collection<'a>(labels: impl Iterator<Item = &'a Label>, version: &str) -> String {
    let libraries: BTreeSet<_> = labels.map(|label| label.library.as_str()).collect();
    let libraries = libraries.into_iter().filter(|name| !name.is_empty());
    let libraries: Vec<_> = libraries.take(NAMED_LIBRARIES).collect();
    let hash: String = version.chars().take(HASH_DIGITS).collect();
    if libraries.is_empty() {
        format!("{TOOL} ({hash})")
    } else {
        format!("{} ({hash})", libraries.join(", "))
    }
}
