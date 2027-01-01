// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Track systems.

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Conductors;
use spwk_catalogue::api::TrackSystem;
use spwk_catalogue::api::Value;
use spwk_catalogue::api::is_gauge;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::invalid::Invalid;
use crate::measure_value::MeasureValue;
use crate::names::NamesValue;
use crate::values::Millimetres;
use crate::values::Number;
use crate::values::Text;
use crate::values::Uuid;

/// What the articles of a track system share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackSystemValue {
    /// The ID of the track system, which never changes.
    id: Uuid,
    /// The brand that sells it.
    brand: Text,
    /// Its names, one per language.
    names: NamesValue,
    /// The number behind the colon of the scale, 87 for 1:87.
    scale: Number,
    /// The distance between the rails.
    gauge_mm: MeasureValue<Millimetres>,
    /// The height of the rail.
    rail_height_mm: MeasureValue<Millimetres>,
    /// The length of a sleeper, across the track.
    sleeper_length_mm: MeasureValue<Millimetres>,
    /// The distance between the middles of neighbouring sleepers.
    sleeper_spacing_mm: MeasureValue<Millimetres>,
    /// What carries the current.
    conductors: MeasureValue<ConductorsValue>,
    /// The distance between the centre lines of parallel tracks for which its articles are made.
    track_spacing_mm: MeasureValue<Millimetres>,
    /// The number under which the brand sells the joiner that connects two rails.
    rail_joiner: MeasureValue<Text>,
    /// The number under which it sells the joiner that keeps two rails apart electrically.
    insulated_rail_joiner: MeasureValue<Text>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum ConductorsValue {
    /// Both rails, insulated from each other.
    TwoRails,
    /// Both rails together against contacts in the middle.
    CentreContacts,
}

impl From<Conductors> for ConductorsValue {
    fn from(conductors: Conductors) -> Self {
        match conductors {
            Conductors::CentreContacts => Self::CentreContacts,
            Conductors::TwoRails | _ => Self::TwoRails,
        }
    }
}

impl From<ConductorsValue> for Conductors {
    fn from(conductors: ConductorsValue) -> Self {
        match conductors {
            ConductorsValue::TwoRails => Self::TwoRails,
            ConductorsValue::CentreContacts => Self::CentreContacts,
        }
    }
}

impl TrackSystemValue {
    /// The brand, to name the track system in a message.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.brand.0
    }
}

impl From<&TrackSystem> for TrackSystemValue {
    fn from(system: &TrackSystem) -> Self {
        Self {
            id: system.id.into(),
            brand: system.brand.as_str().into(),
            names: (&system.names).into(),
            scale: Number(system.scale.ratio()),
            gauge_mm: (&system.gauge).into(),
            rail_height_mm: (&system.rail_height).into(),
            sleeper_length_mm: (&system.sleeper_length).into(),
            sleeper_spacing_mm: (&system.sleeper_spacing).into(),
            conductors: (&system.conductors).into(),
            track_spacing_mm: (&system.track_spacing).into(),
            rail_joiner: (&system.rail_joiner).into(),
            insulated_rail_joiner: (&system.insulated_rail_joiner).into(),
        }
    }
}

fn possible_gauge(gauge: Value<Length>) -> Result<Value<Length>, Invalid> {
    if let Value::Known { value, .. } = gauge
        && !is_gauge(value)
    {
        return Err(Invalid);
    }
    Ok(gauge)
}

impl TryFrom<TrackSystemValue> for TrackSystem {
    type Error = Invalid;

    fn try_from(value: TrackSystemValue) -> Result<Self, Invalid> {
        Ok(Self {
            id: value.id.try_into()?,
            brand: value.brand.0,
            names: value.names.try_into()?,
            scale: Scale::new(value.scale.0).ok_or(Invalid)?,
            gauge: possible_gauge(value.gauge_mm.read(Millimetres::length))?,
            rail_height: value.rail_height_mm.read(Millimetres::length),
            sleeper_length: value.sleeper_length_mm.read(Millimetres::length),
            sleeper_spacing: value.sleeper_spacing_mm.read(Millimetres::length),
            conductors: value.conductors.read(Conductors::from),
            track_spacing: value.track_spacing_mm.read(Millimetres::length),
            rail_joiner: value.rail_joiner.read(|number| number.0),
            insulated_rail_joiner: value.insulated_rail_joiner.read(|number| number.0),
        })
    }
}
