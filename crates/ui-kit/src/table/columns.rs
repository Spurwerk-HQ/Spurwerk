// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How wide the columns of a table are.

use eframe::egui::Rangef;
use flieder_egui::design::metrics;
use spwk_theme::api::LengthToken;

use super::Column;
use crate::kit::Kit;

/// The place of each column from left to right.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Columns {
    ranges: Vec<Rangef>,
}

impl Columns {
    pub(super) fn marker(kit: &Kit) -> f32 {
        kit.length(LengthToken::StrokeSelectionIndicator)
            .max(f32::from(metrics::SELECTION_WIDTH))
    }

    pub(super) fn leading(kit: &Kit) -> f32 {
        Self::marker(kit) + f32::from(metrics::SELECTION_GAP)
    }

    /// Shares `width` among `columns`, less the room of the bar beside a selected row.
    pub(super) fn share(columns: &[Column<'_>], width: Rangef, kit: &Kit) -> Self {
        let start = width.min + Self::leading(kit);
        let shares: f32 = columns.iter().map(|column| column.share).sum();
        let unit = (width.max - start).max(0.0) / shares.max(f32::MIN_POSITIVE);
        let mut left = start;
        let ranges = columns
            .iter()
            .map(|column| {
                let right = left + column.share * unit;
                Rangef::new(std::mem::replace(&mut left, right), right)
            })
            .collect();
        Self { ranges }
    }

    pub(super) fn range(&self, column: usize) -> Rangef {
        self.ranges.get(column).copied().unwrap_or(Rangef::NOTHING)
    }

    /// The column at `x`; the nearest one beside the columns.
    pub(super) fn at(&self, x: f32) -> usize {
        let before = self.ranges.iter().take_while(|range| range.max <= x);
        before.count().min(self.ranges.len().saturating_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::Platform;
    use crate::table::ColumnKind;
    use crate::test_kit::kit;

    #[test]
    fn columns_share_the_width() {
        let column = |share| Column {
            title: "",
            kind: ColumnKind::Text,
            share,
        };
        let kit = kit(Platform::Windows);
        let bar = f32::from(metrics::SELECTION_WIDTH + metrics::SELECTION_GAP);
        assert_eq!(Columns::marker(&kit), 4.0);
        let width = Rangef::new(10.0, 310.0 + bar);
        let columns = Columns::share(&[column(2.0), column(1.0)], width, &kit);
        assert!((columns.range(0).span() - 200.0).abs() < 1e-3);
        assert!((columns.range(1).max - width.max).abs() < 1e-3);
        assert_eq!(columns.at(0.0), 0);
        assert_eq!(columns.at(250.0), 1);
        assert_eq!(columns.at(1000.0), 1);
    }
}
