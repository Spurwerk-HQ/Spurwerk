// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user decides for a whole Project.

use std::ops::RangeInclusive;

use spwk_catalogue::api::is_gauge;
use spwk_geometry::api::is_size;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_shared_kernel::api::is_plain_line;
use spwk_track::api::Tolerance;

/// The longest title in characters.
const LONGEST_TITLE: usize = 200;

/// The distance of the dots of the grid until the user sets another one.
const GRID_SPACING: Length = Length::from_millimetres(50.0);

/// How close the dots of the grid can be, and how far apart.
pub const GRID_SPACINGS: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(1_000.0);

/// What can be closed by moving track until the user sets it.
const CLOSING: Tolerance = Tolerance {
    gap: Length::from_millimetres(5.0),
    kink: Angle::from_degrees(5.0),
};

/// The greatest kink that a tolerance can allow; beyond it any two ends would seem to meet.
pub const GREATEST_KINK: Angle = Angle::from_degrees(45.0);

/// The decisions that hold for a whole Project.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectSettings {
    title: String,
    scale: Option<Scale>,
    gauge: Option<Length>,
    minimum_radius: Option<Length>,
    grid_spacing: Length,
    tolerance: Tolerance,
    closing: Tolerance,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            title: String::new(),
            scale: None,
            gauge: None,
            minimum_radius: None,
            grid_spacing: GRID_SPACING,
            tolerance: Tolerance::default(),
            closing: CLOSING,
        }
    }
}

/// Why a setting is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ProjectSettingsError {
    /// The title is too long or no plain line.
    #[error("the title is too long or holds a character that hides or reorders text")]
    Title,
    /// A length is not above zero or outside its range.
    #[error("a length is not above zero or outside its range")]
    Length,
    /// An angle is not above zero or too large.
    #[error("an angle is not above zero or too large")]
    Angle,
}

impl ProjectSettings {
    /// The title of the layout for documents, or an empty one.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The scale of the layout, if it is chosen.
    #[must_use]
    pub const fn scale(&self) -> Option<Scale> {
        self.scale
    }

    /// The gauge of new track, if it is chosen.
    #[must_use]
    pub const fn gauge(&self) -> Option<Length> {
        self.gauge
    }

    /// The smallest radius allowed, if the user set one (R-CHK-1).
    #[must_use]
    pub const fn minimum_radius(&self) -> Option<Length> {
        self.minimum_radius
    }

    /// The distance of the dots that the plan shows as a grid.
    #[must_use]
    pub const fn grid_spacing(&self) -> Length {
        self.grid_spacing
    }

    /// How far two endpoints may differ to be joined.
    #[must_use]
    pub const fn tolerance(&self) -> Tolerance {
        self.tolerance
    }

    /// How far two endpoints may differ to be brought together by moving track.
    #[must_use]
    pub const fn closing(&self) -> Tolerance {
        self.closing
    }

    /// These settings with another title.
    ///
    /// # Errors
    ///
    /// Returns an error if the title has more than 200 characters or is no plain line.
    pub fn with_title(self, title: String) -> Result<Self, ProjectSettingsError> {
        if !is_plain_line(&title, LONGEST_TITLE) {
            return Err(ProjectSettingsError::Title);
        }
        Ok(Self { title, ..self })
    }

    /// These settings with another scale.
    #[must_use]
    pub fn with_scale(self, scale: Option<Scale>) -> Self {
        Self { scale, ..self }
    }

    /// These settings with another gauge.
    ///
    /// # Errors
    ///
    /// Returns an error if track cannot have the gauge.
    pub fn with_gauge(self, gauge: Option<Length>) -> Result<Self, ProjectSettingsError> {
        if !gauge.is_none_or(is_gauge) {
            return Err(ProjectSettingsError::Length);
        }
        Ok(Self { gauge, ..self })
    }

    /// These settings with another smallest radius.
    ///
    /// # Errors
    ///
    /// Returns an error if the radius is not above zero or beyond reach.
    pub fn with_minimum_radius(
        self,
        minimum_radius: Option<Length>,
    ) -> Result<Self, ProjectSettingsError> {
        let minimum_radius = minimum_radius.map(size).transpose()?;
        Ok(Self {
            minimum_radius,
            ..self
        })
    }

