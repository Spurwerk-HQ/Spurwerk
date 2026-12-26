// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The licences and copyright notices of the crates in the programs (ADR-0022 rule 2).

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::env::consts;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;

use crate::repository::Repository;
use crate::repository::cargo_command;

const PROGRAM_CRATE: &str = "spwk-app";
/// What follows the architecture in the target of the packages that this platform builds.
const SYSTEM: &str = if cfg!(windows) {
    "pc-windows-msvc"
} else {
    "unknown-linux-gnu"
};
/// How the names of files with a licence or a notice start.
const NOTICE_FILES: [&str; 5] = ["licen", "copying", "copyright", "notice", "unlicense"];
/// The notices of the standard library, below the folder of the toolchain.
const RUST_NOTICES: &str = "share/doc/rust/COPYRIGHT-library.html";
const SEPARATOR: &str = "\n\n----------------------------------------\n\n";

/// Why the notices could not be collected.
#[derive(Debug, thiserror::Error)]
pub(crate) enum NoticeError {
    #[error("`{program}` could not run: {source}")]
    Start {
        program: &'static str,
        source: io::Error,
    },
    #[error("`{program}` failed: {message}")]
    Failed {
        program: &'static str,
        message: String,
    },
    #[error("the output of `cargo metadata` could not be read: {0}")]
    Metadata(#[from] serde_json::Error),
    #[error("the workspace has no crate `{PROGRAM_CRATE}`")]
    NoProgram,
    #[error("{0} names no licence")]
    NoLicence(String),
    #[error("{path} could not be read: {source}")]
    Read { path: PathBuf, source: io::Error },
}

#[derive(Debug, Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    resolve: Resolve,
    target_directory: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    #[serde(default)]
    authors: Vec<String>,
    /// Absent for a crate of this workspace.
    source: Option<String>,
    manifest_path: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Debug, Deserialize)]
struct Node {
    id: String,
    deps: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
struct Dependency {
    pkg: String,
    dep_kinds: Vec<DependencyUse>,
}

#[derive(Debug, Deserialize)]
struct DependencyUse {
    /// Absent for a dependency that goes into the program.
    kind: Option<String>,
}

/// What the programs are made of on this computer's platform.
#[derive(Debug)]
pub(crate) struct Dependencies {
    metadata: Metadata,
    program: usize,
}

impl Dependencies {
    pub(crate) fn load(repository: &Repository) -> Result<Self, NoticeError> {
        let target = format!("{}-{SYSTEM}", consts::ARCH);
        let mut command = cargo_command(repository);
        command
            .args(["metadata", "--locked", "--format-version", "1"])
            .args(["--filter-platform", &target]);
        Self::parse(&output(&mut command, "cargo metadata")?)
    }

    fn parse(metadata: &[u8]) -> Result<Self, NoticeError> {
        let metadata: Metadata = serde_json::from_slice(metadata)?;
        let mut packages = metadata.packages.iter();
        let program = packages.position(|package| package.name == PROGRAM_CRATE);
        let program = program.ok_or(NoticeError::NoProgram)?;
        Ok(Self { metadata, program })
    }

    /// The version of the programs.
    pub(crate) fn version(&self) -> &str {
        let program = self.metadata.packages.get(self.program);
        program.map_or("", |program| &program.version)
    }

    pub(crate) fn target_folder(&self) -> &Path {
        &self.metadata.target_directory
    }

    /// The crates of others that go into the programs and into the crates `further` of the
    /// workspace, by name and version.
    fn foreign(&self, further: &[&str]) -> Vec<&Package> {
        let nodes: BTreeMap<_, _> = self
            .metadata
            .resolve
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();
        let packages = self.metadata.packages.iter().enumerate();
        let ours = packages.filter(|(index, package)| {
            *index == self.program || further.contains(&package.name.as_str())
        });
        let mut waiting: Vec<&str> = ours.map(|(_, package)| package.id.as_str()).collect();
        let mut used = BTreeSet::new();
        while let Some(id) = waiting.pop() {
            if !used.insert(id) {
                continue;
            }
            let dependencies = nodes.get(id).into_iter().flat_map(|node| &node.deps);
            let linked = dependencies.filter(|one| one.dep_kinds.iter().any(|k| k.kind.is_none()));
            waiting.extend(linked.map(|dependency| dependency.pkg.as_str()));
        }
        let packages = self.metadata.packages.iter();
        let mut foreign: Vec<_> = packages
            .filter(|package| package.source.is_some() && used.contains(package.id.as_str()))
            .collect();
        foreign.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
        foreign
    }

    /// The names and versions of the crates of others in the programs, sorted.
    pub(crate) fn crates(&self) -> impl Iterator<Item = (&str, &str)> {
        let foreign = self.foreign(&[]).into_iter();
        foreign.map(|package| (package.name.as_str(), package.version.as_str()))
    }

    /// The licence expressions of these crates, each once.
    pub(crate) fn licences(&self) -> Result<Vec<String>, NoticeError> {
        let foreign = self.foreign(&[]).into_iter();
        let licences: Result<BTreeSet<_>, _> = foreign.map(Package::licence).collect();
        Ok(licences?.into_iter().map(str::to_owned).collect())
    }

