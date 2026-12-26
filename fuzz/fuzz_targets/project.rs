// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a Project file that anyone could have written, saves what it holds, checks its plan and
//! draws it on paper.
//!
//! An input that starts like an archive is the file. Any other holds the JSON of its entries,
//! separated by [`SEPARATOR`], the manifest first.

#![no_main]

use std::time::Duration;
use std::time::Instant;

use libfuzzer_sys::fuzz_target;
use spwk_document::api::PageFormat;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanStyle;
use spwk_document_builder::api::plan_scales;
use spwk_document_builder::api::track_plan;
use spwk_format_project::api::ProjectFile;
use spwk_format_project::api::file_of;
use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::Overlaps;
use spwk_plan_check::api::PlanCheck;
use spwk_plan_check::api::StrandedTrack;
use spwk_ports_storage::api::Storage;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;

const ARCHIVE: &[u8] = b"PK";
const SEPARATOR: &str = "\n---\n";
/// The version of the program that the samples name.
const VERSION: &str = "1.0.0";
/// How long the checks of a plan may take, well below the time that an input has.
const CHECK_TIME: Duration = Duration::from_secs(2);

fuzz_target!(|input: &[u8]| {
    if input.starts_with(ARCHIVE) {
        open(input);
    } else if let Some(file) = str::from_utf8(input).ok().and_then(assembled) {
        open(&file);
    }
});

fn assembled(input: &str) -> Option<Vec<u8>> {
    let mut entries = input.split(SEPARATOR).map(str::as_bytes);
    let manifest = entries.next()?;
    let parts = [entries.next()?, entries.next()?, entries.next()?];
    let attachments: Vec<_> = entries.collect();
    file_of(manifest, parts, &attachments)
}

fn open(file: &[u8]) {
    let mut storage = ProjectFile::new(VERSION);
    let Ok(opened) = storage.read(file) else {
        return;
    };
    check(&opened.scope);
    draw(&opened.scope);
    let Ok(saved) = storage.write(&opened.scope) else {
        return;
    };
    let again = ProjectFile::new(VERSION).read(&saved);
    let again = again.expect("a saved file opens").scope;
    assert_eq!(again.settings(), opened.scope.settings());
    assert_eq!(again.track(), opened.scope.track());
}

/// Checks the plan until the time is up, as a newer plan ends the checks in the program.
fn check(project: &Project) {
    let rules = PlanCheck::new(vec![
        Box::new(MinimumRadius),
        Box::new(Overlaps),
        Box::new(LooseEnds),
        Box::new(StrandedTrack),
    ]);
    let start = Instant::now();
    let _findings = rules.findings(project, &|| start.elapsed() > CHECK_TIME);
}

/// Draws the plan in the largest scale that is offered for it.
fn draw(project: &Project) {
    let request = DocumentRequest {
        language: "en-GB".to_owned(),
        lengths: LengthUnit::Millimetres,
        date: None,
        page: PageFormat::default(),
    };
    let style = PlanStyle::default();
    let offered = plan_scales(project, request.page, style).into_iter().next();
    if let Some(offered) = offered {
        let scale = offered.scale;
        let document = track_plan(project, &request, PlanOptions { scale, style });
        assert!(document.is_some(), "an offered scale fits");
    }
}
