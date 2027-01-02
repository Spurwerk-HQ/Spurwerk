// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::article::Article;
pub use crate::article::ArticleNumber;
pub use crate::article::NumberStatus;
pub use crate::article::TrackArticle;
pub use crate::article_id::ArticleId;
pub use crate::article_id::ArticleIdError;
pub use crate::catalogue::Catalogue;
pub use crate::gauge::GREATEST_GAUGE;
pub use crate::gauge::LEAST_GAUGE;
pub use crate::gauge::is_gauge;
pub use crate::measures::Measures;
pub use crate::measures::MeasuresError;
pub use crate::origin::Origin;
pub use crate::origin::ThirdPartySource;
pub use crate::track_geometry::EndpointIndex;
pub use crate::track_geometry::Position;
pub use crate::track_geometry::Route;
pub use crate::track_geometry::TrackGeometry;
pub use crate::track_geometry::TrackGeometryError;
pub use crate::value::Evidence;
pub use crate::value::EvidenceStatus;
pub use crate::value::Value;
