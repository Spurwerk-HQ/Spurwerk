// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the articles of a track system share.

use std::collections::BTreeMap;

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::ids::TrackSystemId;
use crate::names;
use crate::value::Evidence;
use crate::value::Value;

/// A track system of one brand, whose articles fit each other (ADR-0054 rule 8).
#[derive(Clone, Debug, PartialEq)]
pub struct TrackSystem {
    /// The ID that never changes.
    pub id: TrackSystemId,
    /// The brand that sells it.
    pub brand: String,
    /// Its names by language tag.
    pub names: BTreeMap<String, String>,
    /// The scale it is made for.
    pub scale: Scale,
    /// The distance between the rails.
    pub gauge: Value<Length>,
    /// The height of the rail.
    pub rail_height: Value<Length>,
    /// The length of a sleeper, across the track.
    pub sleeper_length: Value<Length>,
    /// The distance between the middles of neighbouring sleepers.
    pub sleeper_spacing: Value<Length>,
    /// What carries the current.
    pub conductors: Value<Conductors>,
    /// The distance between the centre lines of parallel tracks for which its articles are made.
    pub track_spacing: Value<Length>,
    /// The number under which the brand sells the joiner that connects two rails.
    pub rail_joiner: Value<String>,
    /// The number under which it sells the joiner that keeps two rails apart electrically.
    pub insulated_rail_joiner: Value<String>,
}

/// What carries the current to the vehicles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Conductors {
    /// Both rails, insulated from each other.
    TwoRails,
    /// Both rails together against contacts in the middle.
    CentreContacts,
}

impl TrackSystem {
    /// The name in `language`, in English or in any language, in this order.
    #[must_use]
    pub fn name(&self, language: &str) -> Option<&str> {
        names::in_language(&self.names, language)
    }

    /// The evidence of its values.
    pub(crate) fn evidence(&self) -> impl Iterator<Item = &Evidence> {
        let lengths = [
            &self.gauge,
            &self.rail_height,
            &self.sleeper_length,
            &self.sleeper_spacing,
            &self.track_spacing,
        ];
        let lengths = lengths.into_iter().filter_map(Value::evidence);
        let joiners = [&self.rail_joiner, &self.insulated_rail_joiner];
        let joiners = joiners.into_iter().filter_map(Value::evidence);
        lengths.chain(self.conductors.evidence()).chain(joiners)
    }

    /// Whether every known value says what it rests on.
    pub(crate) fn is_evident(&self) -> bool {
        let lengths = [
            &self.gauge,
            &self.rail_height,
            &self.sleeper_length,
            &self.sleeper_spacing,
            &self.track_spacing,
        ];
        let joiners = [&self.rail_joiner, &self.insulated_rail_joiner];
        lengths.into_iter().all(Value::is_evident)
            && self.conductors.is_evident()
            && joiners.into_iter().all(Value::is_evident)
    }
}
