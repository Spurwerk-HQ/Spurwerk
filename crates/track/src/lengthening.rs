// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Making a straight run longer or shorter (R-TRK-22).

use std::collections::BTreeSet;

use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::plan::TrackPlan;
use crate::refit::LEAST_CHANGE;
use crate::refit::Refit;
use crate::refit::SHORTEST;
use crate::refit::along;
use crate::refusal::Refusal;
use crate::sliding::MOST_CHOICES;
use crate::stock::Stock;
use crate::stretch::Link;

/// A straight run of another length.
#[derive(Clone, Debug, PartialEq)]
pub struct Lengthening {
    /// Its length afterwards.
    pub length: Length,
    /// The track that is laid anew.
    pub refit: Refit,
}

/// A run whose length changes.
struct Run {
    links: Vec<Link>,
    /// Where it begins, looking along it.
    start: Pose,
    length: Length,
    /// The track that gives way.
    moved: BTreeSet<ObjectId>,
    /// Whether the end of the run stays where it is, and not its beginning.
    is_end_fixed: bool,
}

impl TrackPlan {
    /// The length of `pieces`, if they are straight track of which each joins the next.
    #[must_use]
    pub fn straight_length(&self, pieces: &BTreeSet<ObjectId>) -> Option<Length> {
        let links = self.straight_run(pieces)?;
        Some(total(&links))
    }

    /// The other lengths that the straight run `pieces` can have, those next to `wish` in rising
    /// order. The smaller part of the track beside it moves along.
    ///
    /// # Errors
    ///
    /// The refusal says that the pieces are no straight run, or that the track beside them is locked
    /// or part of a loop that would open.
    pub fn lengthenings(
        &self,
        pieces: &BTreeSet<ObjectId>,
        stock: &Stock,
        wish: Length,
    ) -> Result<Vec<Lengthening>, Refusal> {
        let run = self.run_to_change(pieces)?;
        if let ([link], true) = (run.links.as_slice(), wish >= SHORTEST)
            && link.is_elastic()
        {
            let mut lengthening = run.changed(wish);
            let start = run.new_start(wish);
            lengthening.refit.stretch(link, start, wish)?;
            return Ok(vec![lengthening]);
        }
        let Some(first) = run.links.first() else {
            return Ok(Vec::new());
        };
        let sums = stock.near(wish).filter(|sum| {
            sum.length >= SHORTEST && (sum.length - run.length).abs() >= LEAST_CHANGE
        });
        let mut lengthenings: Vec<_> = sums
            .take(MOST_CHOICES)
            .map(|sum| {
                let mut lengthening = run.changed(sum.length);
                let start = run.new_start(sum.length);
                let refit = &mut lengthening.refit;
                refit.lay(stock.straights(sum), start, first.layer);
                lengthening
            })
            .collect();
        lengthenings.sort_by(|one, other| one.length.total_cmp(&other.length));
        Ok(lengthenings)
    }

    /// `pieces` in the order of the way along them.
    fn straight_run(&self, pieces: &BTreeSet<ObjectId>) -> Option<Vec<Link>> {
        let mut links = self.stretch(*pieces.first()?);
        let is_chosen = |link: &Link| pieces.contains(&link.entry.piece);
        let begin = links.iter().position(is_chosen)?;
        links.drain(..begin);
        let count = links.iter().take_while(|link| is_chosen(link)).count();
        links.truncate(count);
        (count == pieces.len()).then_some(links)
    }

    fn run_to_change(&self, pieces: &BTreeSet<ObjectId>) -> Result<Run, Refusal> {
        let links = self.straight_run(pieces).ok_or(Refusal::NotStraight)?;
        let ends = links.first().zip(links.last());
        let (first, last) = ends.ok_or(Refusal::NotStraight)?;
        let start = self.endpoint(first.entry).ok_or(Refusal::UnknownShape)?;
        let [before, after] = [first.entry, last.exit].map(|end| {
            self.connected(end)
                .map(|other| (other.piece, self.beyond(other.piece, pieces)))
        });
        let mut run = Run {
            start: start.reversed(),
            length: total(&links),
            links,
            moved: BTreeSet::new(),
            is_end_fixed: before.is_none() && after.is_some(),
        };
        if let Some(((_, before), (piece, after))) = before.zip(after) {
            if before.contains(&piece) {
                return Err(Refusal::ClosedLoop);
            }
            let sides = [(after, false), (before, true)].into_iter();
            let mut sides: Vec<_> = sides
                .filter(|(side, _)| side.iter().all(|piece| self.is_editable(*piece)))
                .collect();
            sides.sort_by_key(|(side, _)| side.len());
            let side = sides.into_iter().next();
            (run.moved, run.is_end_fixed) = side.ok_or(Refusal::Locked)?;
        }
        Ok(run)
    }
}

impl Run {
    /// The run with this length, which has no track yet.
    fn changed(&self, length: Length) -> Lengthening {
        let gone = self.links.iter().map(|link| link.entry.piece);
        let mut refit = Refit::new(gone.collect());
        refit.moved.clone_from(&self.moved);
        let change = length - self.length;
        let change = if self.is_end_fixed { -change } else { change };
        refit.movement = along(self.start, change);
        Lengthening { length, refit }
    }

    /// Where the run of this length begins.
    fn new_start(&self, length: Length) -> Pose {
        if self.is_end_fixed {
            along(self.start, self.length - length).pose(self.start)
        } else {
            self.start
        }
    }
}

fn total(links: &[Link]) -> Length {
    links
        .iter()
        .fold(Length::ZERO, |total, link| total + link.length)
}

#[cfg(test)]
mod tests;
