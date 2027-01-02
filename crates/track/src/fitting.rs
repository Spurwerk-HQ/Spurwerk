// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fitting a turnout into a straight line (R-TRK-22).

use std::cmp::Ordering;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connection::Connection;
use crate::piece::EndpointRef;
use crate::plan::TrackPlan;
use crate::refit::LEAST_CHANGE;
use crate::refit::Refit;
use crate::refit::SHORTEST;
use crate::refit::along;
use crate::refusal::Refusal;
use crate::snapping::joining;
use crate::stock::Stock;
use crate::stretch::Link;
use crate::stretch::straight_ways;

/// The most straight track that makes way for one turnout beyond its own length.
const MOST_REFITTED: Length = Length::from_millimetres(2_000.0);

/// The straight way of a turnout along a line.
#[derive(Clone, Copy)]
struct Way {
    entry: EndpointIndex,
    length: Length,
    /// How far along the line it begins.
    begin: Length,
}

/// How the length beside the turnout is filled.
#[derive(Clone, Copy)]
struct Sides {
    before: Length,
    after: Length,
    remaining: Length,
}

/// The links that make way, and how what they leave is filled.
struct Window<'a> {
    links: &'a [Link],
    /// How far along the line they begin.
    begin: Length,
    sides: Sides,
}

impl TrackPlan {
    /// The plain straight piece next to `point` within `reach`.
    #[must_use]
    pub fn straight_near(&self, point: DVec2, reach: Length) -> Option<ObjectId> {
        let near = self.pieces().filter_map(|piece| {
            let mut ends = piece.endpoints().map(|(_, end)| end.position);
            let (Some(from), Some(to), None) = (ends.next(), ends.next(), ends.next()) else {
                return None;
            };
            let way = to - from;
            let along = ((point - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            let distance = Length::from_millimetres(point.distance(from + way * along));
            let is_near = distance <= reach && !self.stretch(piece.id).is_empty();
            is_near.then_some((distance, piece.id))
        });
        let near = near.min_by(|(one, _), (other, _)| one.total_cmp(other));
        near.map(|(_, piece)| piece)
    }

    /// The joints within straight track, at each of which a turnout can begin.
    pub fn straight_joints(&self) -> impl Iterator<Item = (EndpointRef, Pose)> {
        let ends = self.connections().flat_map(Connection::ends);
        let is_plain = |end: EndpointRef| !self.stretch(end.piece).is_empty();
        let inside = ends.filter(move |end| is_plain(*end));
        let inside = inside.filter(move |end| self.connected(*end).is_some_and(is_plain));
        inside.filter_map(|end| Some((end, self.endpoint(end)?)))
    }

    /// `held`, turned and moved so that the straight way of a turnout lies on the line of the
    /// straight piece `line`, or `None` if the shape has no such way beside others.
    #[must_use]
    pub fn on_line(
        &self,
        geometry: &TrackGeometry,
        held: Placement,
        line: ObjectId,
    ) -> Option<Placement> {
        let links = self.stretch(line);
        let start = self.endpoint(links.first()?.entry)?.reversed();
        way_on(geometry, held, start)?.placement(geometry, held, start)
    }

    /// Fits a turnout into the straight track around `line`, next to where it is `held`. The fewest
    /// pieces make way, and what they leave is filled with straights of the stock or, where free or
    /// flex track is cut, with the rest of it. Where nothing fits up to `gap`, a gap remains.
    ///
    /// # Errors
    ///
    /// The refusal says that there is no straight track or too little of it.
    pub fn fit_in(
        &self,
        article: &Arc<Article>,
        held: Placement,
        line: ObjectId,
        stock: &Stock,
        gap: Length,
    ) -> Result<Refit, Refusal> {
        let geometry = &article.track.geometry;
        let links = self.stretch(line);
        let first = links.first().ok_or(Refusal::NotStraight)?;
        let start = self.endpoint(first.entry).ok_or(Refusal::UnknownShape)?;
        let start = start.reversed();
        let way = way_on(geometry, held, start).ok_or(Refusal::NotStraight)?;
        let window = window(&links, way, stock, gap).ok_or(Refusal::NoRoom)?;

        let gone = window.links.iter().map(|link| link.entry.piece);
        let mut refit = Refit::new(gone.collect());
        let begin = along(start, window.begin).pose(start);
        let Sides {
            before,
            after,
            remaining,
        } = window.sides;
        fill(&mut refit, window.links.first(), begin, before, stock)?;
        let way = Way {
            begin: window.begin + before,
            ..way
        };
        let placement = way.placement(geometry, held, start);
        let placement = placement.ok_or(Refusal::UnknownEndpoint)?;
        refit.place(Arc::clone(article), placement, first.layer);
        let exit = along(start, way.begin + way.length).pose(start);
        fill(&mut refit, window.links.last(), exit, after, stock)?;
        refit.remaining = remaining;
        Ok(refit)
    }
}

impl Way {
    fn placement(
        self,
        geometry: &TrackGeometry,
        held: Placement,
        start: Pose,
    ) -> Option<Placement> {
        let at = along(start, self.begin).pose(start);
        joining(geometry, self.entry, at, held.is_mirrored())
    }
}

/// The straight way of a turnout that is held next to the direction of a line from `start` on.
fn way_on(geometry: &TrackGeometry, held: Placement, start: Pose) -> Option<Way> {
    if geometry.endpoints().len() <= 2 {
        return None;
    }
    let ways = straight_ways(geometry).into_iter();
    let ways = ways.flat_map(|[one, other]| [[one, other], [other, one]]);
    let turned = ways.filter_map(|[entry, exit]| {
        let [from, to] = [geometry.endpoint(entry)?, geometry.endpoint(exit)?];
        let [from, to] = [from, to].map(|end| held.pose(end));
        let turn = (from.reversed().direction - start.direction).normalised();
        let middle = from.position.midpoint(to.position);
        let middle = (middle - start.position).dot(start.tangent());
        let length = from.position.distance(to.position);
        let way = Way {
            entry,
            length: Length::from_millimetres(length),
            begin: Length::from_millimetres(middle - length / 2.0),
        };
        Some((turn.abs().radians(), way))
    });
    let next = turned.min_by(|(one, _), (other, _)| one.total_cmp(other));
    next.map(|(_, way)| way)
}

/// The fewest links around the place of `way` that a turnout and pieces of the stock can replace.
fn window<'a>(links: &'a [Link], way: Way, stock: &Stock, gap: Length) -> Option<Window<'a>> {
    let mut begins = vec![Length::ZERO];
    let mut total = Length::ZERO;
    for link in links {
        total = total + link.length;
        begins.push(total);
    }
    let middle = way.begin + way.length * 0.5;
    let held = begins.partition_point(|begin| *begin <= middle);
    let held = held.saturating_sub(1).min(links.len() - 1);

