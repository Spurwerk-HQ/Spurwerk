// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tables that break over pages and repeat their header row.

use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_theme::api::PrintText;

use crate::element::Role;
use crate::flow::Flow;
use crate::flow::Room;
use crate::font;
use crate::layout::Artifact;
use crate::layout::Owner;

/// The space between two columns in millimetres.
const COLUMN_GAP: f64 = 4.0;
/// The space between the header row and its line, and below that, in millimetres.
const RULE_GAP: f64 = 1.0;

/// A column on the page.
struct Column {
    /// Its left edge in millimetres from the margin.
    x: f64,
    width: f64,
    /// Whether its cells end at its right edge.
    side: Side,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Leading,
    Trailing,
}

/// A row with the lines of each of its cells.
struct Row {
    cells: Vec<Vec<String>>,
}

impl Row {
    fn line_count(&self) -> usize {
        self.cells.iter().map(Vec::len).max().unwrap_or_default()
    }

    fn height(&self) -> f64 {
        count(self.line_count()) * font::line_height(PrintText::Body)
    }
}

impl Flow<'_> {
    pub(crate) fn table(&mut self, table: &Table) {
        let headings: Vec<_> = table
            .columns()
            .iter()
            .map(|column| self.wording.words(column.heading()))
            .collect();
        let rows: Vec<Vec<_>> = table
            .rows()
            .iter()
            .map(|row| row.iter().map(|cell| self.wording.words(cell)).collect())
            .collect();
        let columns = self.columns(table, &headings, &rows);
        let header = self.row(&headings, &columns, |_| PrintText::TableHeading);
        self.within(Role::Table, |flow, _| {
            let first = rows.first().map(|row| flow.row(row, &columns, cell_style));
            let first = first.map_or(0.0, |row| row.height());
            flow.make_room(header.height() + 2.0 * RULE_GAP + first);
            flow.within(Role::TableRow, |flow, _| {
                flow.header(&header, &columns, HeaderUse::First);
            });
            for row in &rows {
                let row = flow.row(row, &columns, cell_style);
                flow.within(Role::TableRow, |flow, _| {
                    flow.cells(&row, &columns, &header);
                });
            }
        });
        self.end_block();
    }

    /// The columns with the width that their cells need, the widest texts narrower if they must.
    fn columns(&self, table: &Table, headings: &[String], rows: &[Vec<String>]) -> Vec<Column> {
        let sides: Vec<_> = table
            .columns()
            .iter()
            .map(|column| match column {
                TableColumn::Text(_) => Side::Leading,
                TableColumn::Number(_) => Side::Trailing,
            })
            .collect();
        let needed = sides.iter().zip(headings).enumerate();
        let needed = needed.map(|(index, (side, heading))| {
            let heading = self.fonts.width(heading, PrintText::TableHeading);
            let cells = rows.iter().filter_map(|row| row.get(index));
            let cells = cells.map(|cell| self.fonts.width(cell, side_style(*side)));
            cells.fold(heading, f64::max)
        });
        let gaps = COLUMN_GAP * count(sides.len().saturating_sub(1));
        let widths = fit(needed.collect(), self.width() - gaps);
        let mut x = 0.0;
        let columns = widths.into_iter().zip(sides).map(|(width, side)| {
            let column = Column { x, width, side };
            x += width + COLUMN_GAP;
            column
        });
        columns.collect()
    }

    fn row(
        &self,
        cells: &[String],
        columns: &[Column],
        style: impl Fn(&Column) -> PrintText,
    ) -> Row {
        let cells = cells.iter().zip(columns);
        let cells = cells.map(|(cell, column)| {
            // The width was measured with other roundings than those of the lines.
            let width = column.width + RULE_GAP / 100.0;
            self.fonts.lines(cell, style(column), width)
        });
        Row {
            cells: cells.collect(),
        }
    }

    fn header(&mut self, header: &Row, columns: &[Column], used: HeaderUse) {
        let style = PrintText::TableHeading;
        for (lines, column) in header.cells.iter().zip(columns) {
            let owner = match used {
                HeaderUse::First => Owner::Element(self.element(Role::TableHeading)),
                HeaderUse::Repeated => Owner::Artifact(Artifact::Pagination),
            };
            for line in lines {
                self.cell_line(line.clone(), style, column, owner);
                self.skip(font::line_height(style));
            }
            // The next cell begins at the top of the row again.
            self.skip(-font::line_height(style) * count(lines.len()));
        }
        self.skip(header.height() + RULE_GAP);
        self.rule();
        self.skip(RULE_GAP);
    }

    fn cells(&mut self, row: &Row, columns: &[Column], header: &Row) {
        let owners: Vec<_> = row
            .cells
            .iter()
            .map(|_| Owner::Element(self.element(Role::TableCell)))
            .collect();
        if self.make_room(row.height()) == Room::NewPage {
            self.header(header, columns, HeaderUse::Repeated);
        }
        for index in 0..row.line_count() {
            // A row that is higher than a page goes on on the next one.
            if self.make_room(font::line_height(PrintText::Body)) == Room::NewPage {
                self.header(header, columns, HeaderUse::Repeated);
            }
            for ((lines, column), owner) in row.cells.iter().zip(columns).zip(&owners) {
                if let Some(line) = lines.get(index) {
                    self.cell_line(line.clone(), cell_style(column), column, *owner);
                }
            }
            self.skip(font::line_height(PrintText::Body));
        }
    }

    fn cell_line(&mut self, line: String, style: PrintText, column: &Column, owner: Owner) {
        let x = match column.side {
            Side::Leading => column.x,
            Side::Trailing => column.x + column.width - self.fonts.width(line.trim_end(), style),
        };
        self.write(line, style, x, owner);
    }
}

/// Whether a header row is the one of the structure.
#[derive(Clone, Copy)]
enum HeaderUse {
    First,
    /// It only stands on a further page again.
    Repeated,
}

const fn side_style(side: Side) -> PrintText {
    match side {
        Side::Leading => PrintText::Body,
        Side::Trailing => PrintText::Number,
    }
}

const fn cell_style(column: &Column) -> PrintText {
    side_style(column.side)
}

fn count(things: usize) -> f64 {
    u32::try_from(things).map_or(f64::from(u32::MAX), f64::from)
}

/// Makes the widest columns narrower, all to the same width, until all together fit into `room`.
fn fit(widths: Vec<f64>, room: f64) -> Vec<f64> {
    let mut sorted = widths.clone();
    sorted.sort_by(f64::total_cmp);
    let mut left = room;
    let mut limit = f64::INFINITY;
    for (index, width) in sorted.iter().enumerate() {
        let share = left / count(sorted.len() - index);
        if *width > share {
            limit = share;
            break;
        }
        left -= width;
    }
    widths.into_iter().map(|width| width.min(limit)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_widest_columns_give_way() {
        assert_eq!(fit(vec![10.0, 20.0], 100.0), [10.0, 20.0]);
        assert_eq!(fit(vec![10.0, 90.0, 60.0], 90.0), [10.0, 40.0, 40.0]);
        assert_eq!(fit(vec![10.0, 90.0, 30.0], 90.0), [10.0, 50.0, 30.0]);
        assert_eq!(fit(Vec::new(), 90.0), [0.0; 0]);
    }
}
