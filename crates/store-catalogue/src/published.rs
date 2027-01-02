// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Data sets of our own data.

use std::fs;
use std::io;
use std::sync::Arc;

use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::PublishedParts;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::TrackSystem;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::SourceValue;
use spwk_format_article::api::Sources;
use spwk_format_article::api::Text;
use spwk_format_article::api::TrackSystemValue;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::data_set;
use crate::data_set::DataSet;
use crate::data_set::DataSetError;
use crate::data_set::OriginValue;
use crate::store::DATA_SET_LIMIT;
use crate::store::EXTENSION;

/// Why a data set of our own data cannot be used.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PublishedError {
    /// The file cannot be read or is larger than the format allows.
    #[error(transparent)]
    File(#[from] FileError),
    /// The content is refused.
    #[error(transparent)]
    Content(#[from] DataSetError),
}

/// Reads our own data set in `json`.
///
/// # Errors
///
/// The error says what is wrong and names the entry.
pub fn read_published(json: &[u8]) -> Result<PublishedSet, DataSetError> {
    let set = DataSet::read(json)?;
    let OriginValue::Published {
        company,
        licence,
        range_checked,
    } = set.origin
    else {
        return Err(DataSetError::Origin);
    };
    let sources = set.sources.into_iter();
    let sources = sources.map(|source| DataSource::try_from(source).map(Arc::new));
    let sources = sources.collect::<Result<Vec<_>, _>>();
    let mut sources = sources.map_err(|Invalid| {
        let message = "the address of a source is none of the web";
        DataSetError::Schema(message.to_owned())
    })?;
    sort_by_key(&mut sources);
    let mut systems = Vec::with_capacity(set.track_systems.len());
    for value in set.track_systems {
        let label = value.label().to_owned();
        let system = TrackSystem::try_from(value);
        systems.push(system.map_err(|Invalid| DataSetError::Entry(label))?);
    }
    let known = Sources::new(&sources);
    let mut articles = Vec::with_capacity(set.articles.len());
    for value in set.articles {
        let licence = licence.0.clone();
        let origin = Origin::Bundled { licence };
        articles.push(data_set::article(value, origin, &known)?);
    }
    let id = set.id.try_into();
    let id = id.map_err(|Invalid| DataSetError::Schema("the ID is no UUID".to_owned()))?;
    Ok(PublishedSet::new(PublishedParts {
        id,
        company: company.0,
        licence: licence.0,
        range_checked: range_checked.map(|day| day.0),
        sources,
        systems,
        articles,
    })?)
}

/// The JSON of `set` as the article database keeps it: one member per line, everything in a fixed
/// order.
///
/// # Errors
///
/// Returns the error of the JSON writer when a text or number is beyond the limits of the format.
pub fn write_published(set: &PublishedSet) -> serde_json::Result<Vec<u8>> {
    let origin = OriginValue::Published {
        company: set.company().into(),
        licence: set.licence().into(),
        range_checked: set.range_checked().map(Text::from),
    };
    let articles = set.articles().map(AsRef::as_ref);
    let mut value = DataSet::new(set.id().into(), origin, articles);
    let mut sources = set.sources().to_vec();
    sort_by_key(&mut sources);
    value.sources = sources
        .iter()
        .map(|one| SourceValue::from(one.as_ref()))
        .collect();
    let mut systems: Vec<_> = set.systems().map(AsRef::as_ref).collect();
    systems.sort_by_key(|system| (system.brand.as_str(), system.name("en"), system.id));
    value.track_systems = systems.into_iter().map(TrackSystemValue::from).collect();
    let mut json = serde_json::to_vec_pretty(&value)?;
    json.push(b'\n');
    Ok(json)
}

/// Puts the sources in the order in which a data set lists them.
fn sort_by_key(sources: &mut [Arc<DataSource>]) {
    sources.sort_by(|one, other| one.key.cmp(&other.key));
}

/// Whether `json` is `set` in the form that [`write_published`] gives it.
#[must_use]
pub fn is_as_written(json: &[u8], set: &PublishedSet) -> bool {
    write_published(set).is_ok_and(|written| written == json)
}

/// Reads every data set in `folder`, in the order of the file names, and says for each file that
/// cannot be used why. A folder that does not exist holds none.
///
/// # Errors
///
/// Returns [`FileError`] when the folder cannot be read.
pub fn read_published_folder(
    files: &dyn FileService,
    folder: &FileLocation,
) -> Result<(Vec<PublishedSet>, Vec<PublishedError>), FileError> {
    let entries = match fs::read_dir(folder.as_path()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        entries => entries?,
    };
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|end| end == EXTENSION) {
            paths.push(path);
        }
    }
    paths.sort();
    let mut sets = Vec::new();
    let mut refused = Vec::new();
    for path in paths {
        match read_file(files, &FileLocation::new(path)) {
            Ok(set) => sets.push(set),
            Err(error) => refused.push(error),
        }
    }
    Ok((sets, refused))
}

