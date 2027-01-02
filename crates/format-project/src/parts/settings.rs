// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `project`.

use serde::Deserialize;
use serde::Serialize;
#[cfg(test)]
use spwk_catalogue::api::GREATEST_GAUGE;
#[cfg(test)]
use spwk_catalogue::api::LEAST_GAUGE;
use spwk_format_article::api::Degrees;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Millimetres;
use spwk_format_article::api::Number;
use spwk_format_article::api::Text;
#[cfg(test)]
use spwk_project::api::GRID_SPACINGS;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Tolerance;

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
    /// The gauge of new track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(extend(
        "minimum" = LEAST_GAUGE.millimetres(),
        "maximum" = GREATEST_GAUGE.millimetres()
    )))]
    gauge_mm: Option<Millimetres>,
    /// The smallest radius allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    minimum_radius_mm: Option<Millimetres>,
    /// The distance of the dots of the grid, 50 if it is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(extend(
        "minimum" = GRID_SPACINGS.start().millimetres(),
        "maximum" = GRID_SPACINGS.end().millimetres()
    )))]
    grid_spacing_mm: Option<Millimetres>,
    /// The greatest distance between two endpoints that are joined, 0.5 if it is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    joint_gap_mm: Option<Millimetres>,
    /// The greatest kink between two endpoints that are joined, 1 if it is left out, at most 45.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    joint_kink_deg: Option<Degrees>,
    /// The greatest gap that moving track closes, 5 if it is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    closing_gap_mm: Option<Millimetres>,
    /// The greatest kink that moving track straightens, 5 if it is left out, at most 45.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    closing_kink_deg: Option<Degrees>,
}

impl From<&ProjectSettings> for ProjectPart {
    fn from(settings: &ProjectSettings) -> Self {
        Self {
            title: settings.title().into(),
            scale: settings.scale().map(|scale| Number(scale.ratio())),
            gauge_mm: settings.gauge().map(Millimetres::from),
            minimum_radius_mm: settings.minimum_radius().map(Millimetres::from),
            grid_spacing_mm: Some(settings.grid_spacing().into()),
            joint_gap_mm: Some(settings.tolerance().gap.into()),
            joint_kink_deg: Some(settings.tolerance().kink.into()),
            closing_gap_mm: Some(settings.closing().gap.into()),
            closing_kink_deg: Some(settings.closing().kink.into()),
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
            .and_then(|settings| settings.with_gauge(part.gauge_mm.map(Millimetres::length)))
            .and_then(|settings| {
                settings.with_minimum_radius(part.minimum_radius_mm.map(Millimetres::length))
            })
            .or(Err(Invalid))?;
        let read = |usual: Tolerance, gap: Option<Millimetres>, kink: Option<Degrees>| Tolerance {
            gap: gap.map_or(usual.gap, Millimetres::length),
            kink: kink.map_or(usual.kink, Degrees::angle),
        };
        let joint = read(settings.tolerance(), part.joint_gap_mm, part.joint_kink_deg);
        let closing = read(
            settings.closing(),
            part.closing_gap_mm,
            part.closing_kink_deg,
        );
        let settings = settings
            .with_tolerance(joint)
            .and_then(|settings| settings.with_closing(closing))
            .or(Err(Invalid))?;
        match part.grid_spacing_mm {
            Some(spacing) => settings
                .with_grid_spacing(spacing.length())
                .or(Err(Invalid)),
            None => Ok(settings),
        }
    }
}
