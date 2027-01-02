// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How many lines a plan on paper can have.

use spwk_document::api::Shape;
use spwk_document::api::Text;

/// The most points of lines and edges and letters of a plan, on all of its pages together. A layout
/// of 5,000 pieces takes a small part of them.
const MOST_POINTS: usize = 2_000_000;

/// How many points of lines and edges and how many letters can still be drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room(usize);

/// There are too many lines for a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NoRoom;

impl Room {
    /// The room of a whole plan.
    pub(crate) const fn for_plan() -> Self {
        Self(MOST_POINTS)
    }

    #[cfg(test)]
    pub(crate) const fn of(points: usize) -> Self {
        Self(points)
    }

    pub(crate) const fn left(self) -> usize {
        self.0
    }

    /// Adds `more` to `shapes` if there is room for it.
    pub(crate) fn draw(
        &mut self,
        more: impl IntoIterator<Item = Shape>,
        shapes: &mut Vec<Shape>,
    ) -> Result<(), NoRoom> {
        for shape in more {
            self.0 = self.0.checked_sub(points(&shape)).ok_or(NoRoom)?;
            shapes.push(shape);
        }
        Ok(())
    }
}

fn points(shape: &Shape) -> usize {
    match shape {
        Shape::Stroke(stroke) => stroke.path.segments.len() + 1,
        Shape::Area(area) => area.edge.segments.len() + 1,
        Shape::Label(label) => match &label.text {
            Text::Plain(text) => text.len(),
            Text::Message(..) | Text::Length(_) | Text::Price(_) => 1,
        },
        Shape::Cutout(cutout) => cutout.shapes.iter().map(points).sum(),
    }
}
