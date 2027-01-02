// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In which scales a plan can be drawn.

use spwk_document::api::PageFormat;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Scale;

use crate::plan_document::PlanOptions;
use crate::plan_document::PlanStyle;
use crate::plan_drawing::plan_area;
use crate::shown_plan::ShownPlan;
use crate::tiling::Tile;
use crate::tiling::Tiling;
use crate::tiling::part_size;

/// The numbers behind the colon that a ruler reads easily, from the largest plan to the smallest.
pub(crate) const RATIOS: [f64; 14] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 20.0, 25.0, 50.0, 100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0,
];

/// A scale for a plan, and what it needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanScale {
    /// The scale.
    pub scale: Scale,
    /// How many pages the plan takes, without its notes: one if it fits, else an overview and a page
    /// for each part.
    pub pages: usize,
}

/// The usual scales for the plan of `project`, the largest plan first, without those that need too
/// many parts; none if there is nothing to show.
#[must_use]
pub fn plan_scales(project: &Project, page: PageFormat, style: PlanStyle) -> Vec<PlanScale> {
    let Some(shown) = ShownPlan::of(project, style.notes) else {
        return Vec::new();
    };
    let scales = RATIOS.iter().filter_map(|ratio| Scale::new(*ratio));
    let scales = scales.filter_map(|scale| {
        let options = PlanOptions { scale, style };
        let pages = match sheets(project, &shown, page, options)? {
            Sheets::One => 1,
            Sheets::Parts(tiles) => 1 + tiles.len(),
        };
        Some(PlanScale { scale, pages })
    });
    scales.collect()
}

/// The paper that a plan needs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Sheets {
    /// It fits on a page.
    One,
    /// It is split into these parts.
    Parts(Vec<Tile>),
}

/// The paper for `shown`, or `None` if it takes too much.
pub(crate) fn sheets(
    project: &Project,
    shown: &ShownPlan<'_>,
    page: PageFormat,
    options: PlanOptions,
) -> Option<Sheets> {
    let legend_rows = page.legend_rows(&shown.legend(project, options)).len();
    let bounds = shown.bounds(options.scale);
    let size = bounds.size() / options.scale.ratio();
    if size.cmple(plan_area(page, legend_rows)).all() {
        return Some(Sheets::One);
    }
    let legend_rows = page.legend_rows(&shown.part_legend(project, options)).len();
    let tiling = Tiling::new(bounds, part_size(page, legend_rows), options.scale)?;
    Some(Sheets::Parts(tiling.tiles(shown, options.scale)))
}
