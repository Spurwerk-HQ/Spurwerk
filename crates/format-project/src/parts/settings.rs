// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `project`.

use serde::Deserialize;
use serde::Serialize;
#[cfg(test)]
use spwk_catalogue::api::GREATEST_GAUGE;
#[cfg(test)]
use spwk_catalogue::api::LEAST_GAUGE;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Scale;

use crate::parts::Invalid;
use crate::parts::values::Millimetres;
use crate::parts::values::Number;
use crate::parts::values::Text;

/// What the user decided for the whole Project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ProjectPart {
    /// The title of the layout, one line of at most 200 characters, which may be empty.
    title: Text,
    /// The number behind the colon of the scale, 87 for 1:87; without it no scale is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scale: Option<Number>,
    /// The gauge of new track in millimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(extend(
        "minimum" = LEAST_GAUGE.millimetres(),
        "maximum" = GREATEST_GAUGE.millimetres()
    )))]
    gauge: Option<Millimetres>,
    /// The smallest radius allowed, in millimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    minimum_radius: Option<Millimetres>,
}

impl From<&ProjectSettings> for ProjectPart {
    fn from(settings: &ProjectSettings) -> Self {
        Self {
            title: settings.title().into(),
            scale: settings.scale().map(|scale| Number(scale.ratio())),
            gauge: settings.gauge().map(Millimetres::from),
            minimum_radius: settings.minimum_radius().map(Millimetres::from),
        }
    }
}

impl TryFrom<ProjectPart> for ProjectSettings {
    type Error = Invalid;

    fn try_from(part: ProjectPart) -> Result<Self, Invalid> {
        let scale = part.scale.map(|ratio| Scale::new(ratio.0).ok_or(Invalid));
        Self::default()
            .with_scale(scale.transpose()?)
            .with_title(part.title.0)
            .and_then(|settings| settings.with_gauge(part.gauge.map(Millimetres::length)))
            .and_then(|settings| {
                settings.with_minimum_radius(part.minimum_radius.map(Millimetres::length))
            })
            .or(Err(Invalid))
    }
}
