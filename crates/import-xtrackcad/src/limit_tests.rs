// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The limits of parameter files, each kept and passed by one.

use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::SkipReason;
use spwk_shared_kernel::api::LONGEST_TEXT;

use crate::api::XtrackcadImporter;

const END: &str = "\tE 4 0 90\n";
const WAY: &str = "\tP \"Normal\" 1\n";
const STRAIGHT: &str = "\tS 0 0 0 0 4 0\n";

fn read(file: &str) -> Result<ImportedArticles, ImportError> {
    XtrackcadImporter.read(file.as_bytes(), "")
}

/// The number of articles and why entries are left out in a file with one entry of these lines.
fn outcome(lines: &str) -> (usize, Vec<SkipReason>) {
    let read = read(&format!("TURNOUT N \"Example\tTrack\tT1\"\n{lines}\tEND\n")).unwrap();
    let reasons = read.skipped.iter().map(|entry| entry.reason);
    (read.set.articles().len(), reasons.collect())
}

#[test]
fn an_easement_ends_within_the_reach_of_a_layout() {
    // At 600 inches the offset is 600³ / (6 · radius).
    for (radius, expected) in [
        ("360.0", (1, vec![])),
        ("359.9", (0, vec![SkipReason::Shape])),
        ("1e-150", (0, vec![SkipReason::Shape])),
    ] {
        let lines = format!("{WAY}\tE 0 0 270\n\tJ 0 0 0 0 90 0 600 {radius} 1 0\n");
        assert_eq!(outcome(&lines), expected, "{radius}");
    }
}

#[test]
fn an_entry_has_a_limit_of_ends() {
    let lines = |ends| format!("{WAY}{STRAIGHT}{}", END.repeat(ends));
    assert_eq!(outcome(&lines(360)), (1, vec![]));
    assert_eq!(outcome(&lines(361)), (0, vec![SkipReason::Unreadable]));
}

#[test]
fn the_ways_of_an_entry_have_a_limit_of_steps() {
    // To and fro on the same straight, so that the way holds together.
    let steps = |count: usize| " 1 -1".repeat(count / 2) + &" 1".repeat(count % 2);
    let lines = |count| format!("\tP \"Normal\"{} 0\n{STRAIGHT}{END}", steps(count));
    assert_eq!(outcome(&lines(10_000)), (1, vec![]));
    assert_eq!(outcome(&lines(10_001)), (0, vec![SkipReason::Unreadable]));
    let two_ways = format!("{}{}", lines(5_000), lines(5_001));
    assert_eq!(outcome(&two_ways), (0, vec![SkipReason::Unreadable]));
}

#[test]
fn an_entry_has_a_limit_of_lines() {
    let lines = |lines: usize| format!("{WAY}{END}{}", STRAIGHT.repeat(lines - 2));
    assert_eq!(outcome(&lines(5_000)), (1, vec![]));
    assert_eq!(outcome(&lines(5_001)), (0, vec![SkipReason::Unreadable]));
}

#[test]
fn a_file_has_a_limit_of_entries() {
    let file = |entries| "TURNOUT N \"\"\n".repeat(entries);
    assert_eq!(read(&file(20_000)).unwrap().skipped.len(), 20_000);
    assert_eq!(read(&file(20_001)), Err(ImportError::TooLarge));
}

#[test]
fn a_text_that_no_project_stores_leaves_out_its_entry_only() {
    let longest = "n".repeat(LONGEST_TEXT);
    let track = |[brand, name, number, position]: [&str; 4]| {
        let path = WAY.replace("Normal", position);
        format!("TURNOUT N \"{brand}\t{name}\t{number}\"\n{path}{STRAIGHT}{END}\tEND\n")
    };
    let texts = ["Example", "Straight", "S1", "Normal"];
    for which in 0..texts.len() {
        let mut longer = texts;
        longer[which] = &longest;
        assert_eq!(read(&track(longer)).unwrap().skipped, [], "{which}");
        let too_long = longest.clone() + "n";
        longer[which] = &too_long;
        let read = read(&(track(texts) + &track(longer))).unwrap();
        assert_eq!(read.set.articles().len(), 1, "{which}");
        let [skipped] = read.skipped.as_slice() else {
            panic!("{which}");
        };
        assert_eq!(skipped.reason, SkipReason::LongText, "{which}");
        assert!(skipped.name.chars().count() <= 200, "{which}");
    }
}

#[test]
fn a_long_title_is_shortened() {
    let title = "t".repeat(LONGEST_TEXT + 1);
    let read = read(&format!("CONTENTS {title}\n")).unwrap();
    let shortened = read.set.source().collection.chars().count();
    assert_eq!(shortened, LONGEST_TEXT);
}

#[test]
fn what_a_file_calls_itself_and_its_parts_is_shown_as_it_is_written() {
    let position = WAY.replace("Normal", "Nor\u{202e}mal");
    let file = format!(
        "CONTENTS \u{202e}Example\u{1} tracks\nINCLUDE more\u{202e}ptx.exe\n\
         TURNOUT N \"Example\tTrack\tT1\"\n{position}{STRAIGHT}{END}\tEND\n"
    );
    let read = read(&file).unwrap();
    assert_eq!(read.set.source().collection, "Example tracks");
    let skipped = read
        .skipped
        .iter()
        .map(|entry| (&*entry.name, entry.reason));
    let skipped: Vec<_> = skipped.collect();
    assert_eq!(skipped, [("moreptx.exe", SkipReason::OtherFile)]);
    let article = read.set.articles().next().unwrap();
    assert_eq!(article.track.geometry.positions()[0].name, "Normal");
}

#[test]
fn a_title_that_shows_nothing_is_none() {
    let read = read("CONTENTS \u{202e}\n").unwrap();
    assert_eq!(read.set.source().collection, "XTrackCAD");
}

#[test]
fn a_version_is_shown_up_to_a_limit_and_without_disguise() {
    let refused = |version: &str| read(&format!("CONTENTS A\nPARAM {version}\n")).unwrap_err();
    let shown = |version: &str| ImportError::OtherVersion(version.to_owned());
    assert_eq!(refused(&"x".repeat(20)), shown(&"x".repeat(20)));
    assert_eq!(
        refused(&"x".repeat(21)),
        shown(&format!("{}…", "x".repeat(20)))
    );
    assert_eq!(refused("x\u{202e}1"), shown("x\\u{202e}1"));
}
