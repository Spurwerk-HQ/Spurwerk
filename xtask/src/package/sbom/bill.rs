// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A bill of materials in `CycloneDX` 1.7.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::time::Duration;
use std::time::SystemTime;

use serde::Deserialize;
use serde::Serialize;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::date::Date;
use crate::package::guid;

const LOCAL: &str = "path+file://";
/// The part that stands for the package itself.
const PACKAGE: &str = "package";
const SECONDS_PER_DAY: u64 = 86_400;

/// A part, of which only the reference and the package URL are read.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct Component {
    #[serde(rename = "bom-ref")]
    reference: String,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

#[derive(Clone, Debug, Deserialize)]
struct Metadata {
    tools: Vec<Value>,
    component: Component,
}

#[derive(Clone, Debug, Deserialize)]
struct Dependency {
    #[serde(rename = "ref")]
    from: String,
    #[serde(rename = "dependsOn", default)]
    to: Vec<String>,
}

/// The parts of one program, as `cargo cyclonedx` writes them.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct ProgramBill {
    metadata: Metadata,
    components: Vec<Component>,
    dependencies: Vec<Dependency>,
}

/// The parts of a package and what each of them is made of.
#[derive(Clone, Debug, Default)]
pub(super) struct Bill {
    tools: Vec<Value>,
    components: BTreeMap<String, Component>,
    dependencies: BTreeMap<String, BTreeSet<String>>,
}

impl Component {
    #[cfg(test)]
    pub(super) fn reference(&self) -> &str {
        &self.reference
    }

    /// The value of a field that holds text, such as `version`.
    #[cfg(test)]
    pub(super) fn text(&self, field: &str) -> Option<&str> {
        self.rest.get(field)?.as_str()
    }

    #[cfg(test)]
    pub(super) fn first_hash(&self) -> Option<&str> {
        self.rest.get("hashes")?.get(0)?.get("content")?.as_str()
    }

    /// The same part under names that hold no path of this computer.
    fn without_paths(mut self) -> Self {
        if self.reference.starts_with(LOCAL) {
            self.reference = portable(&self.reference);
            self.rest.insert("purl".to_owned(), json!(self.reference));
        }
        self
    }
}

