// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The structure that a file carries beside its marks.

use glam::DVec2;
use spwk_document::api::ListKind;

/// An element by its place in [`Layout::elements`](crate::layout::Layout::elements).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ElementId(pub(crate) usize);

impl ElementId {
    /// The document itself, which every other element lies in.
    pub const ROOT: Self = Self(0);

    /// The place in the list of the elements.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// A part of the structure. The elements stand in reading order, each after its parent.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// What it is.
    pub role: Role,
    /// The element that it lies in; only the document has none.
    pub parent: Option<ElementId>,
}

/// What an element is to its reader.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Role {
    /// The whole document.
    Document,
    /// A heading with its level, from 1.
    Heading(u16),
    /// Running text.
    Paragraph,
    /// A list.
    List(ListKind),
    /// An item of a list.
    ListItem,
    /// The number or the mark of an item.
    ListLabel,
    /// The text of an item.
    ListBody,
    /// A table.
    Table,
    /// A row of a table.
    TableRow,
    /// A cell of the header row, which names its column.
    TableHeading,
    /// Another cell.
    TableCell,
    /// A drawing.
    Figure {
        /// What someone hears who does not see it.
        alternative: String,
        /// Its top left corner on its page in millimetres.
        at: DVec2,
        /// Its width and height in millimetres.
        size: DVec2,
    },
}
