// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! All checks of a Project together.

use spwk_project::api::Project;

use crate::finding::Finding;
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

    /// What all rules find in `project`, the worst first and otherwise in the order of the rules.
    #[must_use]
    pub fn findings(&self, project: &Project) -> Vec<Finding> {
        let mut findings = Vec::new();
        for rule in &self.rules {
            rule.check(project, &mut findings);
        }
        findings.sort_by_key(|finding| finding.severity);
        findings
    }
}
