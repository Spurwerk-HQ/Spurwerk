// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opt-in test with the user's own plans, which never enter the repository.

use std::path::Path;
use std::{env, fs};

use spwk_spike_wintrack_import::{ArticleShapes, Issue, Layout, Plan};

use crate::encode::encode;

/// Names the folder with the user's own plans.
const PLANS_VARIABLE: &str = "SPWK_REAL_LAYOUTS";
/// Largest gap at a joint in millimetres that a plan may contain.
const LARGEST_GAP: f64 = 5.0;
/// Largest height difference at a joint in millimetres that a plan may contain.
const LARGEST_STEP: f64 = 13.0;

#[test]
fn imports_the_users_plans_without_loss() {
    let Some(folder) = env::var_os(PLANS_VARIABLE) else {
        #[expect(clippy::print_stderr, reason = "a skipped test has to be visible")]
        {
            eprintln!("skipped: {PLANS_VARIABLE} is not set");
        }
        return;
    };
    let plans = read_plans(Path::new(&folder));
    assert!(
        !plans.is_empty(),
        "{PLANS_VARIABLE} names a folder without plans"
    );
    let shapes = ArticleShapes::learn(plans.iter().map(|(_, plan)| plan));
    for (name, plan) in &plans {
        let layout = Layout::from_plan(plan, &shapes);
        assert_eq!(
            layout.items.len(),
            plan.objects.len(),
            "{name}: every object is imported"
        );
        for issue in &layout.issues {
            let is_accepted = match issue {
                Issue::UnknownLibraryObject(_) => true,
                Issue::UnresolvedEndpoint(at) => {
                    plan.object(at.object).unwrap().connections[at.endpoint].is_none()
                }
                Issue::JointGap { distance, .. } => *distance < LARGEST_GAP,
                Issue::HeightStep { step, .. } => *step <= LARGEST_STEP,
                Issue::UnknownDrawing(_) | Issue::AmbiguousJoint(_) | _ => false,
            };
            assert!(is_accepted, "{name}: {issue:?}");
        }
    }
}

/// Reads all plans and checks that writing them again gives the same bytes.
fn read_plans(folder: &Path) -> Vec<(String, Plan)> {
    let mut plans = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if !path
            .extension()
            .is_some_and(|found| found.eq_ignore_ascii_case("tra"))
        {
            continue;
        }
        let name = path.display().to_string();
        let bytes = fs::read(&path).unwrap();
        let plan = Plan::parse(&bytes).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(encode(&plan) == bytes, "{name}: the model lost content");
        plans.push((name, plan));
    }
    plans
}
