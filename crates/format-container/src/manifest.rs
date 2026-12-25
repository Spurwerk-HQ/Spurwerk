// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The manifest: what the archive holds and who wrote it.

use serde::Deserialize;
use serde::Serialize;
use serde::de::DeserializeOwned;
use spwk_ports_storage::api::ReadError;

/// The name of the first entry.
pub const NAME: &str = "manifest.json";
/// What follows the name of a part in the name of its entry.
const PART_SUFFIX: &str = ".json.zst";
/// The folder of the parts that belong to extensions.
const EXTENSIONS: &str = "ext/";

/// The first entry of a file of one format.
///
/// It has the members `format`, `containerVersion` and `appVersion`. `format` is the first member,
/// without white space before it, so that a platform finds it at a fixed place (ADR-0038 rule 2).
pub trait Manifest: Serialize + DeserializeOwned {
    /// What tells the format from others.
    const FORMAT: &'static str;
    /// The version of the archive and the manifest.
    const CONTAINER_VERSION: u32;

    /// The parts in the order of their entries.
    fn parts(&self) -> &[Part];

    /// The names of the entries behind those of the parts.
    fn other_entries(&self) -> impl Iterator<Item = String>;
}

/// A part of the file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Part {
    /// The name of the entry without `.json.zst`.
    pub name: String,
    /// The version of the part's own schema.
    pub schema_version: u32,
    /// Who defines the part.
    pub owner: Owner,
}

/// Who defines a part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Owner {
    /// Spurwerk itself.
    Core,
    /// An extension.
    Extension {
        /// The ID of its package.
        package: String,
        /// The version of its package.
        version: String,
    },
}

/// The members that every version of the manifest has.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Header {
    format: String,
    container_version: u32,
    app_version: String,
}

/// Whether this program knows everything about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    /// It does.
    Known,
    /// A newer program wrote the file in a way that this one may not know.
    Newer,
}

impl Part {
    /// The name of the entry that holds the part.
    #[must_use]
    pub fn entry_name(&self) -> String {
        format!("{}{PART_SUFFIX}", self.name)
    }

    /// Whether the name is the one that the owner gives it.
    fn is_named_by_its_owner(&self) -> bool {
        match &self.owner {
            Owner::Core => !self.name.starts_with(EXTENSIONS),
            Owner::Extension { package, .. } => {
                self.name.strip_prefix(EXTENSIONS) == Some(package.as_str())
                    && !package.contains('/')
            }
        }
    }
}

/// Reads the manifest of a file that the program `app_version` opens.
pub(crate) fn read<M: Manifest>(content: &[u8], app_version: &str) -> Result<(M, Age), ReadError> {
    let header: Header = serde_json::from_slice(content).or(Err(ReadError::NotThisKind))?;
    if header.format != M::FORMAT {
        return Err(ReadError::NotThisKind);
    }
    let is_from_pre_release = is_pre_release(app_version) || is_pre_release(&header.app_version);
    if is_from_pre_release && header.app_version != app_version {
        return Err(ReadError::OtherPreRelease(named(&header.app_version)));
    }
    let age = if header.container_version > M::CONTAINER_VERSION {
        Age::Newer
    } else {
        Age::Known
    };
    let manifest: M = serde_json::from_slice(content).or(Err(match age {
        Age::Newer => ReadError::Newer,
        Age::Known => ReadError::Refused("the manifest breaks its schema"),
    }))?;
    if !manifest.parts().iter().all(Part::is_named_by_its_owner) {
        return Err(ReadError::Refused("a part has a name of another owner"));
    }
    Ok((manifest, age))
}

/// Whether a version is one before 1.0.0 or before its own release (Semantic Versioning 2.0.0
/// §4 and §9).
fn is_pre_release(version: &str) -> bool {
    version.starts_with("0.") || version.contains('-')
}

/// The version for a message, unless it is none.
fn named(version: &str) -> String {
    /// More than any version of the program needs.
    const LONGEST: usize = 40;
    let is_part = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+');
    if version.len() <= LONGEST && version.bytes().all(is_part) {
        version.to_owned()
    } else {
        "?".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Sample {
        format: String,
        container_version: u32,
        app_version: String,
        parts: Vec<Part>,
    }

    impl Manifest for Sample {
        const FORMAT: &'static str = "org.example.things";
        const CONTAINER_VERSION: u32 = 1;

        fn parts(&self) -> &[Part] {
            &self.parts
        }

        fn other_entries(&self) -> impl Iterator<Item = String> {
            [].into_iter()
        }
    }

    fn read(content: &[u8], app_version: &str) -> Result<(Sample, Age), ReadError> {
        super::read(content, app_version)
    }

    fn manifest(app_version: &str, container_version: u32, more: &str) -> String {
        let format = Sample::FORMAT;
        format!(
            r#"{{"format":"{format}","containerVersion":{container_version},"appVersion":"{app_version}","parts":[]{more}}}"#
        )
    }

    #[test]
    fn a_pre_release_opens_only_its_own_files() {
        for (writer, reader, is_opened) in [
            ("0.3.0", "0.3.0", true),
            ("0.3.0", "0.4.0", false),
            ("0.3.0", "1.0.0", false),
            ("1.0.0", "0.3.0", false),
            ("1.1.0-rc.1", "1.1.0", false),
            ("1.1.0", "1.0.0", true),
        ] {
            let read = read(manifest(writer, 1, "").as_bytes(), reader);
            assert_eq!(read.is_ok(), is_opened, "{writer} {reader}");
        }
        let spoofed = manifest(r"0.1 C:\\Users\\someone", 1, "");
        let refused = read(spoofed.as_bytes(), "0.2.0");
        assert_eq!(refused, Err(ReadError::OtherPreRelease("?".to_owned())));
    }

    #[test]
    fn a_newer_container_is_read_as_far_as_it_is_known() {
        let known = read(manifest("1.0.0", 2, "").as_bytes(), "1.0.0");
        assert!(matches!(known, Ok((_, Age::Newer))));
        let unknown = manifest("1.0.0", 2, r#","signatures":[]"#);
        assert_eq!(read(unknown.as_bytes(), "1.0.0"), Err(ReadError::Newer));
        let strange = manifest("1.0.0", 1, r#","signatures":[]"#);
        let refused = read(strange.as_bytes(), "1.0.0");
        assert!(matches!(refused, Err(ReadError::Refused(_))));
    }
}
