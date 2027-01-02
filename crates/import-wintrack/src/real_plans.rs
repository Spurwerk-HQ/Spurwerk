// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The opt-in test with the user's own plans, which are never part of the repository.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use spwk_catalogue::api::Catalogue;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;

use crate::api::WintrackImporter;

/// The variable with a folder of plans.
const FOLDER: &str = "SPWK_REAL_LAYOUTS";
/// The largest gap in millimetres that a plan may have at a joint.
const LARGEST_GAP: f64 = 5.0;

/// Every plan directly in `folder`.
fn plans(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap();
    let paths = entries.map(|entry| entry.unwrap().path());
    let is_plan = |path: &PathBuf| {
        let extension = path.extension().and_then(OsStr::to_str);
        extension.is_some_and(|extension| extension.eq_ignore_ascii_case("tra"))
    };
    let mut plans: Vec<_> = paths.filter(is_plan).collect();
    plans.sort();
    plans
}

/// The standard error itself, which the test runner does not hide.
fn tell(line: &str) {
    writeln!(std::io::stderr().lock(), "{line}").unwrap();
}

#[test]
fn real_plans_are_read_whole_and_stay_connected() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return tell("real plans: skipped, because SPWK_REAL_LAYOUTS is not set");
    };
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for path in plans(Path::new(&folder)) {
        let name = path.display().to_string();
        let layout = WintrackImporter.read(&fs::read(path).unwrap());
        let layout = layout.unwrap_or_else(|error| panic!("{name}: {error}"));
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
        let import = import.unwrap_or_else(|error| panic!("{name}: {error}"));
        let mut count = |what: String, count| *counts.entry(what).or_default() += count;
        for problem in import.problems() {
            let kind = &problem.kind;
            if let LayoutProblemKind::Gap(gap) = kind {
                assert!(gap.millimetres() < LARGEST_GAP, "{name}: {problem:?}");
                count("gaps".to_owned(), 1);
                continue;
            }
            let is_expected = matches!(
                kind,
                LayoutProblemKind::NoScale | LayoutProblemKind::MissingEnds(_)
            );
            assert!(is_expected, "{name}: {problem:?}");
            count(format!("{kind:?}"), 1);
        }
        for (what, number) in &layout.left_out {
            count(format!("left out: {what:?}"), *number);
        }
        let track = import.project().track();
        assert_eq!(track.connections().count(), layout.joints.len(), "{name}");
        let heights = track.heights();
        let steepest = track.pieces().flat_map(|piece| heights.rises(piece));
        let steepest = steepest.map(|rise| rise.grade.percent().abs());
        let steepest = steepest.fold(0.0, f64::max);
        let steps = track.connections().filter(|joint| {
            let [one, other] = joint.ends().map(|end| heights.at(end));
            one != other
        });
        let steps = steps.count();
        if !heights.is_empty() {
            tell(&format!(
                "{name}: steepest grade {steepest:.1} %, {steps} steps"
            ));
        }
        for (what, number) in [
            ("plans", 1),
            ("layers", layout.layers.len()),
            ("pieces", layout.pieces.len()),
            ("suggested", import.suggested()),
            ("joints", layout.joints.len()),
            ("drawings", import.drawings()),
            ("markers", import.markers()),
            ("left out for their shape", import.unshaped().len()),
        ] {
            count(what.to_owned(), number);
        }
    }
    tell(&format!("real plans: {counts:?}"));
}
