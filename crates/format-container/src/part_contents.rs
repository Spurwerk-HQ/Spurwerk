// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the parts of an opened container hold.

use std::collections::BTreeMap;

use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;

/// The JSON of a part, or why it cannot be read.
pub(crate) type Content = Result<Vec<u8>, PartProblem>;

/// The JSON of the parts of the core in the schema versions that the program writes, or as it is
/// where a newer program wrote it.
#[derive(Clone, Debug, Default)]
pub struct PartContents {
    contents: BTreeMap<PartName, Content>,
    newer: Vec<PartName>,
}

impl PartContents {
    /// The number of parts, damaged ones included.
    pub(crate) fn count(&self) -> usize {
        self.contents.len()
    }

    /// Whether a newer program wrote one of the parts.
    pub(crate) const fn has_newer(&self) -> bool {
        !self.newer.is_empty()
    }

    pub(crate) fn insert(&mut self, name: PartName, content: Content) {
        self.contents.insert(name, content);
    }

    pub(crate) fn mark_newer(&mut self, name: PartName) {
        self.newer.push(name);
    }

    /// What `read` makes of the part `name`, or `None` with a report why there is nothing.
    pub fn read_part<T, E>(
        &self,
        name: PartName,
        reports: &mut Vec<PartReport>,
        read: impl FnOnce(&[u8]) -> Result<T, E>,
    ) -> Option<T> {
        let problem = match self.contents.get(&name) {
            Some(Ok(json)) => match read(json) {
                Ok(part) => return Some(part),
                Err(_) if self.newer.contains(&name) => PartProblem::Newer,
                Err(_) => PartProblem::Damaged,
            },
            Some(Err(problem)) => *problem,
            None => PartProblem::Damaged,
        };
        reports.push(PartReport {
            part: name,
            problem,
        });
        None
    }
}
