// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The opt-in test with the user's own plans, which are never part of the repository.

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
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;

use crate::api::AnyrailImporter;
use crate::api::AnyrailLayoutImporter;

/// The variable with a folder of plans.
const FOLDER: &str = "SPWK_REAL_LAYOUTS";
/// The largest gap in millimetres that a plan may have at a joint.
const LARGEST_GAP: f64 = 16.0;

/// Every plan in `folder` and the folders within it.
fn plans(folder: &Path) -> Vec<PathBuf> {
    let mut plans = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let extension = path.extension().and_then(OsStr::to_str);
            if path.is_dir() {
                folders.push(path);
            } else if extension.is_some_and(|extension| extension.eq_ignore_ascii_case("any")) {
                plans.push(path);
            }
        }
    }
    plans.sort();
    plans
}

/// The standard error itself, which the test runner does not hide.
fn tell(line: &str) {
    writeln!(std::io::stderr().lock(), "{line}").unwrap();
}

/// Numbers by what they count.
#[derive(Default)]
struct Counts(BTreeMap<String, usize>);

impl Counts {
    fn add(&mut self, what: impl Into<String>, number: usize) {
        *self.0.entry(what.into()).or_default() += number;
    }

    fn tell(&self, title: &str) {
        for (what, number) in &self.0 {
            tell(&format!("{title}: {what}: {number}"));
        }
    }
}

/// Imports the articles of a plan and finds them again in its layout.
fn count_articles(counts: &mut Counts, file: &[u8], layout: &ImportedLayout) {
    let read = AnyrailImporter.read(file, "").unwrap();
    counts.add("articles", read.set.articles().len());
    counts.add("articles without track", read.other_entries);
    for skipped in &read.skipped {
        counts.add(format!("articles skipped: {:?}", skipped.reason), 1);
    }
    let catalogue = Catalogue::of(vec![Arc::new(read.set)]);
    let import = LayoutImport::new(layout, &catalogue, Suggestions::Unconfirmed).unwrap();
    for group in import.groups() {
        assert_ne!(group.recognition, Recognition::OtherShape, "{group:?}");
        if let Recognition::Article(_) = group.recognition {
            counts.add("pieces of these articles", group.count);
        }
    }
}

#[test]
fn real_plans_are_read_whole_and_stay_connected() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return tell("real AnyRail plans: skipped, because SPWK_REAL_LAYOUTS is not set");
    };
    let mut counts = Counts::default();
    for path in plans(Path::new(&folder)) {
        let name = path.display().to_string();
        counts.add("plans", 1);
        let file = fs::read(path).unwrap();
        let layout = match AnyrailLayoutImporter.read(&file) {
            Ok(layout) => layout,
            Err(ImportError::OtherVersion(version)) => {
                counts.add(format!("refused: {version}"), 1);
                continue;
            }
            Err(error) => panic!("{name}: {error}"),
        };
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
        let import = import.unwrap_or_else(|error| panic!("{name}: {error}"));
        for problem in import.problems() {
            let kind = &problem.kind;
            if let LayoutProblemKind::Gap(gap) = kind {
                assert!(gap.millimetres() < LARGEST_GAP, "{name}: {problem:?}");
                counts.add("told: Gap", 1);
                continue;
            }
            let is_of_scale = matches!(
                kind,
                LayoutProblemKind::NoScale | LayoutProblemKind::UnknownScale(_)
            );
            assert!(is_of_scale, "{name}: {problem:?}");
            counts.add(format!("told: {kind:?}"), 1);
        }
        for (what, number) in &layout.left_out {
            counts.add(format!("left out: {what:?}"), *number);
        }
        let track = import.project().track();
        let connections = track.connections().count();
        assert_eq!(connections, layout.joints.len(), "{name}");
        assert!(import.unshaped().is_empty(), "{name}");
        let heights = track.heights();
        let steepest = track.pieces().flat_map(|piece| heights.rises(piece));
        let steepest = steepest.map(|rise| rise.grade.percent().abs());
        let steepest = steepest.fold(0.0, f64::max);
        if !heights.is_empty() {
            tell(&format!("{name}: steepest grade {steepest:.1} %"));
        }
        count_articles(&mut counts, &file, &layout);
        counts.add("layers", layout.layers.len());
        counts.add("pieces", layout.pieces.len());
        counts.add("joints", layout.joints.len());
        counts.add("drawings", import.drawings());
    }
    counts.tell("real AnyRail plans");
}
