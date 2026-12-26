// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scales that parameter files name.

use spwk_catalogue::api::is_gauge;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::words::Words;

/// The names of XTrackCAD 5.3.1 with their ratio and the gauge in millimetres.
const SCALES: [(&str, f64, f64); 75] = [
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
    ("DEMO", 160.0, 9.0),
    ("2mm(FS)", 152.0, 9.42),
    ("Sn30", 64.0, 11.9),
    ("Sn2", 64.0, 10.5),
    ("On3.5", 48.0, 22.2),
    ("On2", 48.0, 12.7),
    ("On18", 48.0, 9.0),
    ("P48", 48.0, 29.9),
    ("On3(EU)", 45.0, 19.05),
    ("O(Fine)", 43.5, 31.75),
    ("O(SpecialFine)", 43.5, 31.2),
    ("ScaleSeven", 43.5, 33.0),
    ("1/2(H)", 24.0, 45.0),
    ("2(II)", 22.5, 50.8),
    ("2-1/2\"", 22.5, 63.5),
    ("Fn2", 20.32, 32.0),
    ("Gn3", 20.0, 45.0),
    ("16mm", 19.0, 75.4),
    ("16mmSM45", 19.0, 45.0),
    ("16mmSM32", 19.0, 32.0),
    ("3-1/2\"", 16.0, 88.9),
    ("SE(7/8)45", 13.7, 45.0),
    ("SE(7/8)32", 13.7, 32.0),
    ("2-1/2\"n30", 12.0, 63.5),
    ("3-1/2\"n3", 10.286, 88.9),
    ("5\"n2", 4.8, 127.0),
    ("7-1/4\"n3", 4.8, 184.15),
    ("7-1/2\"n3", 4.8, 190.5),
    ("7-1/4\"n2", 3.2, 184.15),
    ("7-1/2\"n2", 3.2, 190.5),
];

/// The scale and the gauge that a parameter file calls `name`, or `None` if it is not known.
pub(crate) fn scale(name: &str) -> Option<(Scale, Length)> {
    let known = SCALES.iter().find(|(known, _, _)| *known == name);
    let (_, ratio, gauge) = known?;
    Some((Scale::new(*ratio)?, Length::from_millimetres(*gauge)))
}

/// A scale that a parameter file describes itself.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OwnScale {
    pub(crate) name: String,
    pub(crate) scale: Scale,
    pub(crate) gauge: Length,
}

impl OwnScale {
    /// Reads `name, ratio, gauge` with the gauge in inches.
    pub(crate) fn read(line: &str) -> Option<Self> {
        let mut fields = line.split(',').map(str::trim);
        let name = fields.next().filter(|name| !name.is_empty())?;
        let mut number = || Words::new(fields.next()?).number();
        let (ratio, gauge) = (number()?, number()?);
        let gauge = Some(Length::from_inches(gauge)).filter(|gauge| is_gauge(*gauge))?;
        Some(Self {
            name: name.to_owned(),
            scale: Scale::new(ratio)?,
            gauge,
        })
    }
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

    #[test]
    fn a_file_describes_a_scale_in_one_line() {
        let own = OwnScale::read("My narrow, 87.1, 0.5").unwrap();
        assert_eq!(own.name, "My narrow");
        assert_eq!(own.scale, Scale::new(87.1).unwrap());
        assert!((own.gauge.millimetres() - 12.7).abs() < 1e-9);
        for line in ["N", ", 1, 1", "x, 0, 1", "x, 1, -1", "x, 1"] {
            assert_eq!(OwnScale::read(line), None, "{line}");
        }
    }
}
