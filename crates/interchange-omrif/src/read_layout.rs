// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a file says about a layout, in our terms.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedJoint;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::ImportedAs;
use spwk_track::api::Insulation;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use crate::file::Endpoint;
use crate::file::Layout;
use crate::file::MOST_CURVES;
use crate::file::MOST_ENDS;
use crate::file::MOST_ENTRIES;
use crate::file::MOST_ROUTES;
use crate::file::Part;
use crate::file::PartAttributes;
use crate::file::PartKind;
use crate::file::Travel;
use crate::position;
use crate::position::LegWay;
use crate::way;
use crate::way::Sheet;

/// What imported track is called where the format of its file counts.
const TOOL: &str = "OMRIF";
/// Joined ends that lie further apart than this are reported.
const LARGEST_GAP: Length = Length::from_millimetres(1.0);
/// The number of the one layer that the plan gets; the format knows none.
const ONLY_LAYER: usize = 0;

/// An endpoint of the file.
#[derive(Clone, Copy, Debug)]
struct End {
    pose: Pose,
    height: Option<Length>,
}

/// Where an endpoint went, and the section of its track.
#[derive(Clone, Copy, Debug)]
struct Owner {
    end: ImportedEnd,
    pose: Pose,
    section: Option<u64>,
}

/// Reads `layout`, whose places are on `sheet`.
///
/// # Errors
///
/// [`ImportError::TooLarge`] if a list has more than [`MOST_ENTRIES`] or the ways of all its parts
/// have more than `most_curves` curves in all their positions.
pub(crate) fn read(
    layout: &Layout,
    sheet: Sheet,
    most_curves: usize,
) -> Result<ImportedLayout, ImportError> {
    let lists = [
        layout.connections.len(),
        layout.endpoints.len(),
        layout.parts.len(),
        layout.sections.len(),
    ];
    if lists.into_iter().any(|entries| entries > MOST_ENTRIES) {
        return Err(ImportError::TooLarge);
    }
    let has_heights = layout
        .endpoints
        .iter()
        .any(|end| end.coord.height().is_some());
    let mut ends = BTreeMap::new();
    for endpoint in &layout.endpoints {
        if let Some(end) = end(endpoint, sheet, has_heights) {
            ends.entry(endpoint.id).or_insert(end);
        }
    }
    let mut read = Reader {
        sheet,
        connected: layout.connections.iter().flatten().copied().collect(),
        ends,
        owners: BTreeMap::new(),
        joined: BTreeSet::new(),
        curves: 0,
        imported: ImportedLayout {
            places: Places::Objects,
            layers: vec![ImportedLayer {
                name: String::new(),
                is_visible: true,
                is_locked: false,
                is_module: false,
                colour: None,
            }],
            problems: vec![LayoutProblem {
                line: None,
                kind: LayoutProblemKind::NoScale,
            }],
            ..ImportedLayout::default()
        },
    };
    for (index, part) in layout.parts.iter().enumerate() {
        read.part(index + 1, part);
        if read.curves > most_curves {
            return Err(ImportError::TooLarge);
        }
    }
    for connection in &layout.connections {
        read.joint(*connection);
    }
    let one_way = layout.parts.iter().flat_map(|part| &part.routes);
    let one_way = one_way.filter(|route| route.direction_of_travel != Travel::Both);
    let controls = layout.sections.len() + one_way.count();
    if controls > 0 {
        read.imported.left_out.insert(LeftOut::Controls, controls);
    }
    Ok(read.imported)
}

/// The endpoint; without a height it lies at 0 as soon as another one has a height, and one that
/// makes no sense is left out.
fn end(endpoint: &Endpoint, sheet: Sheet, has_heights: bool) -> Option<End> {
    let place = sheet.place(endpoint.coord.flat())?;
    let height = if has_heights {
        let height = endpoint.coord.height().unwrap_or(0.0);
        sheet.height(height)
    } else {
        None
    };
    Some(End {
        pose: Pose::new(place, way::direction(endpoint.direction)?),
        height,
    })
}

struct Reader {
    sheet: Sheet,
    /// The endpoints that some connection names.
    connected: BTreeSet<u64>,
    ends: BTreeMap<u64, End>,
    owners: BTreeMap<u64, Owner>,
    joined: BTreeSet<ImportedEnd>,
    /// The curves of all ways so far, each counted in every position.
    curves: usize,
    imported: ImportedLayout,
}

impl Reader {
    fn report(&mut self, line: usize, kind: LayoutProblemKind) {
        let line = Some(line);
        self.imported.problems.push(LayoutProblem { line, kind });
    }

    fn part(&mut self, line: usize, part: &Part) {
        if part.endpoint_ids.len() > MOST_ENDS
            || part.routes.len().max(part.switchpoints.len()) > MOST_ROUTES
        {
            return self.report(line, LayoutProblemKind::Damaged);
        }
        let ids = self.joinable(part);
        let ends = ids.iter().map(|id| self.ends.get(id).copied());
        let ends: Option<Vec<End>> = ends.collect();
        let is_once = ids.iter().collect::<BTreeSet<_>>().len() == ids.len();
        let is_free = !ids.iter().any(|id| self.owners.contains_key(id));
        let Some(ends) = ends.filter(|_| is_once && is_free) else {
            return self.report(line, LayoutProblemKind::Damaged);
        };
        let poses: Vec<_> = ends.iter().map(|end| end.pose).collect();
        let ways = self.ways(part, &poses);
        if ways.is_none() && !part.routes.iter().all(|route| route.segments.is_empty()) {
            self.report(line, LayoutProblemKind::BrokenWays);
        }
        let piece = self.imported.pieces.len();
        for (end, (id, pose)) in ids.into_iter().zip(&poses).enumerate() {
            let mut routes = part.routes.iter();
            let route = routes.find(|route| route.from == id || route.to == id);
            let owner = Owner {
                end: ImportedEnd { piece, end },
                pose: *pose,
                section: route.and_then(|route| route.section),
            };
            self.owners.insert(id, owner);
        }
        let heights = ends.iter().enumerate();
        let heights = heights.filter_map(|(index, end)| Some((index, end.height?)));
        self.imported.pieces.push(ImportedPiece {
            line,
            label: label(&part.attributes),
            suggestion: None,
            scale: None,
            shape: ways.map_or(ImportedShape::Ends(poses), ImportedShape::Ways),
            layer: ONLY_LAYER,
            heights: heights.collect(),
            bed: bed(&part.attributes),
        });
    }

