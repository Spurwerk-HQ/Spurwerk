// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sliding a turnout along its line (R-TRK-22).

use std::collections::BTreeSet;

use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::EndpointRef;
use crate::plan::TrackPlan;
use crate::refit::LEAST_CHANGE;
use crate::refit::Refit;
use crate::refit::SHORTEST;
use crate::refit::along;
use crate::refusal::Refusal;
use crate::stock::Stock;
use crate::stock::Sum;
use crate::stretch::Link;
use crate::stretch::straight_ways;

/// How much of the straight track on each side may be laid anew.
const MOST_REFITTED: Length = Length::from_millimetres(2_000.0);
/// How many choices are made at most.
pub(crate) const MOST_CHOICES: usize = 9;

/// A turnout at another place of its line.
#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    /// How far it moves, away from the end that comes first, or back if negative.
    pub distance: Length,
    /// The track that is laid anew.
    pub refit: Refit,
}

/// The straight track on one side of a turnout.
struct Arm {
    /// The endpoint of the turnout.
    end: EndpointRef,
    /// The endpoint looking away from the turnout.
    pose: Pose,
    is_open: bool,
    links: Vec<Link>,
}

/// What an arm of another length is made of.
#[derive(Clone, Copy)]
enum Filling {
    /// Nothing changes.
    Kept,
    /// The first link has this length.
    Stretched(Length),
    /// So many links make way for other straights.
    Laid(usize, Sum),
}

impl Arm {
    fn of(plan: &TrackPlan, end: EndpointRef) -> Option<Self> {
        let mut links = plan.straights_from(end);
        let mut total = Length::ZERO;
        links.retain(|link| {
            total = total + link.length;
            total <= MOST_REFITTED
        });
        Some(Self {
            end,
            pose: plan.endpoint(end)?,
            is_open: !plan.is_connected(end),
            links,
        })
    }

    /// Whether the turnout can move at this end at all.
    fn has_room(&self) -> bool {
        self.is_open || !self.links.is_empty()
    }

    /// The lengths of its first links together, for each number of them.
    fn lengths(&self) -> impl Iterator<Item = Length> {
        self.links.iter().scan(Length::ZERO, |total, link| {
            *total = *total + link.length;
            Some(*total)
        })
    }

    /// The first link, if it can have any length.
    fn elastic(&self) -> Option<&Link> {
        self.links.first().filter(|link| link.is_elastic())
    }

    /// Whether every change of its length is possible within its room.
    fn is_free(&self) -> bool {
        self.links.is_empty() || self.elastic().is_some()
    }

    /// How far the turnout can move towards it.
    fn room(&self) -> Length {
        if let Some(link) = self.elastic() {
            return link.length - SHORTEST;
        }
        self.lengths().last().unwrap_or(MOST_REFITTED)
    }

    /// What makes it longer by `change`, or `None` if nothing does.
    fn filling(&self, change: Length, stock: &Stock, gap: Length) -> Option<Filling> {
        if self.links.is_empty() || change.abs() < LEAST_CHANGE {
            return Some(Filling::Kept);
        }
        if let Some(link) = self.elastic() {
            let length = link.length + change;
            return (length >= SHORTEST).then_some(Filling::Stretched(length));
        }
        (1..).zip(self.lengths()).find_map(|(count, length)| {
            let sum = stock.within(length + change, gap)?;
            Some(Filling::Laid(count, sum))
        })
    }
}

