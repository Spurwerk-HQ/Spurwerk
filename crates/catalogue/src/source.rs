// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What values rest on.

use spwk_shared_kernel::api::WebAddress;

/// An entry in the list of sources of a data set (ADR-0054 rule 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataSource {
    /// The name by which values refer to it, once in a data set.
    pub key: String,
    /// What it is.
    pub kind: SourceKind,
    /// What it is called.
    pub title: String,
    /// The edition or issue, if it states one.
    pub edition: Option<String>,
    /// Where it can be read, if it is on the web.
    pub address: Option<WebAddress>,
}

/// The kinds of source that values may rest on (ADR-0028 rule 1, ADR-0030 rule 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceKind {
    /// Data that the maker gave with its consent.
    Manufacturer,
    /// The product itself, such as a number on its underside.
    Product,
    /// The packaging of the product.
    Packaging,
    /// The instructions of the product.
    Instructions,
    /// The page of the product on the maker's website.
    ProductPage,
    /// A geometry brochure, track-plan book or catalogue of the maker.
    RangeOverview,
    /// A measurement of the product by a contributor.
    Measurement,
    /// Other values of the same article.
    Derived,
}
