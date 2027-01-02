// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user decides for a whole Project.

use spwk_catalogue::api::is_gauge;
use spwk_geometry::api::is_size;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_shared_kernel::api::is_plain_line;

/// The longest title in characters.
const LONGEST_TITLE: usize = 200;

/// The decisions that hold for a whole Project.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectSettings {
    title: String,
    scale: Option<Scale>,
    gauge: Option<Length>,
    minimum_radius: Option<Length>,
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
        if !minimum_radius.is_none_or(is_size) {
            return Err(ProjectSettingsError::Length);
        }
        Ok(Self {
            minimum_radius,
            ..self
        })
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
    }

    #[test]
    fn lengths_have_a_range() {
        let settings = ProjectSettings::default;
        for gauge in [0.9, 2000.1, f64::NAN] {
            let gauge = Length::from_millimetres(gauge);
            let refused = settings().with_gauge(Some(gauge));
            assert_eq!(refused, Err(ProjectSettingsError::Length), "{gauge:?}");
        }
        for radius in [0.0, 1.1e7, f64::NAN] {
            let radius = Length::from_millimetres(radius);
            let refused = settings().with_minimum_radius(Some(radius));
            assert_eq!(refused, Err(ProjectSettingsError::Length), "{radius:?}");
        }
    }
}
