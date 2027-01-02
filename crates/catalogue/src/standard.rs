// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The standards whose values the Catalogue holds (R-LIB-3, ADR-0021 rule 2).

use spwk_shared_kernel::api::Length;

/// A standard in the edition that a value was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Standard {
    /// The body and the number, such as NEM 010.
    pub name: &'static str,
    /// The edition as the document names it: a year, a month or a day as RFC 3339 writes them.
    pub edition: &'static str,
    /// The day on which the values were read at the publisher, as RFC 3339 writes a date.
    pub checked: &'static str,
}

/// Which lines of the prototype track stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LineKind {
    /// Standard and broad gauge, from 1250 mm.
    Standard,
    /// Narrow gauge from 850 mm, such as metre gauge.
    Metre,
    /// Narrow gauge from 650 mm.
    Narrow,
    /// Narrow gauge from 400 mm, such as industrial railways.
    Industrial,
    /// Narrow gauge from 300 mm, such as park railways.
    Park,
    /// Narrow gauge of one width in inches.
    Inches(u8),
    /// Standard and narrow gauge alike.
    Any,
}

/// A gauge that a standard has for a scale.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct StandardGauge {
    /// The name of the scale with this gauge, such as H0m.
    pub name: String,
    /// The lines that the track stands for.
    pub line: LineKind,
    /// The distance between the rails.
    pub gauge: Length,
    /// Where the value comes from.
    pub standard: Standard,
}

/// Which straight parallel tracks a distance is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TrackUse {
    /// Between stations.
    OpenLine,
    /// In a station, where people and signals stand between the tracks.
    Station,
    /// American lines since 1969.
    Since1969,
    /// American lines from 1920 to 1969.
    Since1920,
    /// American lines before 1920 and narrow gauge.
    Before1920,
}

/// The least distance between the centres of straight parallel tracks.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrackDistance {
    /// What the distance is for.
    pub track_use: TrackUse,
    /// The distance.
    pub distance: Length,
    /// Where the value comes from.
    pub standard: Standard,
}

impl Standard {
    /// Scales and gauges of MOROP.
    pub(crate) const NEM_010: Self = Self::new("NEM 010", "2011", "2026-12-24");
    /// Distances of parallel tracks of MOROP.
    pub(crate) const NEM_112: Self = Self::new("NEM 112", "2024", "2026-12-24");
    /// Easements of MOROP.
    pub(crate) const NEM_113: Self = Self::new("NEM 113", "2016", "2026-12-24");
    /// Track of the National Model Railroad Association.
    pub(crate) const NMRA_S_3_2: Self = Self::new("NMRA S-3.2", "2026-06-28", "2026-12-24");
    /// Distances of parallel tracks of the National Model Railroad Association.
    pub(crate) const NMRA_RP_7_1: Self = Self::new("NMRA RP-7.1", "2019-01", "2026-12-24");

    const fn new(name: &'static str, edition: &'static str, checked: &'static str) -> Self {
        Self {
            name,
            edition,
            checked,
        }
    }
}
