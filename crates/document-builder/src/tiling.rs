// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a plan that is larger than its paper is split into parts.

use glam::DVec2;
use spwk_document::api::PageFormat;
use spwk_geometry::api::Bounds;
use spwk_shared_kernel::api::Scale;

use crate::sheet::EDGE;
use crate::sheet::SCALE_BAR_ROW;
use crate::shown_plan::ShownPlan;

// All lengths are millimetres on the paper.

/// What two neighbouring parts both show, for glue.
pub(crate) const OVERLAP: f64 = 10.0;
/// The line of words above a part.
pub(crate) const CAPTION: f64 = 6.0;
/// The most places for parts, also those that show nothing.
const MOST_PLACES: f64 = 100.0;

/// The parts of a plan in rows and columns, each as large as its paper allows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tiling {
    /// How many columns and rows there are.
    count: Place,
    /// The top left corner of the first part on the layout, whose y points up.
    corner: DVec2,
    /// What a part shows of the layout.
    size: DVec2,
    /// From a part to the next one on the layout.
    step: DVec2,
}

/// A column and a row, counted from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) column: u32,
    pub(crate) row: u32,
}

impl Place {
    /// Both as steps to the right and downwards.
    pub(crate) fn steps(self) -> DVec2 {
        DVec2::new(self.column.into(), self.row.into())
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a cast ends at the limits of the type"
    )]
    const fn of(steps: DVec2) -> Self {
        Self {
            column: steps.x as u32,
            row: steps.y as u32,
        }
    }
}

/// A part that shows something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tile {
    /// Its number, from 1.
    pub(crate) number: usize,
    /// Its column and its row, from 0.
    pub(crate) place: Place,
    /// What it shows of the layout.
    pub(crate) area: Bounds,
    /// What it shows without the halves of the overlaps that its neighbours are glued to.
    pub(crate) cell: Bounds,
}

/// The size of the drawn area of a part on `page` with a legend of this many rows.
pub(crate) fn part_size(page: PageFormat, legend_rows: usize) -> DVec2 {
    let beside = DVec2::Y * (SCALE_BAR_ROW + CAPTION);
    page.figure_size(legend_rows) - beside - 2.0 * DVec2::splat(EDGE)
}

impl Tiling {
    /// Splits what lies in `bounds` for parts of `part` millimetres on paper, or `None` if that
    /// takes too many of them.
    pub(crate) fn new(bounds: Bounds, part: DVec2, scale: Scale) -> Option<Self> {
        let ratio = scale.ratio();
        // The marks of joints at the edge of the plan need room.
        let whole = bounds.grown(EDGE * ratio);
        let (size, overlap) = (part * ratio, OVERLAP * ratio);
        let step = size - overlap;
        let count = ((whole.size() - overlap) / step).ceil().max(DVec2::ONE);
        if !step.cmpgt(DVec2::ZERO).all() || count.element_product() > MOST_PLACES {
            return None;
        }
        let covered = step * count + overlap;
        let spare = (covered - whole.size()) / 2.0;
        let corner = whole.least().with_y(whole.greatest().y);
        Some(Self {
            count: Place::of(count),
            corner: corner + DVec2::new(-spare.x, spare.y),
            size,
            step,
        })
    }

    /// The parts on which something of `shown` lies, row by row from the top left.
    pub(crate) fn tiles(&self, shown: &ShownPlan<'_>, scale: Scale) -> Vec<Tile> {
        let rows = 0..self.count.row;
        let places = rows.flat_map(|row| {
            let columns = 0..self.count.column;
            columns.map(move |column| Place { column, row })
        });
        let areas = places.map(|place| (place, self.area(place)));
        let used = areas.filter(|(_, area)| shown.reaches_into(*area, scale));
        let tiles = (1..).zip(used).map(|(number, (place, area))| Tile {
            number,
            place,
            area,
            cell: self.cell(place, area),
        });
        tiles.collect()
    }

    fn area(&self, place: Place) -> Bounds {
        let moved = self.step * place.steps();
        let corner = self.corner + DVec2::new(moved.x, -moved.y);
        let opposite = corner + DVec2::new(self.size.x, -self.size.y);
        Bounds::at(corner).union(Bounds::at(opposite))
    }

    fn cell(&self, place: Place, area: Bounds) -> Bounds {
        let half = (self.size - self.step) / 2.0;
        let is_first = place.steps().cmpeq(DVec2::ZERO);
        let is_last = (place.steps() + DVec2::ONE).cmpeq(self.count.steps());
        let before = DVec2::select(is_first, DVec2::ZERO, half);
        let after = DVec2::select(is_last, DVec2::ZERO, half);
        // Rows are counted downwards.
        let least = area.least() + DVec2::new(before.x, after.y);
        let greatest = area.greatest() - DVec2::new(after.x, before.y);
        Bounds::at(least).union(Bounds::at(greatest))
    }
}
