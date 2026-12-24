// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `project`.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Number;
use spwk_format_article::api::Text;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Scale;

/// What the user decided for the whole Project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ProjectPart {
    /// The title of the layout, which may be empty.
    title: Text,
    /// The number behind the colon of the scale, 87 for 1:87; without it no scale is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scale: Option<Number>,
    /// The gauge of new track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gauge_mm: Option<Number>,
    /// The smallest radius allowed,.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    minimum_radius_mm: Option<Number>,
    /// The distance of the dots of the grid, 50 if it is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grid_spacing_mm: Option<Number>,
}

impl From<&ProjectSettings> for ProjectPart {
    fn from(settings: &ProjectSettings) -> Self {
        Self {
            title: settings.title().into(),
            scale: settings.scale().map(|scale| Number(scale.ratio())),
            gauge_mm: settings.gauge().map(Number::from),
            minimum_radius_mm: settings.minimum_radius().map(Number::from),
            grid_spacing_mm: Some(settings.grid_spacing().into()),
        }
    }
}

impl TryFrom<ProjectPart> for ProjectSettings {
    type Error = Invalid;

    fn try_from(part: ProjectPart) -> Result<Self, Invalid> {
        let scale = part.scale.map(|ratio| Scale::new(ratio.0).ok_or(Invalid));
        let settings = Self::default()
            .with_scale(scale.transpose()?)
            .with_title(part.title.0)
            .and_then(|settings| settings.with_gauge(part.gauge_mm.map(Number::length)))
            .and_then(|settings| {
                settings.with_minimum_radius(part.minimum_radius_mm.map(Number::length))
            })
            .or(Err(Invalid))?;
        match part.grid_spacing_mm {
            Some(spacing) => settings
                .with_grid_spacing(spacing.length())
                .or(Err(Invalid)),
            None => Ok(settings),
        }
    }
}