    /// These settings with another distance of the dots of the grid.
    ///
    /// # Errors
    ///
    /// Returns an error if the distance is not among the [`GRID_SPACINGS`].
    pub fn with_grid_spacing(self, spacing: Length) -> Result<Self, ProjectSettingsError> {
        if !GRID_SPACINGS.contains(&spacing) {
            return Err(ProjectSettingsError::Length);
        }
        Ok(Self {
            grid_spacing: spacing,
            ..self
        })
    }

    /// These settings with another tolerance of the joints. Joints that exist stay.
    ///
    /// # Errors
    ///
    /// Returns an error if the gap is not above zero or beyond reach, or the kink is not between 0° and
    /// [`GREATEST_KINK`].
    pub fn with_tolerance(self, tolerance: Tolerance) -> Result<Self, ProjectSettingsError> {
        let tolerance = usable(tolerance)?;
        Ok(Self { tolerance, ..self })
    }

    /// These settings with another limit for gaps that close by moving track.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`with_tolerance`](Self::with_tolerance).
    pub fn with_closing(self, closing: Tolerance) -> Result<Self, ProjectSettingsError> {
        let closing = usable(closing)?;
        Ok(Self { closing, ..self })
    }
}

fn usable(tolerance: Tolerance) -> Result<Tolerance, ProjectSettingsError> {
    size(tolerance.gap)?;
    if tolerance.kink > Angle::ZERO && tolerance.kink <= GREATEST_KINK {
        Ok(tolerance)
    } else {
        Err(ProjectSettingsError::Angle)
    }
}

fn size(length: Length) -> Result<Length, ProjectSettingsError> {
    if is_size(length) {
        Ok(length)
    } else {
        Err(ProjectSettingsError::Length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_what_a_document_can_show() {
        let settings = ProjectSettings::default();
        let long = "x".repeat(LONGEST_TITLE + 1);
        for title in [long, "two\nlines".to_owned(), "a\u{202e}b".to_owned()] {
            let refused = settings.clone().with_title(title);
            assert_eq!(refused, Err(ProjectSettingsError::Title));
        }
        let refused = settings.clone().with_grid_spacing(Length::ZERO);
        assert_eq!(refused, Err(ProjectSettingsError::Length));
        let refused = settings.clone().with_minimum_radius(Some(Length::ZERO));
        assert_eq!(refused, Err(ProjectSettingsError::Length));
        let usual = Tolerance::default();
        for kink in [0.0, 45.1, f64::NAN] {
            let kink = Angle::from_degrees(kink);
            let refused = settings.clone().with_tolerance(Tolerance { kink, ..usual });
            assert_eq!(refused, Err(ProjectSettingsError::Angle));
        }
        let gap = Length::ZERO;
        let refused = settings.with_tolerance(Tolerance { gap, ..usual });
        assert_eq!(refused, Err(ProjectSettingsError::Length));
    }

    #[test]
    fn lengths_have_a_range() {
        let settings = ProjectSettings::default;
        for gauge in [0.9, 2000.1, f64::NAN] {
            let gauge = Length::from_millimetres(gauge);
            let refused = settings().with_gauge(Some(gauge));
            assert_eq!(refused, Err(ProjectSettingsError::Length), "{gauge:?}");
        }
        for spacing in [0.9, 1000.1, f64::NAN] {
            let spacing = Length::from_millimetres(spacing);
            let refused = settings().with_grid_spacing(spacing);
            assert_eq!(refused, Err(ProjectSettingsError::Length), "{spacing:?}");
        }
        let far = Length::from_millimetres(1.1e7);
        let refused = settings().with_minimum_radius(Some(far));
        assert_eq!(refused, Err(ProjectSettingsError::Length));
        let usual = Tolerance::default();
        let refused = settings().with_closing(Tolerance { gap: far, ..usual });
        assert_eq!(refused, Err(ProjectSettingsError::Length));
    }
}
