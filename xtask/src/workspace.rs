// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The crates of the workspace as `cargo metadata` describes them.

use std::io;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::Value;

use crate::repository::Repository;
use crate::repository::cargo_command;

/// The highest layer of the workspace (07 §2.2).
const TOP_LAYER: u8 = 4;

/// Why the workspace could not be read.
#[derive(Debug, thiserror::Error)]
pub(crate) enum WorkspaceError {
    #[error("`cargo metadata` could not run: {0}")]
    Start(#[source] io::Error),
    #[error("`cargo metadata` failed: {0}")]
    CargoFailed(String),
    #[error("the output of `cargo metadata` could not be read: {0}")]
    Output(#[from] serde_json::Error),
}

/// What a crate is, which decides who may depend on it (07 §2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    Kernel,
    Domain,
    Port,
    Engine,
    Adapter,
    Ui,
    App,
    Support,
    ExtensionHost,
    Protocol,
    Backend,
    Connection,
    Storage,
    Platform,
    Importer,
    Exporter,
    Assistant,
    ClientProtocol,
    Depot,
}

impl Kind {
    /// Whether a crate of this kind implements an extension point.
    pub(crate) fn is_implementation(self) -> bool {
        match self {
            Self::Backend
            | Self::Connection
            | Self::Storage
            | Self::Platform
            | Self::Importer
            | Self::Exporter
            | Self::Assistant
            | Self::ClientProtocol
            | Self::Depot => true,
            Self::Kernel
            | Self::Domain
            | Self::Port
            | Self::Engine
            | Self::Adapter
            | Self::Ui
            | Self::App
            | Self::Support
            | Self::ExtensionHost
            | Self::Protocol => false,
        }
    }
}

/// What a crate declares under `[package.metadata.spwk]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Role {
    pub(crate) layer: u8,
    pub(crate) kinds: Vec<Kind>,
}

impl Role {
    pub(crate) fn is(&self, kind: Kind) -> bool {
        self.kinds.contains(&kind)
    }

    pub(crate) fn is_implementation(&self) -> bool {
        self.kinds.iter().any(|kind| kind.is_implementation())
    }

    /// Reads the table `[package.metadata.spwk]`, or says what is wrong with it.
    fn parse(metadata: &Value) -> Result<Self, String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Table {
            layer: u8,
            kind: OneOrMore,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum OneOrMore {
            One(Kind),
            More(Vec<Kind>),
        }

        let table = metadata
            .get("spwk")
            .ok_or("the manifest has no `[package.metadata.spwk]`")?;
        let table = Table::deserialize(table)
            .map_err(|error| format!("`[package.metadata.spwk]` is not valid: {error}"))?;
        if table.layer > TOP_LAYER {
            return Err(format!("layer {} does not exist", table.layer));
        }
        let kinds = match table.kind {
            OneOrMore::One(kind) => vec![kind],
            OneOrMore::More(kinds) => kinds,
        };
        if kinds.is_empty() {
            return Err("the crate names no kind".to_owned());
        }
        Ok(Self {
            layer: table.layer,
            kinds,
        })
    }
}

/// How one crate of the workspace uses another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    /// In the crate itself or its build script.
    Build,
    /// Only in its tests, examples and benchmarks.
    Tests,
}

/// A dependency on another crate of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dependency {
    pub(crate) name: String,
    pub(crate) usage: Use,
}

/// A crate of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Crate {
    pub(crate) name: String,
    pub(crate) manifest: PathBuf,
    pub(crate) role: Result<Role, String>,
    pub(crate) dependencies: Vec<Dependency>,
}

/// Reads every crate of the workspace.
pub(crate) fn crates(repository: &Repository) -> Result<Vec<Crate>, WorkspaceError> {
    let output = cargo_command(repository)
        .args(["metadata", "--no-deps", "--locked", "--format-version", "1"])
        .output()
        .map_err(WorkspaceError::Start)?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(WorkspaceError::CargoFailed(message));
    }
    parse(&output.stdout)
}

fn parse(metadata: &[u8]) -> Result<Vec<Crate>, WorkspaceError> {
    #[derive(Deserialize)]
    struct Metadata {
        packages: Vec<Package>,
    }
    #[derive(Deserialize)]
    struct Package {
        name: String,
        manifest_path: PathBuf,
        metadata: Value,
        dependencies: Vec<RawDependency>,
    }
    #[derive(Deserialize)]
    struct RawDependency {
        name: String,
        kind: Option<String>,
        path: Option<PathBuf>,
    }

    let metadata: Metadata = serde_json::from_slice(metadata)?;
    let dependency = |raw: RawDependency| {
        raw.path.map(|_| Dependency {
            name: raw.name,
            usage: match raw.kind.as_deref() {
                Some("dev") => Use::Tests,
                _ => Use::Build,
            },
        })
    };
    Ok(metadata
        .packages
        .into_iter()
        .map(|package| Crate {
            name: package.name,
            manifest: package.manifest_path,
            role: Role::parse(&package.metadata),
            dependencies: package
                .dependencies
                .into_iter()
                .filter_map(dependency)
                .collect(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_names_roles_and_workspace_dependencies() {
        let metadata = json!({ "packages": [{
            "name": "spwk-a",
            "manifest_path": "crates/a/Cargo.toml",
            "metadata": { "spwk": { "layer": 3, "kind": ["importer", "exporter"] } },
            "dependencies": [
                { "name": "serde", "kind": null },
                { "name": "spwk-b", "kind": null, "path": "crates/b" },
                { "name": "spwk-c", "kind": "dev", "path": "crates/c" },
            ],
        }]});
        let crates = parse(metadata.to_string().as_bytes()).unwrap();
        assert_eq!(
            crates,
            [Crate {
                name: "spwk-a".to_owned(),
                manifest: PathBuf::from("crates/a/Cargo.toml"),
                role: Ok(Role {
                    layer: 3,
                    kinds: vec![Kind::Importer, Kind::Exporter],
                }),
                dependencies: vec![
                    Dependency {
                        name: "spwk-b".to_owned(),
                        usage: Use::Build,
                    },
                    Dependency {
                        name: "spwk-c".to_owned(),
                        usage: Use::Tests,
                    },
                ],
            }]
        );
    }

    #[test]
    fn refuses_missing_and_unknown_metadata() {
        for metadata in [
            json!(null),
            json!({ "other": {} }),
            json!({ "spwk": { "layer": 1 } }),
            json!({ "spwk": { "kind": "domain" } }),
            json!({ "spwk": { "layer": 5, "kind": "domain" } }),
            json!({ "spwk": { "layer": 1, "kind": "helper" } }),
            json!({ "spwk": { "layer": 1, "kind": [] } }),
            json!({ "spwk": { "layer": 1, "kind": "domain", "owner": "x" } }),
        ] {
            assert!(Role::parse(&metadata).is_err(), "{metadata}");
        }
    }
}
