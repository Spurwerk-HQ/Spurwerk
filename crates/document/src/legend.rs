// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the lines and marks of a drawing mean.

use crate::drawing::Drawing;
use crate::page::PageFormat;
use crate::text::Text;

/// What a line or a mark in a drawing means.
#[derive(Clone, Debug, PartialEq)]
pub struct LegendEntry {
    /// The line or the mark, in an area of [`LEGEND_SAMPLE`](crate::page::LEGEND_SAMPLE).
    pub sample: Drawing,
    /// What it means.
    pub meaning: Text,
    /// How much room the meaning gets.
    pub width: LegendWidth,
}

/// The room for an entry of a legend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegendWidth {
    /// A column, beside other entries.
    #[default]
    Column,
    /// The whole width, for words that must not be cut off.
    Row,
}

impl PageFormat {
    /// The entries of `legend` that stand side by side, row by row.
    #[must_use]
    pub fn legend_rows(self, legend: &[LegendEntry]) -> Vec<&[LegendEntry]> {
        let alike = legend.chunk_by(|one, other| one.width == other.width);
        let rows = alike.flat_map(|entries| {
            let in_columns = entries
                .first()
                .is_some_and(|entry| entry.width == LegendWidth::Column);
            let columns = if in_columns { self.legend_columns() } else { 1 };
            entries.chunks(columns)
        });
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::LEGEND_SAMPLE;

    #[test]
    fn long_meanings_have_rows_of_their_own() {
        let entry = |width| LegendEntry {
            sample: Drawing::new(LEGEND_SAMPLE),
            meaning: Text::EMPTY,
            width,
        };
        let mut legend = vec![entry(LegendWidth::Column); 4];
        legend.extend(vec![entry(LegendWidth::Row); 2]);
        let rows = PageFormat::default().legend_rows(&legend);
        let lengths: Vec<_> = rows.iter().map(|row| row.len()).collect();
        assert_eq!(lengths, [3, 1, 1, 1]);
    }
}
