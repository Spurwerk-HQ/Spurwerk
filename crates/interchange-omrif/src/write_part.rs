// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes one piece of track.

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_geometry::api::Side;
use spwk_geometry::api::crossings;
use spwk_shared_kernel::api::Length;

use crate::file::Crossingpoint;
use crate::file::Drawing;
use crate::file::Part;
use crate::file::PartAttributes;
use crate::file::Route;
use crate::file::Segment;
use crate::file::Stroke;
use crate::file::Switchpoint;
use crate::file::Travel;
use crate::frame;
use crate::frame::Frame;
use crate::legs;
use crate::part_kind;
use crate::part_kind::Known;

/// The ends of a piece and the ways between them.
#[derive(Debug, Default)]
pub(crate) struct Net {
    /// The endpoints of the piece, and behind them a place for each way that ends in it, because
    /// every way of the format leads from an end to an end.
    pub(crate) ends: Vec<Pose>,
    pub(crate) ways: Vec<Way>,
    has_open_way: bool,
}

/// A way between two ends of a part, by their numbers.
#[derive(Clone, Debug)]
pub(crate) struct Way {
    pub(crate) ends: [usize; 2],
    pub(crate) curves: Vec<Curve>,
}

impl Net {
    /// The ways of `geometry`, each once although several positions of the points open it.
    pub(crate) fn new(geometry: &TrackGeometry) -> Self {
        let mut net = Self {
            ends: geometry.endpoints().to_vec(),
            ..Self::default()
        };
        for route in geometry.routes() {
            let (Some(first), Some(last)) = (route.curves().first(), route.curves().last()) else {
                continue;
            };
            let from = net.end(route.from(), first.start().reversed());
            let ends = [from, net.end(route.to(), last.end())];
            let [from, to] = ends;
            let is_known = |way: &Way| way.ends == ends || way.ends == [to, from];
            if !net.ways.iter().any(is_known) {
                let curves = route.curves().to_vec();
                net.ways.push(Way { ends, curves });
            }
        }
        net
    }

    fn end(&mut self, index: Option<EndpointIndex>, open: Pose) -> usize {
        if let Some(index) = index {
            return index.0;
        }
        self.has_open_way = true;
        let known = self.ends.iter().position(|end| *end == open);
        known.unwrap_or_else(|| {
            self.ends.push(open);
            self.ends.len() - 1
        })
    }
}

/// What stands beside the ways of a part.
#[derive(Debug)]
pub(crate) struct Traits<'a> {
    pub(crate) attributes: PartAttributes,
    pub(crate) measures: Option<&'a Measures>,
    pub(crate) gauge: Option<Length>,
    pub(crate) section: Option<u64>,
    /// The heights of the first ends as far as they are known.
    pub(crate) heights: Vec<Option<Length>>,
}

/// The part with the ways of `net`, whose ends have the numbers `ids` in the file.
pub(crate) fn part(
    net: &Net,
    ids: Vec<u64>,
    traits: Traits<'_>,
    frame: Frame,
) -> Result<Part, GeometryError> {
    let id = |end: usize| ids.get(end).copied().unwrap_or_default();
    let switchpoints = switchpoints(net, id);
    let crossingpoints: Vec<_> = crossingpoints(&net.ways, id);
    let kind = part_kind::kind(Known {
        measures: traits.measures,
        ends: ids.len(),
        has_open_way: net.has_open_way,
        ways: &net.ways,
        legs: &switchpoints,
        crossings: &crossingpoints,
    });
    let routes = net.ways.iter().map(|way| {
        let [from, to] = way.ends;
        let height = |end: usize| traits.heights.get(end).copied().flatten();
        let climb = height(from).zip(height(to)).map(<[_; 2]>::from);
        Ok(Route {
            from: id(from),
            to: id(to),
            direction_of_travel: Travel::Both,
            length: frame::rounded(length(&way.curves).millimetres()),
            section: traits.section,
            segments: frame.segments(&way.curves, climb)?,
        })
    });
    Ok(Part {
        attributes: PartAttributes {
            kind,
            ..traits.attributes
        },
        routes: routes.collect::<Result<_, _>>()?,
        drawing: drawing(&net.ways, traits.gauge, frame)?,
        endpoint_ids: ids,
        switchpoints,
        crossingpoints,
    })
}

/// The length along `curves`.
pub(crate) fn length(curves: &[Curve]) -> Length {
    curves.iter().map(Curve::length).sum()
}

/// Every curve once, as wide as the gauge; `None` if that is not known.
fn drawing(
    ways: &[Way],
    gauge: Option<Length>,
    frame: Frame,
) -> Result<Option<Drawing>, GeometryError> {
    let Some(gauge) = gauge else {
        return Ok(None);
    };
    let width = frame::rounded(gauge.millimetres());
    let mut curves: Vec<Curve> = Vec::new();
    for curve in ways.iter().flat_map(|way| &way.curves) {
        let curve = counter_clockwise(curve);
        if !curves.contains(&curve) {
            curves.push(curve);
        }
    }
    let mut drawing = Drawing::default();
    for curve in frame.segments(&curves, None)? {
        let strokes = match curve {
            Segment::Line { .. } | Segment::Gap { .. } => &mut drawing.lines,
            Segment::Arc { .. } => &mut drawing.arcs,
            Segment::Bezier { .. } => &mut drawing.beziers,
        };
        strokes.push(Stroke { curve, width });
    }
    Ok(Some(drawing))
}

/// The curve in the sense in which the format draws arcs, whose sweep is never negative.
fn counter_clockwise(curve: &Curve) -> Curve {
    match curve.shape() {
        Shape::Arc {
            side: Side::Right, ..
        } => curve.reversed(),
        Shape::Straight | Shape::Arc { .. } | Shape::Clothoid { .. } | Shape::Bezier(_) => *curve,
    }
}

/// The legs at every end from which several ways lead.
fn switchpoints(net: &Net, id: impl Fn(usize) -> u64) -> Vec<Switchpoint> {
    let mut points = Vec::new();
    for (from, points_at) in net.ends.iter().enumerate() {
        let onwards = net.ways.iter().filter_map(|way| {
            let [one, other] = way.ends;
            let to = if one == from { other } else { one };
            let leads_on = one != other && (one == from || other == from);
            leads_on.then(|| Some((to, *net.ends.get(to)?))).flatten()
        });
        let (onwards, towards): (Vec<_>, Vec<_>) = onwards.unzip();
        if onwards.len() < 2 {
            continue;
        }
        let Some(legs) = legs::names(*points_at, &towards) else {
            continue;
        };
        let legs = onwards.into_iter().zip(legs).map(|(to, leg)| Switchpoint {
            from: id(from),
            to: id(to),
            leg,
        });
        points.extend(legs);
    }
    points
}

/// The pairs of ways that cross and share no end.
fn crossingpoints(ways: &[Way], id: impl Fn(usize) -> u64) -> Vec<Crossingpoint> {
    let mut found = Vec::new();
    for (number, one) in ways.iter().enumerate() {
        for other in ways.iter().skip(number + 1) {
            let shares_end = one.ends.iter().any(|end| other.ends.contains(end));
            let meets = |curve: &Curve| {
                let mut others = other.curves.iter();
                others.any(|other| !crossings(curve, other).is_empty())
            };
            if !shares_end && one.curves.iter().any(meets) {
                let ([from1, to1], [from2, to2]) = (one.ends.map(&id), other.ends.map(&id));
                found.push(Crossingpoint {
                    from1,
                    to1,
                    from2,
                    to2,
                });
            }
        }
    }
    found
}
