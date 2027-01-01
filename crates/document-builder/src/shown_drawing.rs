// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A drawing object on a plan on paper.

use spwk_geometry::api::Bounds;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::DrawingObject;
use spwk_track::api::Figure;

use crate::annotation_drawing::readable;

/// A drawing object with those of its figures that a plan shows.
#[derive(Clone, Debug)]
pub(crate) struct ShownDrawing<'a> {
    pub(crate) object: &'a DrawingObject,
    /// The figures, each with its extent in the sizes of the layout.
    figures: Vec<(Figure<'a>, Bounds)>,
    /// The extent of the whole object in the sizes of the layout.
    pub(crate) bounds: Bounds,
}

impl<'a> ShownDrawing<'a> {
    /// The whole of `object`, or `None` if it has no figure.
    pub(crate) fn of(object: &'a DrawingObject) -> Option<Self> {
        let figures = object.figures();
        let figures: Vec<_> = figures
            .map(|figure| (figure, figure.shape.bounds()))
            .collect();
        let bounds = figures.iter().map(|(_, bounds)| *bounds);
        Some(Self {
            object,
            bounds: bounds.reduce(Bounds::union)?,
            figures,
        })
    }

    pub(crate) fn figures(&self) -> impl Iterator<Item = Figure<'a>> {
        self.figures.iter().map(|(figure, _)| *figure)
    }

    /// The extent of the figures on a plan of this scale, where small text is larger than on the
    /// layout.
    pub(crate) fn bounds_at(&self, scale: Scale) -> Bounds {
        let figures = self.figures.iter();
        let bounds = figures.map(|figure| drawn_bounds(figure, scale));
        bounds.reduce(Bounds::union).unwrap_or(self.bounds)
    }

    pub(crate) fn reaches_into(&self, view: Bounds, scale: Scale) -> bool {
        let mut figures = self.figures.iter();
        figures.any(|figure| drawn_bounds(figure, scale).meets(view))
    }

    /// The object with the figures that reach into `view`, or `None` without any.
    pub(crate) fn within(&self, view: Bounds, scale: Scale) -> Option<Self> {
        let figures = self.figures.iter();
        let figures = figures.filter(|figure| drawn_bounds(figure, scale).meets(view));
        let figures: Vec<_> = figures.copied().collect();
        (!figures.is_empty()).then_some(Self { figures, ..*self })
    }
}

fn drawn_bounds((figure, bounds): &(Figure<'_>, Bounds), scale: Scale) -> Bounds {
    readable(figure.shape, scale.ratio()).map_or(*bounds, |shape| shape.bounds())
}
