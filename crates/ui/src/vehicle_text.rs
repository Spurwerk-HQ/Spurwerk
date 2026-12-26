// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The texts of a vehicle that name it, as columns and as fields.

use spwk_rolling_stock::api::VehicleData;
use spwk_shared_kernel::api::MessageId;

/// A text of one line that is known of a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VehicleText {
    Name,
    Manufacturer,
    ArticleNumber,
    RailwayCompany,
    RoadNumber,
}

impl VehicleText {
    /// Every text, in the order in which the user reads them.
    pub(crate) const ALL: [Self; 5] = [
        Self::Name,
        Self::Manufacturer,
        Self::ArticleNumber,
        Self::RailwayCompany,
        Self::RoadNumber,
    ];

    /// The title of its column.
    pub(crate) const fn title(self) -> MessageId {
        match self {
            Self::RailwayCompany => MessageId::new("vehicle-railway"),
            Self::Name | Self::Manufacturer | Self::ArticleNumber | Self::RoadNumber => {
                self.label()
            }
        }
    }

    /// How much of the width its column gets.
    pub(crate) const fn share(self) -> f32 {
        match self {
            Self::Name => 1.1,
            Self::Manufacturer => 1.2,
            Self::ArticleNumber => 1.3,
            Self::RailwayCompany => 0.85,
            Self::RoadNumber => 1.4,
        }
    }

    /// The label of its field.
    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::Name => MessageId::new("vehicle-name"),
            Self::Manufacturer => MessageId::new("vehicle-manufacturer"),
            Self::ArticleNumber => MessageId::new("vehicle-article-number"),
            Self::RailwayCompany => MessageId::new("vehicle-railway-company"),
            Self::RoadNumber => MessageId::new("vehicle-road-number"),
        }
    }

    pub(crate) fn of(self, data: &VehicleData) -> &str {
        match self {
            Self::Name => &data.name,
            Self::Manufacturer => &data.manufacturer,
            Self::ArticleNumber => &data.article_number,
            Self::RailwayCompany => &data.railway_company,
            Self::RoadNumber => &data.road_number,
        }
    }

    pub(crate) const fn of_mut(self, data: &mut VehicleData) -> &mut String {
        match self {
            Self::Name => &mut data.name,
            Self::Manufacturer => &mut data.manufacturer,
            Self::ArticleNumber => &mut data.article_number,
            Self::RailwayCompany => &mut data.railway_company,
            Self::RoadNumber => &mut data.road_number,
        }
    }
}
