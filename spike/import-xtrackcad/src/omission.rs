// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use thiserror::Error;

/// Data of a file that the importer leaves out on purpose.
#[derive(Clone, Copy, Debug, Eq, Error, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Omission {
    /// The scale of the overview map.
    #[error("scale of the overview map")]
    MapScale,
    /// Which layer was active.
    #[error("active layer")]
    ActiveLayer,
    /// A layer that the overview map does not show.
    #[error("layer hidden on the overview map")]
    LayerOffMap,
    /// Further settings of a layer, such as its smallest radius or its settings file.
    #[error("further settings of a layer")]
    LayerSetting,
    /// A height or grade the program derives, or one the user excluded.
    #[error("derived or ignored height of an end")]
    DerivedHeight,
    /// Line type, line width or label display of an object.
    #[error("display option of an object")]
    DisplayOption,
    /// Colour or line width of a stretch of track.
    #[error("colour or line width of track")]
    TrackAppearance,
    /// Where the label of an article was moved to.
    #[error("position of an article's label")]
    LabelPlacement,
    /// A smooth or rounded corner, which becomes a sharp one.
    #[error("rounding of a corner")]
    RoundedCorner,
    /// Where a vehicle stands on the track.
    #[error("position of a vehicle on the track")]
    VehiclePosition,
    /// Colour and coupler mounting of a vehicle's symbol.
    #[error("colour or coupler mounting of a vehicle")]
    VehicleAppearance,
    /// The input of the turnout designer from which an article was calculated.
    #[error("input of the turnout designer")]
    DesignerInput,
}

/// How often each kind of data was left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Omissions(BTreeMap<Omission, usize>);

impl Omissions {
    /// The kinds in a fixed order, each with its number.
    pub fn iter(&self) -> impl Iterator<Item = (Omission, usize)> + '_ {
        self.0.iter().map(|(&omission, &count)| (omission, count))
    }

    /// Adds the numbers of another file or object.
    pub fn merge(&mut self, other: &Self) {
        for (omission, count) in other.iter() {
            *self.0.entry(omission).or_default() += count;
        }
    }

    pub(crate) fn add(&mut self, omission: Omission) {
        *self.0.entry(omission).or_default() += 1;
    }
}
