// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the open Projects do once the file thread has ended by a fault.

use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectNotice;

use super::Model;
use super::Reaction;
use crate::collection_keeper::CollectionJob;
use crate::project_files::FileJob;

impl Model {
    /// Waits for no file any more; returns what the user has to know.
    pub(crate) fn files_lost(&mut self) -> Reaction {
        self.are_files_lost = true;
        self.jobs = 0;
        lost()
    }
}

/// What follows from a request without the file thread, which would have had to do `jobs`.
pub(super) fn without_files(reaction: Reaction) -> Reaction {
    if reaction.jobs.iter().any(is_wanted) {
        return lost();
    }
    Reaction {
        jobs: Vec::new(),
        messages: reaction.messages,
    }
}

fn lost() -> Reaction {
    Reaction {
        jobs: Vec::new(),
        messages: vec![ProjectMessage::Notice(ProjectNotice::FilesLost)],
    }
}

/// Whether the user asked for this job and not the program by itself.
const fn is_wanted(job: &FileJob) -> bool {
    !matches!(
        job,
        FileJob::Note(_)
            | FileJob::Keep { .. }
            | FileJob::ReadImage(_)
            | FileJob::Collection(
                CollectionJob::Keep(..) | CollectionJob::Undone | CollectionJob::GiveUp(_)
            )
    )
}
