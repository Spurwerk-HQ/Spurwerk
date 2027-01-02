// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Data sets that the user imported.

use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Sources;
use spwk_format_article::api::Text;

use crate::data_set;
use crate::data_set::DataSet;
use crate::data_set::DataSetError;
use crate::data_set::OriginValue;

/// The digits of a SHA-256.
const DIGEST_LENGTH: usize = 64;

/// The JSON of `import`, which is the import with the number `order`.
pub(crate) fn write(import: &ImportedSet, order: u32) -> serde_json::Result<Vec<u8>> {
    let source = import.source();
    let origin = OriginValue::Imported {
        tool: source.tool.as_str().into(),
        collection: source.collection.as_str().into(),
        licence: source.licence.as_deref().map(Text::from),
        sha256: source.version.as_str().into(),
        order,
    };
    let articles = import.articles().map(AsRef::as_ref);
    serde_json::to_vec(&DataSet::new(import.id().into(), origin, articles))
}

/// The import in `json` and its number.
pub(crate) fn read(json: &[u8]) -> Result<(ImportedSet, u32), DataSetError> {
    let set = DataSet::read(json)?;
    let OriginValue::Imported {
        tool,
        collection,
        licence,
        sha256,
        order,
    } = set.origin
    else {
        return Err(DataSetError::Origin);
    };
    if !is_digest(&sha256.0) {
        return Err(DataSetError::Schema("a SHA-256 is none".to_owned()));
    }
    let source = ThirdPartySource {
        tool: tool.0,
        collection: collection.0,
        licence: licence.map(|licence| licence.0),
        version: sha256.0,
    };
    let known = Sources::new(&[]);
    let count = set.articles.len();
    let mut articles = Vec::with_capacity(count);
    for value in set.articles {
        let label = value.label();
        let article = data_set::article(value, Origin::ThirdParty(source.clone()), &known)?;
        if !article.knows_its_sources() {
            return Err(DataSetError::Entry(label));
        }
        articles.push(article);
    }
    let import = ImportedSet::new(source, articles);
    let id = DataSetId::try_from(set.id);
    let id = id.map_err(|Invalid| DataSetError::Schema("the ID is no UUID".to_owned()))?;
    if id != import.id() || import.articles().len() != count {
        let message = "the ID is another one, or an article occurs twice";
        return Err(DataSetError::Schema(message.to_owned()));
    }
    Ok((import, order))
}

fn is_digest(text: &str) -> bool {
    let is_digit = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    text.len() == DIGEST_LENGTH && text.bytes().all(is_digit)
}
