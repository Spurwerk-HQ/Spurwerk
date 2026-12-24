// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The exporters that this build holds.

use spwk_export_lists::api::PartsCsv;
use spwk_export_lists::api::PartsJson;
use spwk_ports_interchange::api::Exporter;

/// The exporters in the order in which the user sees them.
pub(crate) fn built_in() -> Vec<Box<dyn Exporter>> {
    vec![Box::new(PartsCsv), Box::new(PartsJson)]
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_exporter_has_an_id_of_its_own() {
        let exporters = built_in();
        let ids = exporters
            .iter()
            .map(|one| one.descriptor().component.id.as_str());
        assert_eq!(ids.collect::<BTreeSet<_>>().len(), exporters.len());
    }
}
