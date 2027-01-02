// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much there is to draw, and figures that become one object.

use std::iter;
use std::sync::Arc;

use spwk_track::api::DrawingShape;
use spwk_track::api::Group;
use spwk_track::api::ImportedAs;
use spwk_track::api::NewDrawing;
use spwk_track::api::Purpose;

/// How many figures and curves a shape has, as
/// [`ImportedLayout::MOST_DRAWN`](crate::api::ImportedLayout::MOST_DRAWN) counts them.
#[must_use]
pub fn drawn_size(shape: &DrawingShape) -> usize {
    match shape {
        DrawingShape::Path(path) => 1 + path.curves().len(),
        DrawingShape::Group(group) => {
            let figures = group.figures.iter();
            figures.map(|figure| drawn_size(&figure.shape)).sum()
        }
        DrawingShape::Line(_)
        | DrawingShape::Dimension(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Text(_)
        | DrawingShape::Note(_)
        | DrawingShape::Marker(_) => 1,
    }
}

/// Makes the figures one object, or as few as can hold them, which stand for `purpose`.
#[must_use]
pub fn united(
    figures: Vec<NewDrawing>,
    imported_as: Option<&Arc<ImportedAs>>,
    purpose: Purpose,
) -> Vec<NewDrawing> {
    let mut figures = figures.into_iter();
    let groups = iter::from_fn(|| {
        let figures: Vec<_> = figures.by_ref().take(Group::MOST_FIGURES).collect();
        (!figures.is_empty()).then(|| {
            let group = Group {
                figures,
                imported_as: imported_as.cloned(),
            };
            NewDrawing {
                purpose,
                ..DrawingShape::Group(group).into()
            }
        })
    });
    groups.collect()
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Curve;
    use spwk_geometry::api::Pose;
    use spwk_shared_kernel::api::Length;
    use spwk_track::api::DrawingPath;

    use super::*;

    fn curve() -> Curve {
        Curve::straight(Pose::default(), Length::from_millimetres(10.0)).unwrap()
    }

    fn line() -> DrawingShape {
        DrawingShape::Line([curve().start(), curve().end()].map(|end| end.position))
    }

    #[test]
    fn a_group_counts_its_figures_and_their_curves() {
        let path = DrawingPath::new(vec![curve(), curve().reversed()]).unwrap();
        let path = DrawingShape::Path(path);
        assert_eq!([line(), path.clone()].map(|one| drawn_size(&one)), [1, 3]);
        let group = united(vec![line().into(), path.into()], None, Purpose::Sketch);
        assert_eq!(drawn_size(&group[0].shape), 4);
    }

    #[test]
    fn a_group_ends_with_its_last_figure() {
        let sizes = |figures: usize| {
            let figures = vec![line().into(); figures];
            let groups = united(figures, None, Purpose::Building);
            assert!(groups.iter().all(|one| one.purpose == Purpose::Building));
            let sizes = groups.iter().map(|group| drawn_size(&group.shape));
            sizes.collect::<Vec<_>>()
        };
        assert_eq!(sizes(0), []);
        assert_eq!(sizes(10_000), [10_000]);
        assert_eq!(sizes(10_001), [10_000, 1]);
    }
}
