// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scales that parameter files name.

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

/// The names of XTrackCAD 5.3.1 with their ratio and the gauge in millimetres.
const SCALES: [(&str, f64, f64); 45] = [
    ("T", 450.0, 3.2),
    ("Z", 220.0, 6.5),
    ("N", 160.0, 9.0),
    ("Nn3", 160.0, 6.5),
    ("Nm", 160.0, 6.5),
    ("N(JP)", 150.0, 9.0),
    ("N(UK)", 148.0, 9.0),
    ("TT", 120.0, 12.0),
    ("TTn3.5", 120.0, 9.0),
    ("TTi", 120.0, 4.5),
    ("HO", 87.1, 16.5),
    ("HOn3.5", 87.1, 12.0),
    ("HOm", 87.1, 12.0),
    ("HOn3", 87.1, 10.5),
    ("HOn30", 87.1, 9.0),
    ("HOe", 87.1, 9.0),
    ("HOn2", 87.1, 7.0),
    ("HOf", 87.1, 6.5),
    ("OO", 76.2, 16.5),
    ("EM", 76.2, 18.2),
    ("P4", 76.2, 18.83),
    ("OO9", 76.2, 9.0),
    ("S", 64.0, 22.2),
    ("Sn3.5", 64.0, 16.5),
    ("Sn3", 64.0, 14.3),
    ("O55", 55.0, 26.0),
    ("O", 48.0, 31.75),
    ("On3", 48.0, 19.05),
    ("On30", 48.0, 16.5),
    ("O(EU)", 45.0, 32.0),
    ("Oe(EU)", 45.0, 16.5),
    ("On14mm", 43.5, 14.0),
    ("On16.5", 43.5, 16.5),
    ("LEGO", 38.0, 37.5),
    ("1", 32.0, 45.0),
    ("1/32", 32.0, 45.0),
    ("A", 29.0, 45.0),
    ("G", 22.5, 45.0),
    ("Gn15", 22.5, 16.5),
    ("F", 20.32, 70.64),
    ("Fn3", 20.32, 45.0),
    ("5\"", 11.3, 127.0),
    ("RMC", 10.0, 139.7),
    ("7-1/4\"", 8.0, 184.15),
    ("7-1/2\"", 8.0, 190.5),
];

/// The scale and the gauge that a parameter file calls `name`, or `None` if it is not known.
pub(crate) fn scale(name: &str) -> Option<(Scale, Length)> {
    let known = SCALES.iter().find(|(known, _, _)| *known == name);
    let (_, ratio, gauge) = known?;
    Some((Scale::new(*ratio)?, Length::from_millimetres(*gauge)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_a_scale_and_a_gauge() {
        for (name, ratio, gauge) in SCALES {
            let expected = (Scale::new(ratio).unwrap(), Length::from_millimetres(gauge));
            assert_eq!(scale(name), Some(expected), "{name}");
        }
        assert_eq!(scale("*"), None);
        assert_eq!(scale("ho"), None);
    }
}