    /// One text with the licence of every crate and the notices that its package holds, for the
    /// programs and the crates `further` of the workspace.
    pub(crate) fn notices(&self, further: &[&str]) -> Result<String, NoticeError> {
        let mut parts = vec!["The programs contain these Rust crates.".to_owned()];
        for package in self.foreign(further) {
            parts.push(package.notice()?);
        }
        Ok(parts.join(SEPARATOR) + "\n")
    }
}

impl Package {
    fn licence(&self) -> Result<&str, NoticeError> {
        let licence = self.license.as_deref();
        licence.ok_or_else(|| NoticeError::NoLicence(self.name.clone()))
    }

    fn notice(&self) -> Result<String, NoticeError> {
        let Self { name, version, .. } = self;
        let licence = self.licence()?;
        let mut head = format!("{name} {version}\nLicence: {licence}");
        if !self.authors.is_empty() {
            head.push_str("\nAuthors: ");
            head.push_str(&self.authors.join(", "));
        }
        let mut parts = vec![head];
        let folder = self.manifest_path.parent();
        for path in folder.map(notice_files).transpose()?.unwrap_or_default() {
            let content = fs::read(&path).map_err(|source| NoticeError::Read { path, source })?;
            let content = String::from_utf8_lossy(&content).replace("\r\n", "\n");
            parts.push(content.trim_end().to_owned());
        }
        Ok(parts.join("\n\n"))
    }
}
/// The notices of the Rust standard library, which every program contains.
pub(crate) fn of_rust(repository: &Repository) -> Result<Vec<u8>, NoticeError> {
    let mut command = Command::new("rustc");
    command
        .args(["--print", "sysroot"])
        .current_dir(repository.root());
    let folder = output(&mut command, "rustc")?;
    let path = Path::new(String::from_utf8_lossy(&folder).trim()).join(RUST_NOTICES);
    fs::read(&path).map_err(|source| NoticeError::Read { path, source })
}

/// The files in `folder` with a licence or a notice, sorted by name.
fn notice_files(folder: &Path) -> Result<Vec<PathBuf>, NoticeError> {
    let failed = |source| NoticeError::Read {
        path: folder.to_path_buf(),
        source,
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if NOTICE_FILES.iter().any(|start| name.starts_with(start)) && entry.path().is_file() {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

fn output(command: &mut Command, program: &'static str) -> Result<Vec<u8>, NoticeError> {
    let output = command
        .output()
        .map_err(|source| NoticeError::Start { program, source })?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(NoticeError::Failed { program, message })
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use serde_json::json;
    use spwk_testkit::api::TestFolder;

    use super::*;

    fn package(name: &str, folder: &Path) -> Value {
        json!({
            "id": name, "name": name, "version": "1.2.3", "license": "MIT",
            "authors": ["Ada"], "source": "registry",
            "manifest_path": folder.join("Cargo.toml"),
        })
    }

    /// The program uses `linked`, which uses `deep`; `tool` only builds it.
    fn metadata(folder: &Path) -> Value {
        let mut program = package(PROGRAM_CRATE, folder);
        program["source"] = Value::Null;
        json!({
            "target_directory": "target",
            "packages": [
                package("tool", folder), package("linked", folder), program,
                package("deep", folder),
            ],
            "resolve": {"nodes": [
                {"id": PROGRAM_CRATE, "deps": [
                    {"pkg": "linked", "dep_kinds": [{"kind": null}]},
                    {"pkg": "tool", "dep_kinds": [{"kind": "build"}, {"kind": "dev"}]},
                ]},
                {"id": "linked", "deps": [{"pkg": "deep", "dep_kinds": [{"kind": null}]}]},
                {"id": "deep", "deps": []},
                {"id": "tool", "deps": []},
            ]},
        })
    }

    #[test]
    fn names_what_goes_into_the_program_with_its_notices() {
        let folder = TestFolder::new();
        fs::write(folder.path().join("LICENSE-MIT"), "The terms\r\n").unwrap();
        fs::write(folder.path().join("README.md"), "Read me").unwrap();
        let metadata = metadata(folder.path()).to_string();
        let dependencies = Dependencies::parse(metadata.as_bytes()).unwrap();
        assert_eq!(dependencies.version(), "1.2.3");
        let notices = dependencies.notices(&[]).unwrap();
        let parts: Vec<_> = notices.split(SEPARATOR).skip(1).collect();
        let of = |name| format!("{name} 1.2.3\nLicence: MIT\nAuthors: Ada\n\nThe terms");
        assert_eq!(parts, [of("deep"), of("linked") + "\n"]);
        let notices = dependencies.notices(&["tool"]).unwrap();
        assert!(notices.contains(&of("tool")));
    }

    #[test]
    fn a_crate_without_a_licence_is_an_error() {
        let folder = TestFolder::new();
        let mut metadata = metadata(folder.path());
        metadata["packages"][3]["license"] = Value::Null;
        let dependencies = Dependencies::parse(metadata.to_string().as_bytes()).unwrap();
        let result = dependencies.notices(&[]);
        assert!(matches!(result, Err(NoticeError::NoLicence(name)) if name == "deep"));
    }
}