impl TrackPlan {
    /// The places to which `turnout` can slide together with the track at its other ends, those
    /// next to `wish` in rising order. The line keeps its length, up to `gap` at each side.
    ///
    /// # Errors
    ///
    /// The refusal says that the turnout has no straight track beside it, is locked or part of a
    /// loop that would open.
    pub fn slides(
        &self,
        turnout: ObjectId,
        stock: &Stock,
        wish: Length,
        gap: Length,
    ) -> Result<Vec<Slide>, Refusal> {
        let [before, after] = self.arms(turnout)?;
        let moved = self.attached(turnout, [&before, &after])?;
        let wish = clamped(wish, -before.room(), after.room());
        let fillings = |distance: Length| {
            Some([
                before.filling(distance, stock, gap)?,
                after.filling(-distance, stock, gap)?,
            ])
        };
        let mut distances = Vec::new();
        if before.is_free() && after.is_free() {
            distances.push(wish);
        } else {
            let reach = before.room() + after.room();
            let mut look = |arm: &Arm, sign: f64| {
                for length in arm.lengths() {
                    let near = stock.near(length + wish * sign);
                    let near = near.map(|sum| (sum.length - length) * sign);
                    let near = near.take_while(|distance| (*distance - wish).abs() <= reach);
                    let near = near.filter(|distance| {
                        distance.abs() >= LEAST_CHANGE && fillings(*distance).is_some()
                    });
                    distances.extend(near.take(MOST_CHOICES));
                }
            };
            if !before.is_free() {
                look(&before, 1.0);
            }
            if !after.is_free() {
                look(&after, -1.0);
            }
        }
        distances.retain(|distance| distance.abs() >= LEAST_CHANGE);
        let mut slides = Vec::new();
        for distance in nearest(distances, wish) {
            if let Some(fillings) = fillings(distance) {
                let mut refit = Refit::new(BTreeSet::new());
                refit.moved.clone_from(&moved);
                refit.movement = along(after.pose, distance);
                for (arm, filling) in [&before, &after].into_iter().zip(fillings) {
                    fill(&mut refit, arm, filling, stock)?;
                }
                slides.push(Slide { distance, refit });
            }
        }
        Ok(slides)
    }

    /// The straight track on both sides of the turnout.
    fn arms(&self, turnout: ObjectId) -> Result<[Arm; 2], Refusal> {
        let piece = self.piece(turnout).ok_or(Refusal::UnknownPiece)?;
        let geometry = piece.geometry.as_deref().ok_or(Refusal::UnknownShape)?;
        if geometry.endpoints().len() <= 2 {
            return Err(Refusal::NotStraight);
        }
        let arms = straight_ways(geometry).into_iter().filter_map(|way| {
            let [before, after] = way.map(|index| {
                let end = EndpointRef {
                    piece: turnout,
                    index,
                };
                Arm::of(self, end)
            });
            Some([before?, after?])
        });
        let arms = arms.filter(|arms| arms.iter().all(Arm::has_room));
        arms.max_by_key(|arms| arms.iter().map(|arm| arm.links.len()).sum::<usize>())
            .filter(|arms| arms.iter().any(|arm| !arm.links.is_empty()))
            .ok_or(Refusal::NoRoom)
    }

    /// The turnout and the track that slides with it.
    fn attached(&self, turnout: ObjectId, arms: [&Arm; 2]) -> Result<BTreeSet<ObjectId>, Refusal> {
        let line: BTreeSet<_> = arms
            .iter()
            .filter_map(|arm| self.connected(arm.end))
            .collect();
        let barrier = BTreeSet::from([turnout]);
        let mut moved = barrier.clone();
        for (_, other) in self.connections_of(turnout) {
            if !line.contains(&other) {
                moved.extend(self.beyond(other.piece, &barrier));
            }
        }
        if line.iter().any(|end| moved.contains(&end.piece)) {
            return Err(Refusal::ClosedLoop);
        }
        if moved.iter().all(|piece| self.is_editable(*piece)) {
            Ok(moved)
        } else {
            Err(Refusal::Locked)
        }
    }
}

/// Lays an arm anew that begins where the turnout ends after its movement.
fn fill(refit: &mut Refit, arm: &Arm, filling: Filling, stock: &Stock) -> Result<(), Refusal> {
    let Some(first) = arm.links.first() else {
        return Ok(());
    };
    let start = refit.movement.pose(arm.pose);
    let count = match filling {
        Filling::Kept => return Ok(()),
        Filling::Stretched(length) => {
            refit.stretch(first, start, length)?;
            1
        }
        Filling::Laid(count, sum) => {
            refit.lay(stock.straights(sum), start, first.layer);
            count
        }
    };
    let gone = arm.links.iter().take(count).map(|link| link.entry.piece);
    refit.removed.extend(gone);
    Ok(())
}

/// The values next to `wish` in rising order, equal ones once.
pub(crate) fn nearest(mut values: Vec<Length>, wish: Length) -> Vec<Length> {
    values.sort_by(Length::total_cmp);
    values.dedup_by(|one, other| (*one - *other).abs() < LEAST_CHANGE);
    values.sort_by(|one, other| {
        let [one, other] = [one, other].map(|value| (*value - wish).abs());
        one.total_cmp(&other)
    });
    values.truncate(MOST_CHOICES);
    values.sort_by(Length::total_cmp);
    values
}

fn clamped(value: Length, least: Length, most: Length) -> Length {
    if value < least {
        least
    } else if value > most {
        most
    } else {
        value
    }
}

#[cfg(test)]
mod tests;
