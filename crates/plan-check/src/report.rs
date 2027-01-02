// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a run of the checks collects.

use std::fmt::Debug;
use std::fmt::Formatter;

use spwk_shared_kernel::api::MessageId;

use crate::finding::Finding;

/// Takes what a check finds, and tells it when it may stop.
///
/// It keeps [`Self::MOST_FINDINGS`] findings and adds one that says so if there are more.
pub struct Report<'a> {
    findings: Vec<Finding>,
    /// Stands for the findings beyond the limit, at the place of the first of them.
    left_out: Option<Finding>,
    is_outdated: &'a dyn Fn() -> bool,
}

impl<'a> Report<'a> {
    /// The most findings that a check can report one by one.
    pub const MOST_FINDINGS: usize = 10_000;

    /// An empty report, which `is_outdated` says to give up once a newer Project waits.
    pub const fn new(is_outdated: &'a dyn Fn() -> bool) -> Self {
        Self {
            findings: Vec::new(),
            left_out: None,
            is_outdated,
        }
    }

    /// Adds a finding.
    pub fn add(&mut self, finding: Finding) {
        if self.findings.len() < Self::MOST_FINDINGS {
            self.findings.push(finding);
        } else if self.left_out.is_none() {
            self.left_out = Some(Finding {
                message: MessageId::new("finding-more"),
                lengths: Vec::new(),
                other: None,
                ..finding
            });
        }
    }

    /// Whether the check may stop, since its findings are thrown away. A check that takes long asks
    /// this often, also while it looks at one piece.
    #[must_use]
    pub fn is_outdated(&self) -> bool {
        (self.is_outdated)()
    }

    /// What was found, in the order in which it was added.
    #[must_use]
    pub fn into_findings(self) -> Vec<Finding> {
        let mut findings = self.findings;
        findings.extend(self.left_out);
        findings
    }
}

impl Debug for Report<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Report")
            .field("findings", &self.findings)
            .field("left_out", &self.left_out)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_ports_component::api::ComponentId;
    use spwk_shared_kernel::api::Length;
    use spwk_shared_kernel::api::ObjectId;

    use super::*;
    use crate::finding::Severity;

    #[test]
    fn a_full_report_says_that_there_is_more() {
        let finding = Finding {
            rule: ComponentId::new("check"),
            severity: Severity::Warning,
            message: MessageId::new("finding-gap"),
            lengths: vec![("gap", Length::ZERO)],
            piece: ObjectId::FIRST,
            other: Some(ObjectId::FIRST),
            place: DVec2::X,
        };
        let mut report = Report::new(&|| false);
        for _ in 0..Report::MOST_FINDINGS {
            report.add(finding.clone());
        }
        report.add(Finding {
            place: DVec2::Y,
            ..finding.clone()
        });
        report.add(finding.clone());
        let findings = report.into_findings();
        assert_eq!(findings.len(), Report::MOST_FINDINGS + 1);
        let more = Finding {
            message: MessageId::new("finding-more"),
            lengths: Vec::new(),
            other: None,
            place: DVec2::Y,
            ..finding
        };
        assert_eq!(findings.last(), Some(&more));
    }
}