impl ProgramBill {
    pub(super) fn parse(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

impl Bill {
    /// Adds the program `name` with every crate in it.
    pub(super) fn add_program(&mut self, name: &str, program: &ProgramBill) {
        let ProgramBill {
            metadata,
            components,
            dependencies,
        } = program.clone();
        self.tools = metadata.tools;
        let root = metadata.component.reference.clone();
        // Both programs come from one crate, so each needs a reference of its own.
        let rename = |reference: &str| {
            if reference == root {
                name.to_owned()
            } else {
                portable(reference)
            }
        };
        let mut component = metadata.component.without_paths();
        name.clone_into(&mut component.reference);
        self.add_part(component);
        for component in components {
            let component = component.without_paths();
            self.components
                .insert(component.reference.clone(), component);
        }
        for Dependency { from, to } in dependencies {
            let parts = to.iter().map(|part| rename(part));
            self.dependencies
                .entry(rename(&from))
                .or_default()
                .extend(parts);
        }
    }

    /// Adds a part that the package holds itself.
    pub(super) fn add_part(&mut self, component: Component) {
        let parts = self.dependencies.entry(PACKAGE.to_owned()).or_default();
        parts.insert(component.reference.clone());
        self.components
            .insert(component.reference.clone(), component);
    }

    /// The text of the file for the package `name`, written at `time` in seconds since 1970.
    ///
    /// The serial number follows from the content, so that two builds give the same file.
    pub(super) fn write(
        &self,
        name: &str,
        version: &str,
        time: u64,
    ) -> Result<String, serde_json::Error> {
        let dependencies: Vec<_> = self
            .dependencies
            .iter()
            .map(|(from, to)| json!({ "ref": from, "dependsOn": to }))
            .collect();
        let mut bill = json!({
            "bomFormat": "CycloneDX",
            "specVersion": "1.7",
            "version": 1,
            "metadata": {
                "timestamp": timestamp(time),
                "tools": self.tools,
                "component": {
                    "type": "application",
                    "bom-ref": PACKAGE,
                    "name": name,
                    "version": version,
                    "licenses": [{ "expression": "GPL-3.0-or-later" }],
                },
            },
            "components": self.components.values().collect::<Vec<_>>(),
            "dependencies": dependencies,
        });
        let serial_number = format!("urn:uuid:{}", guid::uuid(&serde_json::to_vec(&bill)?));
        if let Some(fields) = bill.as_object_mut() {
            fields.insert("serialNumber".to_owned(), json!(serial_number));
        }
        Ok(serde_json::to_string_pretty(&bill)? + "\n")
    }
}

/// The package URL for a crate of this workspace, and any other reference unchanged.
///
/// Cargo writes `path+file:///…/folder#name@version`, or `…/name#version` where the folder has the
/// name of the crate.
fn portable(reference: &str) -> String {
    let Some((path, id)) = reference
        .strip_prefix(LOCAL)
        .and_then(|rest| rest.split_once('#'))
    else {
        return reference.to_owned();
    };
    if id.contains('@') {
        return format!("pkg:cargo/{id}");
    }
    let folder = path.rsplit('/').next().unwrap_or(path);
    format!("pkg:cargo/{folder}@{id}")
}

/// The moment `time` in seconds since 1970 as ISO 8601 in UTC.
fn timestamp(time: u64) -> String {
    let date = Date::of(SystemTime::UNIX_EPOCH + Duration::from_secs(time));
    let seconds = time % SECONDS_PER_DAY;
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{date}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::io;
    use std::io::Write as _;
    use std::path::Path;

    use jsonschema::Retrieve;
    use jsonschema::Uri;

    use super::*;

    /// Names the folder with the published schema files of `CycloneDX` 1.7.
    const SCHEMAS: &str = "SPWK_CYCLONEDX_SCHEMAS";
    /// Names a folder with bills to check as well.
    const BILLS: &str = "SPWK_SBOMS";
    const TIME: u64 = 1_798_156_800 + 3_661;
    const PROGRAM: &str = r#"{
        "metadata": {
            "tools": [{ "vendor": "CycloneDX", "name": "cargo-cyclonedx", "version": "0.5.10" }],
            "component": {
                "type": "application",
                "bom-ref": "path+file:///C:/work/crates/app#spwk-app@1.0.0",
                "name": "spurwerk",
                "version": "1.0.0",
                "purl": "pkg:cargo/spwk-app@1.0.0?download_url=file://.#src/bin/spurwerk.rs"
            }
        },
        "components": [
            {
                "type": "library",
                "bom-ref": "path+file:///C:/work/crates/geometry#1.0.0",
                "name": "geometry",
                "version": "1.0.0",
                "purl": "pkg:cargo/geometry@1.0.0?download_url=file://..\\geometry"
            },
            {
                "type": "library",
                "bom-ref": "registry+https://github.com/rust-lang/crates.io-index#glam@0.34.3",
                "name": "glam",
                "version": "0.34.3",
                "purl": "pkg:cargo/glam@0.34.3"
            }
        ],
        "dependencies": [
            {
                "ref": "path+file:///C:/work/crates/app#spwk-app@1.0.0",
                "dependsOn": ["path+file:///C:/work/crates/geometry#1.0.0"]
            },
            {
                "ref": "path+file:///C:/work/crates/geometry#1.0.0",
                "dependsOn": ["registry+https://github.com/rust-lang/crates.io-index#glam@0.34.3"]
            },
            { "ref": "registry+https://github.com/rust-lang/crates.io-index#glam@0.34.3" }
        ]
    }"#;

    fn bill() -> Bill {
        let program = ProgramBill::parse(PROGRAM).unwrap();
        let mut bill = Bill::default();
        bill.add_program("spurwerk", &program);
        bill.add_program("spurwerk-headless", &program);
        let font = json!({ "type": "file", "bom-ref": "font", "name": "Font" });
        bill.add_part(serde_json::from_value(font).unwrap());
        bill
    }

    fn written(name: &str) -> Value {
        serde_json::from_str(&bill().write(name, "1.0.0", TIME).unwrap()).unwrap()
    }

    #[test]
    fn the_package_holds_both_programs_and_the_other_parts() {
        let written = written("Spurwerk.msi");
        let glam = "registry+https://github.com/rust-lang/crates.io-index#glam@0.34.3";
        let geometry = "pkg:cargo/geometry@1.0.0";
        assert_eq!(
            written["dependencies"],
            json!([
                { "ref": "package", "dependsOn": ["font", "spurwerk", "spurwerk-headless"] },
                { "ref": geometry, "dependsOn": [glam] },
                { "ref": glam, "dependsOn": [] },
                { "ref": "spurwerk", "dependsOn": [geometry] },
                { "ref": "spurwerk-headless", "dependsOn": [geometry] },
            ])
        );
        let components = written["components"].as_array().unwrap();
        assert_eq!(components.len(), 5);
        assert_eq!(written["metadata"]["timestamp"], "2026-12-25T01:01:01Z");
    }

    #[test]
    fn no_path_of_the_computer_is_left() {
        let text = bill().write("Spurwerk.msi", "1.0.0", TIME).unwrap();
        assert!(!text.contains("file:"), "{text}");
        assert!(!text.contains("work"), "{text}");
    }

    #[test]
    fn the_serial_number_follows_from_the_content() {
        let number = |name| written(name)["serialNumber"].clone();
        assert_eq!(number("a.msi"), number("a.msi"));
        assert_ne!(number("a.msi"), number("b.msi"));
    }

    /// Reads the schemas that the main one refers to.
    struct SchemaFolder(String);

    impl Retrieve for SchemaFolder {
        fn retrieve(
            &self,
            uri: &Uri<String>,
        ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
            let name = uri.path().as_str().rsplit('/').next().unwrap_or_default();
            Ok(serde_json::from_str(&fs::read_to_string(
                Path::new(&self.0).join(name),
            )?)?)
        }
    }

    #[test]
    fn follows_the_published_schema() {
        let Ok(folder) = env::var(SCHEMAS) else {
            let _written = writeln!(
                io::stderr(),
                "published schema: skipped, because {SCHEMAS} is not set"
            );
            return;
        };
        let schema = Path::new(&folder).join("bom-1.7.schema.json");
        let schema: Value = serde_json::from_str(&fs::read_to_string(schema).unwrap()).unwrap();
        let options = jsonschema::options().with_retriever(SchemaFolder(folder));
        let validator = options.build(&schema).unwrap();
        let mut bills = vec![written("Spurwerk.msi")];
        if let Ok(folder) = env::var(BILLS) {
            for (_, path) in crate::folder::files(Path::new(&folder)).unwrap() {
                if path.to_string_lossy().ends_with(".cdx.json") {
                    bills.push(serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap());
                }
            }
        }
        for bill in bills {
            let errors: Vec<_> = validator
                .iter_errors(&bill)
                .map(|e| e.to_string())
                .collect();
            assert!(errors.is_empty(), "{errors:#?}");
        }
    }
}
