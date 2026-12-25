// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Markers of what an imported layout has and the Project cannot show (R-IO-8a).

use std::sync::Arc;

use glam::DVec2;

use crate::piece::ImportedAs;

/// The place of an object that the file of another program only names.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    /// The place.
    pub at: DVec2,
    /// What the file says about the object.
    pub imported_as: Arc<ImportedAs>,
}

impl Marker {
    /// What the file calls the object, such as "WinTrack 943".
    #[must_use]
    pub fn words(&self) -> String {
        let own = &*self.imported_as;
        let words = [&own.tool, &own.brand, &own.number, &own.name];
        let words = words.map(|word| word.trim()).into_iter();
        let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
        words.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;

    use super::*;
    use crate::drawing_object::DrawingShape;

    fn tree(at: DVec2) -> Marker {
        Marker {
            at,
            imported_as: Arc::new(ImportedAs {
                tool: "WinTrack".to_owned(),
                brand: String::new(),
                number: " ".to_owned(),
                name: "943".to_owned(),
            }),
        }
    }

    #[test]
    fn a_marker_is_called_what_the_file_says() {
        assert_eq!(tree(DVec2::ZERO).words(), "WinTrack 943");
    }

    #[test]
    fn a_marker_is_a_place_that_moves() {
        let marker = DrawingShape::Marker(tree(DVec2::new(10.0, 0.0)));
        assert!(marker.is_valid());
        assert_eq!(marker.points(), [DVec2::new(10.0, 0.0)]);
        assert_eq!(
            marker.lines(Length::from_millimetres(0.1)),
            Vec::<Vec<DVec2>>::new()
        );
        let movement = Placement::new(DVec2::new(0.0, 5.0), Angle::QUARTER_TURN);
        let moved = marker.placed(movement).start().position;
        assert!(moved.distance(DVec2::new(0.0, 15.0)) < 1e-9, "{moved}");
        assert!(!DrawingShape::Marker(tree(DVec2::NAN)).is_valid());
    }
}
