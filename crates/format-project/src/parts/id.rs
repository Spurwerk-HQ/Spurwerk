// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! IDs of objects.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_article::api::Invalid;
use spwk_shared_kernel::api::ObjectId;
/// The ID of an object of the Project, from 1 to 2^53 - 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
pub(crate) struct Id(
    #[cfg_attr(test, schemars(range(min = 1, max = 9_007_199_254_740_991_u64)))] u64,
);

impl From<ObjectId> for Id {
    fn from(id: ObjectId) -> Self {
        Self(id.number())
    }
}

impl TryFrom<Id> for ObjectId {
    type Error = Invalid;

    fn try_from(id: Id) -> Result<Self, Invalid> {
        Self::new(id.0).ok_or(Invalid)
    }
}
