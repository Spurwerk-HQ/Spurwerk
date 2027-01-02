// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The heights along the track of the open Project.

use std::sync::Arc;

use spwk_project::api::Project;
use spwk_track::api::Heights;

/// The heights of a plan, kept until the plan changes.
#[derive(Debug, Default)]
pub(crate) struct KnownHeights {
    project: Option<Arc<Project>>,
    heights: Heights,
}

impl KnownHeights {
    /// Works the heights out again if the plan is another.
    pub(crate) fn follow(&mut self, project: &Arc<Project>) {
        let known = self.project.as_ref();
        if !known.is_some_and(|known| Arc::ptr_eq(known, project)) {
            self.heights = project.track().heights();
            self.project = Some(Arc::clone(project));
        }
    }

    pub(crate) const fn get(&self) -> &Heights {
        &self.heights
    }
}
