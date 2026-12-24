// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The checks of the open Project beside the other threads (04 §5.4).

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::PlanCheck;
use spwk_project::api::Project;

use crate::model::Message;

/// The checks that this build holds.
pub(crate) fn built_in() -> PlanCheck {
    PlanCheck::new(vec![Box::new(MinimumRadius), Box::new(LooseEnds)])
}

/// Checks the newest Project that waits, until nobody sends any more.
pub(crate) fn work(check: &PlanCheck, waiting: &Receiver<Arc<Project>>, done: &Sender<Message>) {
    while let Ok(project) = waiting.recv() {
        let project = waiting.try_iter().last().unwrap_or(project);
        let findings = check.findings(&project);
        // The model thread may have ended.
        let _received = done.send(Message::Checked(project, findings.into()));
    }
}
