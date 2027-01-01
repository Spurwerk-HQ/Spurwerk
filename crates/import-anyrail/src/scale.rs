// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scale of a part by the name that its library uses.

use spwk_catalogue::api::NominalSize;
use spwk_shared_kernel::api::Scale;
use spwk_shared_kernel::api::shortened;

/// Names that no standard has, with the number behind the colon.
const OTHER_NAMES: [(&str, f64); 3] = [("1", 32.0), ("00", 76.2), ("G", 22.5)];

/// The most characters of a name that count, since many parts may share one.
pub(crate) const LONGEST_NAME: usize = 100;

/// The scale with this name. A small letter behind the name of a scale tells a narrow gauge, with
/// or without a number, as in H0e and H0n3.
pub(crate) fn scale(name: &str) -> Option<Scale> {
    let name = shortened(name, LONGEST_NAME);
    named(name).or_else(|| {
        let without_number = name.trim_end_matches(|letter: char| letter.is_ascii_digit());
        let is_narrow = |letter: char| letter.is_ascii_lowercase();
        named(without_number.strip_suffix(is_narrow)?)
    })
}

fn named(name: &str) -> Option<Scale> {
    let mut sizes = NominalSize::all();
    let size = sizes.find(|size| size.name() == name);
    size.and_then(NominalSize::scale).or_else(|| {
        let mut others = OTHER_NAMES.iter();
        let (_, ratio) = others.find(|(other, _)| *other == name)?;
        Scale::new(*ratio)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_tells_the_scale_with_and_without_a_narrow_gauge() {
        for (name, ratio) in [
            ("H0", Some(87.0)),
            ("H0e", Some(87.0)),
            ("H0n3", Some(87.0)),
            ("N", Some(160.0)),
            ("0", Some(45.0)),
            ("00", Some(76.2)),
            ("I", Some(32.0)),
            ("G", Some(22.5)),
            ("H0en", None),
            ("XY", None),
            ("e", None),
            ("", None),
        ] {
            assert_eq!(scale(name).map(Scale::ratio), ratio, "{name}");
        }
    }

    #[test]
    fn only_the_beginning_of_a_long_name_counts() {
        let long = |digits: usize| scale(&format!("H0e{}x", "3".repeat(digits)));
        assert_eq!(long(96), None);
        assert_eq!(long(97).map(Scale::ratio), Some(87.0));
    }
}
