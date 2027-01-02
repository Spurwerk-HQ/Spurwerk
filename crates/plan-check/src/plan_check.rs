// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! All checks of a Project together.

use spwk_project::api::Project;

use crate::finding::Finding;
use crate::report::Report;
use crate::rule::CheckRule;

/// The checks that are switched on.
#[derive(Debug)]
pub struct PlanCheck {
    rules: Vec<Box<dyn CheckRule>>,
}

impl PlanCheck {
    /// Checks with `rules`.
    #[must_use]
    pub const fn new(rules: Vec<Box<dyn CheckRule>>) -> Self {
        Self { rules }
    }

    /// What all rules find in `project`, the worst first and otherwise in the order of the rules, or
    /// `None` once `is_outdated` says that a newer Project waits.
    #[must_use]
    pub fn findings(
        &self,
        project: &Project,
        is_outdated: &dyn Fn() -> bool,
    ) -> Option<Vec<Finding>> {
        let mut findings = Vec::new();
        for rule in &self.rules {
            let mut report = Report::new(is_outdated);
            rule.check(project, &mut report);
            if report.is_outdated() {
                return None;
            }
            findings.extend(report.into_findings());
        }
        findings.sort_by_key(|finding| finding.severity);
        Some(findings)
    }
}
