// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The checks of the open Project beside the other threads (04 §5.4).

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::Overlaps;
use spwk_plan_check::api::PlanCheck;
use spwk_plan_check::api::StrandedTrack;
use spwk_project::api::Project;

use crate::model::Message;

/// The checks that this build holds.
pub(crate) fn built_in() -> PlanCheck {
    PlanCheck::new(vec![
        Box::new(MinimumRadius),
        Box::new(Overlaps),
        Box::new(LooseEnds),
        Box::new(StrandedTrack),
    ])
}

/// Checks the newest Project that waits, until nobody sends any more. A newer one ends the run.
pub(crate) fn work(check: &PlanCheck, waiting: &Receiver<Arc<Project>>, done: &Sender<Message>) {
    let mut next = None;
    while let Some(project) = next.take().or_else(|| waiting.recv().ok()) {
        let newer = RefCell::new(None);
        let is_outdated = || {
            let mut newer = newer.borrow_mut();
            *newer = waiting.try_iter().last().or_else(|| newer.take());
            newer.is_some()
        };
        if let Some(findings) = check.findings(&project, &is_outdated) {
            // The model thread may have ended.
            let _received = done.send(Message::Checked(project, findings.into()));
        }
        next = newer.into_inner();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;

    use spwk_plan_check::api::CheckRule;
    use spwk_plan_check::api::Report;
    use spwk_ports_component::api::ComponentDescriptor;

    use super::*;

    /// A check during whose first run the user edits twice.
    #[derive(Debug)]
    struct Interrupted(RefCell<Option<Sender<Arc<Project>>>>, Arc<Project>);

    impl CheckRule for Interrupted {
        fn descriptor(&self) -> ComponentDescriptor {
            LooseEnds.descriptor()
        }

        fn check(&self, _project: &Project, report: &mut Report<'_>) {
            if let Some(sender) = self.0.take() {
                sender.send(Arc::default()).unwrap();
                sender.send(Arc::clone(&self.1)).unwrap();
                assert!(report.is_outdated());
            }
        }
    }

    #[test]
    fn a_newer_project_ends_the_run_and_only_the_newest_is_checked() {
        let last = Arc::new(Project::default());
        let (sender, waiting) = mpsc::channel();
        let (done, checked) = mpsc::channel();
        sender.send(Arc::default()).unwrap();
        let rule = Interrupted(RefCell::new(Some(sender)), Arc::clone(&last));
        thread::scope(|scope| {
            scope.spawn(move || work(&PlanCheck::new(vec![Box::new(rule)]), &waiting, &done));
            let Ok(Message::Checked(project, _)) = checked.recv() else {
                panic!("nothing is checked");
            };
            assert!(Arc::ptr_eq(&project, &last));
        });
    }
}
