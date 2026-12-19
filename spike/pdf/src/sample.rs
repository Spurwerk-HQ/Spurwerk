// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The test page both writers render: one block of each kind that ADR-0013 rule 4 names.
//!
//! Positions are in points from the page's top-left corner, y downwards.

/// Width of an A4 page in points.
pub const PAGE_WIDTH: f32 = 595.276;
/// Height of an A4 page in points.
pub const PAGE_HEIGHT: f32 = 841.89;
/// Left margin in points.
pub const MARGIN: f32 = 72.0;
/// Size of body text in points.
pub const BODY_SIZE: f32 = 11.0;
/// Distance between the baselines of body lines in points.
pub const LINE_PITCH: f32 = 18.0;
/// Width of drawn lines in points.
pub const RULE_WIDTH: f32 = 0.75;
/// Width of the tracks in the figure in points.
pub const TRACK_WIDTH: f32 = 2.5;

/// The document title, written to the metadata and shown as the window title.
pub const TITLE: &str = "Spurwerk PDF spike: parts list of a station throat";
/// The document language (BCP 47).
pub const LANG: &str = "en-GB";
/// The footer, drawn as a pagination artifact.
pub const FOOTER: &str = "Page 1 of 1";

/// One block of the test page.
pub enum Block {
    /// A heading of the given level; `y` is its baseline.
    Heading { level: u16, size: f32, text: &'static str, y: f32 },
    /// A paragraph of one line; `y` is its baseline.
    Paragraph { text: &'static str, y: f32 },
    /// An ordered list; `y` is the baseline of its first item.
    List { items: &'static [&'static str], y: f32 },
    /// A table with one header row; `y` is the baseline of the header row.
    Table { columns: &'static [f32], header: &'static [&'static str], rows: &'static [[&'static str; 3]], y: f32 },
    /// A vector drawing with an alternative text; `y` is its top edge.
    Figure { alt: &'static str, width: f32, height: f32, y: f32 },
}

/// The blocks of the test page in reading order.
pub fn blocks() -> [Block; 7] {
    [
        Block::Heading { level: 1, size: 20.0, text: "Parts list: station throat", y: 96.0 },
        Block::Paragraph {
            text: "Spurwerk writes this page to check PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF.",
            y: 128.0,
        },
        Block::Heading { level: 2, size: 14.0, text: "Turnouts in order of laying", y: 168.0 },
        Block::List {
            items: &[
                "Left turnout, 15 degrees, at the platform end",
                "Right turnout, 15 degrees, into the goods yard",
                "Crossing, 15 degrees, between the main lines",
            ],
            y: 194.0,
        },
        Block::Heading { level: 2, size: 14.0, text: "Quantities", y: 270.0 },
        Block::Table { columns: &[MARGIN, 170.0, 420.0], header: &TABLE_HEADER, rows: &TABLE_ROWS, y: 296.0 },
        Block::Figure {
            alt: "Track diagram of a left turnout: the straight track runs from left to right, \
                  and the diverging track leaves it upwards to the right at 15 degrees.",
            width: 300.0,
            height: 90.0,
            y: 380.0,
        },
    ]
}

/// The tracks of the figure as line segments `(x1, y1, x2, y2)`, relative to its top-left corner.
pub fn figure_tracks(width: f32, height: f32) -> [(f32, f32, f32, f32); 2] {
    let switch_x = width * 0.25;
    let rise = (width - switch_x) * 15.0_f32.to_radians().tan();
    [(0.0, height, width, height), (switch_x, height, width, height - rise)]
}

/// The baseline of the footer.
pub const FOOTER_Y: f32 = PAGE_HEIGHT - 48.0;

/// The header row of the quantities table.
const TABLE_HEADER: [&str; 3] = ["Article", "Description", "Quantity"];
/// The data rows of the quantities table.
const TABLE_ROWS: [[&str; 3]; 2] =
    [["4711", "Turnout left, 15 degrees", "2"], ["4712", "Turnout right, 15 degrees", "1"]];

/// The quantities table as CSV (RFC 4180: CRLF line ends, fields with a comma in quotes).
pub fn table_csv() -> String {
    std::iter::once(TABLE_HEADER)
        .chain(TABLE_ROWS)
        .map(|row| {
            row.iter()
                .map(|field| if field.contains(',') { format!("\"{field}\"") } else { (*field).to_owned() })
                .collect::<Vec<_>>()
                .join(",")
        })
        .map(|line| line + "\r\n")
        .collect()
}
