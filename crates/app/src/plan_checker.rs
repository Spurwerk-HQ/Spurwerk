// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The checks of the open Project beside the other threads (04 §5.4).

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::TryRecvError;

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

/// Checks the newest Project that waits, until nobody sends any more. A newer one ends the run, and
/// so does the end of the program.
pub(crate) fn work(check: &PlanCheck, waiting: &Receiver<Arc<Project>>, done: &Sender<Message>) {
    let mut next = None;
    while let Some(project) = next.take().or_else(|| waiting.recv().ok()) {
        let newer = RefCell::new(None);
        let is_outdated = || {
            let mut newer = newer.borrow_mut();
            loop {
                match waiting.try_recv() {
                    Ok(project) => *newer = Some(project),
                    Err(TryRecvError::Empty) => return newer.is_some(),
                    Err(TryRecvError::Disconnected) => return true,
                }
            }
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
    use std::cell::Cell;
    use std::sync::Mutex;
    use std::sync::mpsc;
    use std::thread;

    use spwk_plan_check::api::CheckRule;
    use spwk_plan_check::api::Report;
    use spwk_ports_component::api::ComponentDescriptor;

    use super::*;

    /// What sends the Projects, until the program ends.
    type Window = Arc<Mutex<Option<Sender<Arc<Project>>>>>;

    /// A check during whose first run the user edits twice.
    #[derive(Debug)]
    struct Interrupted {
        window: Window,
        last: Arc<Project>,
        has_run: Cell<bool>,
    }

    impl CheckRule for Interrupted {
        fn descriptor(&self) -> ComponentDescriptor {
            LooseEnds.descriptor()
        }

        fn check(&self, _project: &Project, report: &mut Report<'_>) {
            if !self.has_run.replace(true) {
                let window = self.window.lock().unwrap();
                let sender = window.as_ref().unwrap();
                sender.send(Arc::default()).unwrap();
                sender.send(Arc::clone(&self.last)).unwrap();
                assert!(report.is_outdated());
            }
        }
    }

    /// A check during which the program ends.
    #[derive(Debug)]
    struct Overtaken(Window);

    impl CheckRule for Overtaken {
        fn descriptor(&self) -> ComponentDescriptor {
            LooseEnds.descriptor()
        }

        fn check(&self, _project: &Project, report: &mut Report<'_>) {
            assert!(!report.is_outdated());
            self.0.lock().unwrap().take();
            assert!(report.is_outdated());
        }
    }

    #[test]
    fn a_newer_project_ends_the_run_and_only_the_newest_is_checked() {
        let last = Arc::new(Project::default());
        let (sender, waiting) = mpsc::channel();
        let (done, checked) = mpsc::channel();
        sender.send(Arc::default()).unwrap();
        let window = Arc::new(Mutex::new(Some(sender)));
        let rule = Interrupted {
            window: Arc::clone(&window),
            last: Arc::clone(&last),
            has_run: Cell::new(false),
        };
        thread::scope(|scope| {
            scope.spawn(move || work(&PlanCheck::new(vec![Box::new(rule)]), &waiting, &done));
            let Ok(Message::Checked(project, _)) = checked.recv() else {
                panic!("nothing is checked");
            };
            assert!(Arc::ptr_eq(&project, &last));
            window.lock().unwrap().take();
        });
    }

    #[test]
    fn the_end_of_the_program_ends_the_run() {
        let (sender, waiting) = mpsc::channel();
        let (done, checked) = mpsc::channel();
        sender.send(Arc::default()).unwrap();
        let rule = Overtaken(Arc::new(Mutex::new(Some(sender))));
        work(&PlanCheck::new(vec![Box::new(rule)]), &waiting, &done);
        drop(done);
        assert!(checked.recv().is_err());
    }
}
