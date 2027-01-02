// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way along the track between two selected pieces (R-TRK-20).

use std::sync::Arc;

use spwk_project::api::Project;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Journey;
use spwk_ui_canvas::api::Selection;

/// The shortest way between the two selected pieces, kept until the plan or the selection changes.
#[derive(Debug, Default)]
pub(crate) struct WayBetween {
    known: Option<Known>,
}

#[derive(Debug)]
struct Known {
    project: Arc<Project>,
    ends: [ObjectId; 2],
    way: Option<Journey>,
}

impl WayBetween {
    /// Looks for the way again if the plan or the selection is another.
    pub(crate) fn follow(&mut self, project: &Arc<Project>, selection: &Selection) {
        let mut objects = selection.objects().iter().copied();
        let (Some(from), Some(to), None) = (objects.next(), objects.next(), objects.next()) else {
            self.known = None;
            return;
        };
        let ends = [from, to];
        let is_known = |known: &Known| known.ends == ends && Arc::ptr_eq(&known.project, project);
        if !self.known.as_ref().is_some_and(is_known) {
            self.known = Some(Known {
                way: project.track().journey(from, to),
                project: Arc::clone(project),
                ends,
            });
        }
    }

    /// The way, if exactly two pieces are selected and one leads to the other.
    pub(crate) fn get(&self) -> Option<&Journey> {
        self.known.as_ref()?.way.as_ref()
    }
}
