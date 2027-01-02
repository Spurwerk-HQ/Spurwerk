// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tables.

use crate::text::Text;

/// Rows of cells below a header row.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    columns: Vec<TableColumn>,
    rows: Vec<Vec<Text>>,
}

/// A column of a table.
#[derive(Clone, Debug, PartialEq)]
pub enum TableColumn {
    /// Words, which start at the leading edge.
    Text(Text),
    /// Numbers, which end at the trailing edge.
    Number(Text),
}

impl TableColumn {
    /// The text in the header row.
    #[must_use]
    pub const fn heading(&self) -> &Text {
        match self {
            Self::Text(heading) | Self::Number(heading) => heading,
        }
    }
}

impl Table {
    /// A table with `rows`; cells beyond the columns are left out and missing ones are empty.
    #[must_use]
    pub fn new(columns: Vec<TableColumn>, mut rows: Vec<Vec<Text>>) -> Self {
        for row in &mut rows {
            row.resize(columns.len(), Text::EMPTY);
        }
        Self { columns, rows }
    }

    /// The columns.
    #[must_use]
    pub fn columns(&self) -> &[TableColumn] {
        &self.columns
    }

    /// The rows, each with one cell for every column.
    #[must_use]
    pub fn rows(&self) -> &[Vec<Text>] {
        &self.rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_has_a_cell_for_each_column() {
        let columns = vec![
            TableColumn::Text(Text::Plain("Part".to_owned())),
            TableColumn::Number(Text::Plain("Quantity".to_owned())),
        ];
        let one = || Text::Plain("1".to_owned());
        let table = Table::new(columns, vec![vec![], vec![one(); 3]]);
        let expected = [[Text::EMPTY, Text::EMPTY], [one(), one()]];
        assert_eq!(table.rows(), expected);
    }
}