    let shift = |window: &Window<'_>| (window.begin + window.sides.before - way.begin).abs();
    let is_cut = |window: &Window<'_>| {
        let mut ends = window.links.first().into_iter().chain(window.links.last());
        ends.all(Link::is_elastic) && shift(window) < LEAST_CHANGE
    };
    let mut filled: Option<Window<'a>> = None;
    let mut unfilled: Option<Window<'a>> = None;
    for count in 1..=links.len() {
        let firsts = held.saturating_sub(count - 1)..=held;
        let windows = firsts.filter_map(|first| {
            let inside = links.get(first..first + count)?;
            let [begin, end] = [*begins.get(first)?, *begins.get(first + count)?];
            let rest = end - begin - way.length;
            if rest < -gap || rest > MOST_REFITTED {
                return None;
            }
            let rest = if rest < Length::ZERO {
                Length::ZERO
            } else {
                rest
            };
            Some(Window {
                links: inside,
                begin,
                sides: sides(inside, rest, way.begin - begin, stock, gap)?,
            })
        });
        let (whole, open): (Vec<_>, Vec<_>) =
            windows.partition(|window| window.sides.remaining == Length::ZERO);
        let whole = whole.into_iter();
        let best = whole.min_by(|one, other| shift(one).total_cmp(&shift(other)));
        // Free track is cut exactly where the turnout is held, however many pieces that takes.
        if best.as_ref().is_some_and(is_cut) {
            return best;
        }
        filled = filled.or(best);
        if filled.is_some() && !links.iter().any(Link::is_elastic) {
            return filled;
        }
        unfilled = unfilled
            .into_iter()
            .chain(open)
            .min_by(|one, other| by_remainder(one, other));
    }
    filled.or(unfilled)
}

fn by_remainder(one: &Window<'_>, other: &Window<'_>) -> Ordering {
    one.sides.remaining.total_cmp(&other.sides.remaining)
}

/// How `rest` is filled so that the turnout begins next to `wanted` from the beginning of `links`.
fn sides(
    links: &[Link],
    rest: Length,
    wanted: Length,
    stock: &Stock,
    gap: Length,
) -> Option<Sides> {
    let elastic = |link: Option<&Link>| Some(link.filter(|link| link.is_elastic())?.length);
    let filled = |before: Length, after: Length| Sides {
        before,
        after,
        remaining: Length::ZERO,
    };
    // Sums further from the wish than the rest cannot fit.
    let near = |wish: Length| {
        let reach = (wish - rest).abs() + rest + gap;
        let sums = stock.near(wish).map(|sum| sum.length);
        sums.take_while(move |length| (*length - wish).abs() <= reach)
    };
    let is_cut = |length: Length, most: Length| {
        length <= most && (length >= SHORTEST || length.abs() <= gap)
    };
    let sides = match (elastic(links.first()), elastic(links.last())) {
        (Some(first), Some(last)) => {
            let choices = [wanted, Length::ZERO, rest, rest - last, first];
            let choices = choices.into_iter().filter(|before| {
                let after = rest - *before;
                [(*before, first), (after, last)]
                    .into_iter()
                    .all(|(length, most)| length >= Length::ZERO && is_cut(length, most))
            });
            let next = choices.min_by(|one, other| {
                let [one, other] = [one, other].map(|choice| (*choice - wanted).abs());
                one.total_cmp(&other)
            });
            next.map(|before| filled(before, rest - before))
        }
        (Some(first), None) => near(rest - wanted)
            .find(|after| is_cut(rest - *after, first))
            .map(|after| filled(rest - after, after)),
        (None, Some(last)) => near(wanted)
            .find(|before| is_cut(rest - *before, last))
            .map(|before| filled(before, rest - before)),
        (None, None) => near(wanted).find_map(|before| {
            let after = stock.within(rest - before, gap)?;
            Some(filled(before, after.length))
        }),
    };
    sides.or_else(|| {
        let most = stock.up_to(rest)?.length;
        let (before, after) = if wanted > rest * 0.5 {
            (most, Length::ZERO)
        } else {
            (Length::ZERO, most)
        };
        Some(Sides {
            before,
            after,
            remaining: rest - most,
        })
    })
}

/// Fills `length` from `start` on with the rest of `link` or else from the stock.
fn fill(
    refit: &mut Refit,
    link: Option<&Link>,
    start: Pose,
    length: Length,
    stock: &Stock,
) -> Result<(), Refusal> {
    let link = link.ok_or(Refusal::NotStraight)?;
    if link.is_elastic() {
        refit.stretch(link, start, length)?;
    } else if let Some(sum) = stock.up_to(length) {
        refit.lay(stock.straights(sum), start, link.layer);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