fn read_file(files: &dyn FileService, file: &FileLocation) -> Result<PublishedSet, PublishedError> {
    Ok(read_published(&files.read(file, DATA_SET_LIMIT)?)?)
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::SetFault;
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;
    use spwk_testkit::api::sample_published_parts;

    use super::*;
    use crate::round_trip::survives_writing;

    fn sample() -> PublishedSet {
        PublishedSet::new(sample_published_parts()).unwrap()
    }

    fn written() -> String {
        String::from_utf8(write_published(&sample()).unwrap()).unwrap()
    }

    #[test]
    fn articles_of_every_kind_survive_writing() {
        let json = written();
        let set = read_published(json.as_bytes()).unwrap();
        assert_eq!(set, sample());
        assert_eq!(write_published(&set).unwrap(), json.as_bytes());
    }

    #[test]
    fn a_data_set_is_the_same_in_whatever_order_it_lists_its_sources() {
        let mut value: serde_json::Value = serde_json::from_str(&written()).unwrap();
        let sources = value["sources"].as_array_mut().unwrap();
        assert!(sources.len() > 1);
        sources.reverse();
        let json = serde_json::to_vec(&value).unwrap();
        assert_eq!(read_published(&json), Ok(sample()));
        assert!(survives_writing(&json));
    }

    #[test]
    fn a_refusal_names_its_reason() {
        let refusal = |old: &str, new: &str| {
            let json = written();
            assert!(json.contains(old), "{old}");
            read_published(json.replacen(old, new, 1).as_bytes()).unwrap_err()
        };
        let missing = refusal("\"gaugeMm\": 16.5,", "").to_string();
        assert!(missing.contains("missing field `gaugeMm`"), "{missing}");
        assert!(missing.contains("line"), "{missing}");
        let error = refusal("\"schemaVersion\": 1", "\"schemaVersion\": 2");
        assert_eq!(error, DataSetError::Newer);
        let error = refusal("org.spurwerk.catalogue", "org.spurwerk.project");
        assert_eq!(error, DataSetError::Foreign);
        let error = refusal("\"number\": \"DKW\"", "\"number\": \"DS\"");
        let twice = SetFault::RepeatedNumber {
            brand: "Example".to_owned(),
            number: "DS".to_owned(),
        };
        assert_eq!(error, DataSetError::Fault(twice));
        let error = refusal("https://example.com", "file://example.com");
        assert!(matches!(error, DataSetError::Schema(_)), "{error:?}");
        assert!(read_published(b"").is_err());
    }

    #[test]
    fn a_folder_gives_what_can_be_used_and_the_reasons_for_the_rest() {
        let folder = TestFolder::new();
        let missing = folder.location("missing");
        let none = read_published_folder(&DiskFileService, &missing).unwrap();
        assert_eq!(none, (Vec::new(), Vec::new()));
        for (name, content) in [
            ("a.json", written().as_str()),
            ("b.json", "{}"),
            ("c.txt", ""),
        ] {
            fs::write(folder.location(name).as_path(), content).unwrap();
        }
        let (sets, refused) =
            read_published_folder(&DiskFileService, &folder.location("")).unwrap();
        assert_eq!(sets, [sample()]);
        assert_eq!(refused.len(), 1);
    }
}
