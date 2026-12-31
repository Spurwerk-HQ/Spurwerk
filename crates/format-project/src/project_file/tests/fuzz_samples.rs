// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The samples of the fuzz target, which starts from them.

use super::*;

/// The version that the samples and the fuzz target name.
const PROGRAM: &str = "1.0.0";

const EMPTY: &str = include_str!("../../../../../fuzz/corpus/project/empty.txt");
const SMALL_LAYOUT: &str = include_str!("../../../../../fuzz/corpus/project/small-layout.txt");
const WITH_IMAGE: &[u8] = include_bytes!("../../../../../fuzz/corpus/project/with-image.spwk");
const REFUSED: [&str; 3] = [
    include_str!("../../../../../fuzz/corpus/project/bezier-without-length.txt"),
    include_str!("../../../../../fuzz/corpus/project/out-of-reach.txt"),
    include_str!("../../../../../fuzz/corpus/project/unknown-member.txt"),
];

fn opened(file: &[u8]) -> Opened<Project> {
    ProjectFile::new(PROGRAM).read(file).unwrap()
}

/// The file with the entries of `sample`.
fn assembled(sample: &str) -> Vec<u8> {
    let entries: Vec<_> = sample.split("\n---\n").map(str::as_bytes).collect();
    let [manifest, project, articles, track, files @ ..] = entries.as_slice() else {
        panic!("an entry is missing");
    };
    file_of(manifest, [project, articles, track], files).unwrap()
}

#[test]
fn whole_samples_lead_past_the_first_check() {
    for sample in [EMPTY, SMALL_LAYOUT] {
        assert_eq!(opened(&assembled(sample)).access, Access::Editable);
    }
    let [_, (_, small_layout)] = sample::all();
    assert_eq!(opened(&assembled(SMALL_LAYOUT)).scope, small_layout);
}

#[test]
fn a_sample_is_an_archive_with_an_image_and_a_part_of_an_extension() {
    let with_image = opened(WITH_IMAGE);
    assert_eq!(with_image.access, Access::Editable);
    assert_eq!(with_image.scope.used_attachments().count(), 1);
    let entries = entries(WITH_IMAGE);
    let manifest: Manifest = serde_json::from_slice(&entries[0].1).unwrap();
    let mut owners = manifest.parts.iter().map(|part| &part.owner);
    assert!(owners.any(|owner| matches!(owner, Owner::Extension { .. })));
}

#[test]
fn refused_samples_break_only_the_track_plan() {
    let problem = PartProblem::Damaged;
    let report = PartReport {
        part: TRACK,
        problem,
    };
    for sample in REFUSED {
        let access = opened(&assembled(sample)).access;
        assert_eq!(access, Access::ReadOnly(vec![report]), "{sample}");
    }
}
