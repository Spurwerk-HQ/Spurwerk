// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In which scales a plan fits on its paper.

use glam::DVec2;
use spwk_document::api::PageFormat;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Scale;

use crate::plan_document::PlanOptions;
use crate::plan_document::PlanStyle;
use crate::plan_drawing::plan_area;
use crate::shown_plan::ShownPlan;

/// The numbers behind the colon that a ruler reads easily, from the largest plan to the smallest.
const RATIOS: [f64; 14] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 20.0, 25.0, 50.0, 100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0,
];

/// The usual scales in which the plan of `project` fits on one page, the largest plan first; none
/// if there is nothing to show or no usual scale is small enough.
#[must_use]
pub fn plan_scales(project: &Project, page: PageFormat, style: PlanStyle) -> Vec<Scale> {
    let Some(shown) = ShownPlan::of(project, style.notes) else {
        return Vec::new();
    };
    let scales = RATIOS.iter().filter_map(|ratio| Scale::new(*ratio));
    let options = scales.map(|scale| PlanOptions { scale, style });
    let fitting = options.filter(|options| {
        let area = plan_area(page, shown.legend(project, *options).len());
        let size = shown.bounds(options.scale).size();
        fits(size / options.scale.ratio(), area)
    });
    fitting.map(|options| options.scale).collect()
}

fn fits(size: DVec2, area: DVec2) -> bool {
    size.cmple(area).all()
}
