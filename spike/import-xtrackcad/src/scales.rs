// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

const MM_PER_INCH: f64 = 25.4;

/// A scale with its gauge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    /// The denominator, such as 87.1.
    pub ratio: f64,
    /// The distance between the rails on the layout.
    pub gauge_mm: f64,
}

/// The scales by the names that layouts use.
///
/// A layout only names its scale. The values come from the scale file of the user's own
/// installation (`xtrkcad.xtq`); without it, scale and gauge stay unknown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScaleTable {
    scales: BTreeMap<String, Scale>,
}

impl ScaleTable {
    /// Reads the `SCALE <name>, <ratio>, <gauge in inches>` records and passes over all others.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        Self { scales: text.lines().filter_map(scale_record).collect() }
    }

    /// Finds a scale by its name in a layout.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<Scale> {
        self.scales.get(name).copied()
    }
}

fn scale_record(line: &str) -> Option<(String, Scale)> {
    let mut fields = line.strip_prefix("SCALE ")?.split(',').map(str::trim);
    let name = fields.next()?.to_owned();
    let ratio = positive(fields.next()?)?;
    let gauge_mm = positive(fields.next()?)? * MM_PER_INCH;
    Some((name, Scale { ratio, gauge_mm }))
}

fn positive(text: &str) -> Option<f64> {
    text.parse().ok().filter(|number: &f64| number.is_finite() && *number > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_scales_and_passes_over_other_records() {
        let table = ScaleTable::parse("SCALE X, 100.0, 0.5\n\t1,2,3\nSCALE Bad, 0, 1\nSCALEFIT A");
        assert_eq!(table.get("X"), Some(Scale { ratio: 100.0, gauge_mm: 12.7 }));
        assert_eq!(table.get("Bad"), None);
    }
}