    /// The endpoints of `part` that track can join. The format also numbers the end of the track
    /// in a buffer stop.
    fn joinable(&self, part: &Part) -> Vec<u64> {
        let ids = &part.endpoint_ids;
        let (PartKind::Buffer, [one, other], [route]) =
            (part.attributes.kind, ids.as_slice(), part.routes.as_slice())
        else {
            return ids.clone();
        };
        match [one, other].map(|id| self.connected.contains(id)) {
            [true, true] => ids.clone(),
            [true, false] => vec![*one],
            [false, true] => vec![*other],
            [false, false] => vec![route.from],
        }
    }

    /// The ways through `part`, whose endpoints lie at `ends`; `None` if the file does not tell
    /// them, they do not fit or a route or all positions have more than [`MOST_CURVES`].
    fn ways(&mut self, part: &Part, ends: &[Pose]) -> Option<TrackGeometry> {
        let place = |id: u64| {
            let end = part.endpoint_ids.contains(&id).then(|| self.ends.get(&id));
            end.flatten().map(|end| end.pose.position)
        };
        let mut numbers: BTreeMap<[u64; 2], usize> = BTreeMap::new();
        let mut of_ways = Vec::with_capacity(part.routes.len());
        let mut ways = Vec::with_capacity(part.routes.len());
        for route in &part.routes {
            let between = [route.from, route.to];
            if numbers.contains_key(&unordered(between)) {
                continue;
            }
            if route.segments.len() > MOST_CURVES {
                return None;
            }
            let places = [place(route.from)?, place(route.to)?];
            ways.push(way::curves(&route.segments, self.sheet, places)?);
            numbers.insert(unordered(between), of_ways.len());
            of_ways.push(between);
        }
        let legs = part.switchpoints.iter().filter_map(|point| {
            let between = unordered([point.from, point.to]);
            Some(LegWay {
                way: *numbers.get(&between)?,
                from: point.from,
                leg: point.leg,
            })
        });
        let legs: Vec<_> = legs.collect();
        let positions = position::positions(&of_ways, &legs);
        let open = positions.iter().flat_map(|(_, open)| open);
        let curves = open.filter_map(|way| ways.get(*way)).map(Vec::len);
        let curves: usize = curves.sum();
        self.curves += curves;
        if curves > MOST_CURVES {
            return None;
        }
        let positions = positions.into_iter().map(|(name, open)| {
            let open = open.into_iter().filter_map(|way| ways.get(way).cloned());
            (name, open.collect())
        });
        TrackGeometry::new(ends.to_vec(), positions).ok()
    }

    fn joint(&mut self, ids: [u64; 2]) {
        let [one, other] = ids.map(|id| self.owners.get(&id).copied());
        let (Some(one), Some(other)) = (one, other) else {
            let known = one.or(other);
            let line = known.and_then(|owner| self.line_of(owner));
            let kind = LayoutProblemKind::LooseEnd;
            self.imported.problems.push(LayoutProblem { line, kind });
            return;
        };
        let line = self.line_of(one);
        let is_joined = [one.end, other.end]
            .iter()
            .any(|end| self.joined.contains(end));
        if one.end == other.end || is_joined {
            let kind = LayoutProblemKind::Damaged;
            self.imported.problems.push(LayoutProblem { line, kind });
            return;
        }
        let gap = one.pose.position.distance(other.pose.position);
        let gap = Length::from_millimetres(gap);
        if gap > LARGEST_GAP {
            let kind = LayoutProblemKind::Gap(gap);
            self.imported.problems.push(LayoutProblem { line, kind });
        }
        // A section is isolated, so also from track that belongs to none.
        let insulation = if one.section == other.section {
            Insulation::None
        } else {
            Insulation::Both
        };
        self.joined.extend([one.end, other.end]);
        self.imported.joints.push(ImportedJoint {
            ends: [one.end, other.end],
            insulation,
        });
    }

    fn line_of(&self, owner: Owner) -> Option<usize> {
        let piece = self.imported.pieces.get(owner.end.piece)?;
        Some(piece.line)
    }
}

const fn unordered([from, to]: [u64; 2]) -> [u64; 2] {
    if from <= to { [from, to] } else { [to, from] }
}

fn label(attributes: &PartAttributes) -> Option<Arc<ImportedAs>> {
    let name = attributes.label.as_deref().map(str::trim);
    let name = name.filter(|name| !name.is_empty())?;
    Some(Arc::new(ImportedAs {
        tool: TOOL.to_owned(),
        brand: String::new(),
        number: String::new(),
        name: name.to_owned(),
    }))
}

fn bed(attributes: &PartAttributes) -> TrackBed {
    TrackBed {
        cover: if attributes.hidden {
            Cover::Hidden
        } else {
            Cover::Open
        },
        support: if attributes.bridge {
            Support::Bridge
        } else {
            Support::Ground
        },
        sleepers: Sleepers::default(),
    }
}
