// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `project`.

use serde::Deserialize;
use serde::Serialize;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Scale;

use crate::parts::Invalid;
use crate::parts::values::Number;
use crate::parts::values::Text;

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
    /// The gauge of new track in millimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gauge: Option<Number>,
    /// The smallest radius allowed, in millimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    minimum_radius: Option<Number>,
    /// The distance of the dots of the grid in millimetres, 50 if it is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grid_spacing: Option<Number>,
}

impl From<&ProjectSettings> for ProjectPart {
    fn from(settings: &ProjectSettings) -> Self {
        Self {
            title: settings.title().into(),
            scale: settings.scale().map(|scale| Number(scale.ratio())),
            gauge: settings.gauge().map(Number::from),
            minimum_radius: settings.minimum_radius().map(Number::from),
            grid_spacing: Some(settings.grid_spacing().into()),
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
            .and_then(|settings| settings.with_gauge(part.gauge.map(Number::length)))
            .and_then(|settings| {
                settings.with_minimum_radius(part.minimum_radius.map(Number::length))
            })
            .or(Err(Invalid))?;
        match part.grid_spacing {
            Some(spacing) => settings
                .with_grid_spacing(spacing.length())
                .or(Err(Invalid)),
            None => Ok(settings),
        }
    }
}
