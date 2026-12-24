// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a run of the checks collects.

use std::fmt::Debug;
use std::fmt::Formatter;

use crate::finding::Finding;

/// Takes what a check finds, and tells it when nobody waits for that any more.
pub struct Report<'a> {
    findings: Vec<Finding>,
    is_outdated: &'a dyn Fn() -> bool,
}

impl<'a> Report<'a> {
    /// An empty report, which `is_outdated` says to give up once a newer Project waits.
    pub const fn new(is_outdated: &'a dyn Fn() -> bool) -> Self {
        Self {
            findings: Vec::new(),
            is_outdated,
        }
    }

    /// Adds a finding.
    pub fn add(&mut self, finding: Finding) {
        self.findings.push(finding);
    }

    /// Whether the check may stop, since its findings are thrown away. A check that takes long asks
    /// this often.
    #[must_use]
    pub fn is_outdated(&self) -> bool {
        (self.is_outdated)()
    }

    /// What was found, in the order in which it was added.
    #[must_use]
    pub fn into_findings(self) -> Vec<Finding> {
        self.findings
    }
}

impl Debug for Report<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Report")
            .field("findings", &self.findings)
            .finish_non_exhaustive()
    }
}
