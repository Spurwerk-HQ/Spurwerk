// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The limits of layouts, each kept and passed by one.

use spwk_catalogue::api::Catalogue;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LeftOut;
use spwk_testkit::api::check_fuzz_seed;

use crate::api::XtrackcadLayoutImporter;

const HEAD: &str = "VERSION 12 5.3.0\nSCALE HO\n";

fn read(lines: &str) -> Result<ImportedLayout, ImportError> {
    XtrackcadLayoutImporter.read(format!("{HEAD}{lines}END$TRACKS\n").as_bytes())
}

#[test]
fn a_line_too_short_for_its_place_is_left_out() {
    // Both ends round to the same point a thousand inches away.
    let lines = "DRAW 1 0 0 0 0 1000 1000 0 0\n\
        \tL3 0 0.0 0 0 0 0.00000000000001 0 0\n\tL3 0 0.0 0 0 0 1 0 0\n\tEND$SEGS\n";
    let file = format!("{HEAD}{lines}END$TRACKS\n");
    check_fuzz_seed("xtrackcad-layout", "far-line.xtc", file.as_bytes()).unwrap();
    let layout = read(lines).unwrap();
    assert_eq!(layout.problems, []);
    assert_eq!(layout.drawings.len(), 1);
    assert_eq!(layout.left_out.get(&LeftOut::Drawings), Some(&1));
    let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
    assert_eq!(import.unwrap().drawings(), 1);
}

#[test]
fn a_file_has_a_limit_of_bytes() {
    assert_eq!(XtrackcadLayoutImporter.size_limit(), 64 * 1024 * 1024);
    let longer = vec![b' '; 64 * 1024 * 1024 + 1];
    let refused = XtrackcadLayoutImporter.read(&longer);
    assert_eq!(refused, Err(ImportError::TooLarge));
}

#[test]
fn a_file_has_a_limit_of_objects() {
    let read = |objects: usize| read(&"BLOCK\n".repeat(objects));
    let layout = read(499_999).unwrap();
    assert_eq!(layout.left_out.get(&LeftOut::Controls), Some(&499_999));
    assert_eq!(read(500_000), Err(ImportError::TooLarge));
}

#[test]
fn a_file_has_a_limit_of_layers() {
    let read = |layers: usize| {
        let text = |layer: usize| format!("TEXT {layer} {layer} 0 0 0 0 0 0 \"x\" 12\n");
        let texts: String = (0..layers).map(text).collect();
        read(&texts).map(|layout| layout.layers.len())
    };
    assert_eq!(read(1_000), Ok(1_000));
    assert_eq!(read(1_001), Err(ImportError::TooLarge));
}
