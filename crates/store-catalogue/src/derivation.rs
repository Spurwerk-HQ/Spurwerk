// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The geometry that a tool computes from the measures (ADR-0054 rule 7).

use serde_json::Value;
use serde_json::json;
use spwk_format_article::api::derived_geometry;

use crate::data_set::DataSetError;
use crate::published::read_published;
use crate::published::write_published;

const GEOMETRY: &str = "geometry";
const GEOMETRY_ORIGIN: &str = "geometryOrigin";

/// Our own data set in `json` with the geometry of every article that does not state one of its
/// own. Such an article may leave out `geometry` and `geometryOrigin` in `json`.
///
/// # Errors
///
/// The error names the article whose measures give no geometry, or says what else is wrong.
pub fn derive_geometry(json: &[u8]) -> Result<Vec<u8>, DataSetError> {
    let mut value: Value = serde_json::from_slice(json).map_err(broken)?;
    let articles = value.get_mut("articles").and_then(Value::as_array_mut);
    for article in articles.into_iter().flatten() {
        derive_one(article)?;
    }
    let json = serde_json::to_vec(&value).map_err(broken)?;
    write_published(&read_published(&json)?).map_err(broken)
}

/// Fills in the geometry of one article. What is missing otherwise is found when the whole data
/// set is read.
fn derive_one(article: &mut Value) -> Result<(), DataSetError> {
    let label = label(article);
    let track = article.get_mut("track").and_then(Value::as_object_mut);
    let Some(track) = track else {
        return Ok(());
    };
    let kind = track.get(GEOMETRY_ORIGIN).and_then(|one| one.get("kind"));
    let is_stated = kind.is_some_and(|kind| kind != "derived");
    let Some(measures) = track.get("measures").filter(|_| !is_stated) else {
        return Ok(());
    };
    let geometry = derived_geometry(measures).map_err(broken)?;
    let geometry = geometry.map_err(|error| DataSetError::NotDerivable {
        article: label,
        error,
    })?;
    let geometry = serde_json::to_value(geometry).map_err(broken)?;
    track.insert(GEOMETRY.to_owned(), geometry);
    track.insert(GEOMETRY_ORIGIN.to_owned(), json!({ "kind": "derived" }));
    Ok(())
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "`map_err` hands over the error"
)]
fn broken(error: serde_json::Error) -> DataSetError {
    DataSetError::Schema(error.to_string())
}

/// How a message names the article, by its first number.
fn label(article: &Value) -> String {
    let number = article.get("numbers").and_then(|numbers| numbers.get(0));
    let text = |member| number.and_then(|number| number.get(member)?.as_str());
    let brand = text("brand").unwrap_or_default();
    let number = text("number").unwrap_or_default();
    format!("{brand} {number}")
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::MeasuresError;
    use spwk_catalogue::api::PublishedSet;
    use spwk_testkit::api::sample_published_parts;

    use super::*;

    fn sample() -> Vec<u8> {
        write_published(&PublishedSet::new(sample_published_parts()).unwrap()).unwrap()
    }

    fn changed(change: impl Fn(&mut Value)) -> Result<Vec<u8>, DataSetError> {
        let mut value: Value = serde_json::from_slice(&sample()).unwrap();
        for article in value["articles"].as_array_mut().unwrap() {
            change(&mut article["track"]);
        }
        derive_geometry(&serde_json::to_vec(&value).unwrap())
    }

    fn is_stated(track: &Value) -> bool {
        track[GEOMETRY_ORIGIN]["kind"] == "stated"
    }

    #[test]
    fn missing_geometry_is_filled_in_and_stated_geometry_stays() {
        let derived = changed(|track| {
            if !is_stated(track) {
                let track = track.as_object_mut().unwrap();
                track.remove(GEOMETRY);
                track.remove(GEOMETRY_ORIGIN);
            }
        });
        assert_eq!(derived, Ok(sample()));
    }

    #[test]
    fn measures_that_do_not_fix_the_geometry_ask_for_a_source() {
        let refused = changed(|track| {
            if is_stated(track) {
                track[GEOMETRY_ORIGIN] = json!({ "kind": "derived" });
            }
        });
        let error = MeasuresError::Open;
        let article = "Example W3".to_owned();
        assert_eq!(refused, Err(DataSetError::NotDerivable { article, error }));
        assert!(derive_geometry(b"{}").is_err());
    }
}
