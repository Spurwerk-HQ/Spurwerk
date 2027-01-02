// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the fuzz target checks.

use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::GeometryFault;
use spwk_catalogue::api::SetFault;

use crate::derivation::derive_geometry;
use crate::import;
use crate::published;

/// Whether the data set in `json` is still the same after writing and reading it again. Content
/// that is refused passes too.
#[must_use]
pub fn survives_writing(json: &[u8]) -> bool {
    if let Ok((import, order)) = import::read(json) {
        let written = import::write(&import, order);
        return written.is_ok_and(|written| import::read(&written) == Ok((import, order)));
    }
    let Ok(set) = published::read_published(json) else {
        return true;
    };
    let written = published::write_published(&set);
    written.is_ok_and(|written| published::read_published(&written) == Ok(set))
}

/// Whether a Catalogue offers every article of the import in `json`, and the geometry derived for
/// our own data set in it belongs to its measures. Content that is refused passes too.
#[must_use]
pub fn can_be_planned_with(json: &[u8]) -> bool {
    if let Ok((import, _)) = import::read(json) {
        let count = import.articles().count();
        let catalogue = Catalogue::of(vec![Arc::new(import)]);
        return catalogue.articles().count() == count;
    }
    let Ok(derived) = derive_geometry(json) else {
        return true;
    };
    let is_foreign = |fault: &SetFault| {
        let SetFault::Geometry { fault, .. } = fault else {
            return false;
        };
        matches!(
            fault,
            GeometryFault::NotDerivable(_) | GeometryFault::NotDerived
        )
    };
    let set = published::read_published(&derived);
    set.is_ok_and(|set| !set.faults().iter().any(is_foreign))
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMPORTED: &[u8] = include_bytes!("../../../fuzz/corpus/catalogue/imported.json");
    const PUBLISHED: [&[u8]; 3] = [
        include_bytes!("../../../fuzz/corpus/catalogue/published.json"),
        include_bytes!("../../../fuzz/corpus/catalogue/turntables.json"),
        include_bytes!("../../../fuzz/corpus/catalogue/sources-in-another-order.json"),
    ];
    const WITHOUT_LENGTH: &[u8] =
        include_bytes!("../../../fuzz/corpus/catalogue/bezier-without-length.json");
    const NARROW: &[u8] = include_bytes!("../../../fuzz/corpus/catalogue/gauge-out-of-range.json");

    #[test]
    fn whole_samples_of_the_fuzz_target_are_data_sets() {
        assert!(import::read(IMPORTED).is_ok());
        for published in PUBLISHED {
            assert!(published::read_published(published).is_ok());
            assert!(derive_geometry(published).is_ok());
        }
        for sample in PUBLISHED.into_iter().chain([IMPORTED]) {
            assert!(survives_writing(sample) && can_be_planned_with(sample));
        }
    }

    #[test]
    fn refused_samples_hold_a_value_out_of_range() {
        for (sample, reason) in [
            (WITHOUT_LENGTH, "a coordinate or length is beyond"),
            (NARROW, "holds a value that is not possible"),
        ] {
            let error = import::read(sample).unwrap_err().to_string();
            assert!(error.contains(reason), "{error}");
            assert!(survives_writing(sample) && can_be_planned_with(sample));
        }
    }
}
