// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The opt-in test with real layouts, which are never part of the repository.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Recognition;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_track::api::EndpointRef;

use crate::api::XtrackcadImporter;
use crate::api::XtrackcadLayoutImporter;

/// The variable with a folder of layouts, and of parameter files that know their articles.
const FOLDER: &str = "SPWK_REAL_LAYOUTS";

/// Every file below `folder` whose name ends in one of `extensions`.
fn files(folder: &Path, extensions: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let extension = path.extension().and_then(OsStr::to_str);
            if path.is_dir() {
                folders.push(path);
            } else if extension.is_some_and(|own| extensions.contains(&own)) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The standard error itself, which the test runner does not hide.
fn tell(line: &str) {
    writeln!(std::io::stderr().lock(), "{line}").unwrap();
}

#[test]
fn real_layouts_are_read_whole_and_stay_connected() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return tell("real layouts: skipped, because SPWK_REAL_LAYOUTS is not set");
    };
    let folder = Path::new(&folder);
    let sets = files(folder, &["xtp", "xtq"])
        .into_iter()
        .filter_map(|path| {
            let read = XtrackcadImporter.read(&fs::read(path).unwrap(), "").ok()?;
            Some(Arc::new(read.set))
        });
    let catalogue = Catalogue::of(sets.collect());
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for path in files(folder, &["xtc", "xtce"]) {
        let name = path.display().to_string();
        let layout = XtrackcadLayoutImporter.read(&fs::read(path).unwrap());
        let layout = layout.unwrap_or_else(|error| panic!("{name}: {error}"));
        for problem in &layout.problems {
            let is_unread = matches!(
                problem.kind,
                LayoutProblemKind::Damaged | LayoutProblemKind::CutOff
            );
            assert!(!is_unread, "{name}: {problem:?}");
            let kind = if let LayoutProblemKind::Gap(gap) = &problem.kind {
                assert!(gap.millimetres() < 100.0, "{name}: {problem:?}");
                "gaps".to_owned()
            } else {
                format!("{:?}", problem.kind)
            };
            *counts.entry(kind).or_default() += 1;
        }
        let (pieces, joints) = (layout.pieces.len(), layout.joints.len());
        for (what, count) in &layout.left_out {
            *counts.entry(format!("left out: {what:?}")).or_default() += count;
        }
        let import = LayoutImport::new(&layout, &catalogue, Suggestions::Unconfirmed);
        let import = import.unwrap_or_else(|error| panic!("{name}: {error}"));
        let track = import.project().track();
        assert_eq!(
            track.pieces().len() + import.unshaped().len(),
            pieces,
            "{name}"
        );
        if import.unshaped().is_empty() {
            assert_eq!(track.connections().count(), joints, "{name}");
        }
        let heights = track.heights();
        let ends = track.pieces().flat_map(|piece| {
            let ends = piece.endpoints().map(|(index, _)| index);
            ends.map(|index| EndpointRef {
                piece: piece.id,
                index,
            })
        });
        let known = ends.filter_map(|end| heights.at(end)).count();
        let steepest = track.pieces().flat_map(|piece| heights.rises(piece));
        let steepest = steepest.map(|rise| rise.grade.percent().abs());
        let steepest = steepest.fold(0.0, f64::max);
        if known > 0 {
            tell(&format!(
                "{name}: {known} heights, steepest grade {steepest:.1} %"
            ));
        }
        for (what, count) in [
            ("layouts", 1),
            ("pieces", pieces),
            ("joints", joints),
            ("drawings", import.drawings()),
            ("notes", import.notes()),
            ("vehicles", layout.vehicles.len()),
            ("left out for their shape", import.unshaped().len()),
        ] {
            *counts.entry(what.to_owned()).or_default() += count;
        }
        for group in import.groups() {
            let what = match group.recognition {
                Recognition::Article(_) => "recognised",
                Recognition::OtherShape => "of another shape",
                Recognition::Unknown => "unknown",
                Recognition::Nameless => "nameless",
            };
            *counts.entry(what.to_owned()).or_default() += group.count;
            if group.is_derived {
                *counts.entry("with derived ways".to_owned()).or_default() += group.count;
            }
        }
    }
    tell(&format!("real layouts: {counts:?}"));
}

#[test]
fn real_parameter_files_are_read() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return tell("real parameter files: skipped, because SPWK_REAL_LAYOUTS is not set");
    };
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for path in files(Path::new(&folder), &["xtp", "xtq"]) {
        let name = path.display().to_string();
        let read = XtrackcadImporter.read(&fs::read(path).unwrap(), "");
        let read = read.unwrap_or_else(|error| panic!("{name}: {error}"));
        for skipped in &read.skipped {
            tell(&format!(
                "{name}:{}: {:?}: {}",
                skipped.line.unwrap_or_default(),
                skipped.reason,
                skipped.name
            ));
            *counts
                .entry(format!("skipped: {:?}", skipped.reason))
                .or_default() += 1;
        }
        for (what, count) in [
            ("files", 1),
            ("articles", read.set.articles().len()),
            ("other entries", read.other_entries),
        ] {
            *counts.entry(what.to_owned()).or_default() += count;
        }
    }
    tell(&format!("real parameter files: {counts:?}"));
}
