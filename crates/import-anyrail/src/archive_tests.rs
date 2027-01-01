// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The versions of the format, and files that break its rules.

use proptest::prelude::*;
use spwk_catalogue::api::Catalogue;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_testkit::api::check_fuzz_seed;

use crate::api::AnyrailLayoutImporter;
use crate::byte_reader::Word;
use crate::schema::Name;
use crate::schema::object;
use crate::test_archive::Edition;
use crate::test_archive::TestObject;
use crate::test_plan::station;
use crate::test_plan::text;

/// The library version, the size of a count and the step of the class versions.
fn editions() -> impl Iterator<Item = Edition> {
    let libraries = [4, 5, 7, 9, 10, 12, 13, 15, 16, 17];
    // No class has more versions than parts.
    (0..40).map(move |step| Edition {
        library: libraries[step % libraries.len()],
        word: if step % 3 == 0 {
            Word::Eight
        } else {
            Word::Four
        },
        step,
        ..Edition::LAST
    })
}

#[test]
fn every_version_tells_the_same_track() {
    let file = Edition::LAST.file(&station().object());
    let expected = AnyrailLayoutImporter.read(&file).unwrap();
    for edition in editions() {
        let file = edition.file(&station().object());
        let layout = AnyrailLayoutImporter.read(&file);
        let layout = layout.unwrap_or_else(|error| panic!("{edition:?}: {error}"));
        assert_eq!(layout.joints, expected.joints, "{edition:?}");
        assert_eq!(layout.drawings.len(), 4, "{edition:?}");
        for (piece, same) in layout.pieces.iter().zip(&expected.pieces) {
            assert_eq!(piece.shape, same.shape, "{edition:?}");
            assert_eq!(piece.label, same.label, "{edition:?}");
            assert_eq!(piece.bed, same.bed, "{edition:?}");
            assert_eq!(piece.heights, same.heights, "{edition:?}");
        }
        assert_eq!(layout.pieces.len(), expected.pieces.len(), "{edition:?}");
    }
}

#[test]
fn another_version_is_refused_by_its_name() {
    let refused = |edition: &Edition| {
        let file = edition.file(&station().object());
        AnyrailLayoutImporter.read(&file)
    };
    let other = |version: &str| Err(ImportError::OtherVersion(version.to_owned()));
    for (class, version) in [("Plan", 21), ("CPart", 7), ("Straight", 11)] {
        let mut edition = Edition::LAST;
        edition.versions.insert(class, version);
        assert_eq!(refused(&edition), other(&format!("{class} {version}")));
    }
    let edition = Edition {
        library: 18,
        ..Edition::LAST
    };
    assert_eq!(refused(&edition), other("18"));
}

#[test]
fn an_unknown_class_is_named_unless_its_name_is_endless() {
    let edition = Edition {
        word: Word::Four,
        ..Edition::LAST
    };
    let file = edition.file(&station().object());
    let text = |name: &str| {
        let count = u32::try_from(name.len()).unwrap().to_le_bytes();
        [&count, name.as_bytes()].concat()
    };
    let known = text("CPart");
    let place = file.windows(known.len()).position(|bytes| *bytes == known);
    let (before, after) = file.split_at(place.unwrap());
    let with_class = |name: &str| {
        let file = [before, &text(name), &after[known.len()..]].concat();
        AnyrailLayoutImporter.read(&file).unwrap_err()
    };
    let longest = "C".repeat(64);
    assert_eq!(with_class(&longest), ImportError::OtherVersion(longest));
    assert_eq!(with_class(&"C".repeat(65)), ImportError::Damaged);
    let shown = ImportError::OtherVersion("C\\u{202e}Part".to_owned());
    assert_eq!(with_class("C\u{202e}Part"), shown);
}

#[test]
fn a_damaged_file_is_refused() {
    let file = Edition::LAST.file(&station().object());
    for size in 0..file.len() {
        let read = AnyrailLayoutImporter.read(&file[..size]);
        let kind = [ImportError::OtherKind, ImportError::Damaged];
        assert!(kind.iter().any(|kind| read.as_ref() == Err(kind)), "{size}");
    }
    let mut longer = file.clone();
    longer.push(0);
    assert_eq!(
        AnyrailLayoutImporter.read(&longer),
        Err(ImportError::Damaged)
    );
    let mut numbered = file;
    numbered.extend(b"00000000deadbeef");
    assert!(AnyrailLayoutImporter.read(&numbered).is_ok());
    let picture = b"\x89PNG\r\n\x1a\n";
    assert_eq!(
        AnyrailLayoutImporter.read(picture),
        Err(ImportError::OtherKind)
    );
}

#[test]
fn groups_nested_too_deep_are_refused_on_a_small_stack() {
    const STACK: usize = 1024 * 1024;
    // The most groups in each other that a file can hold.
    const DEEPEST: usize = 46;
    let group = |member: TestObject| {
        TestObject::new(&object::GROUP, [(Name::Elements, vec![member].into())])
    };
    let read = |groups: usize| {
        let nested = (0..groups).fold(text("Deep"), |member, _| group(member));
        let mut plan = station();
        plan.lines.push(nested);
        let file = Edition::LAST.file(&plan.object());
        let thread = std::thread::Builder::new().stack_size(STACK);
        let read = thread.spawn(move || AnyrailLayoutImporter.read(&file).map(|_layout| ()));
        read.unwrap().join().unwrap()
    };
    assert_eq!(read(DEEPEST), Ok(()));
    assert_eq!(read(DEEPEST + 1), Err(ImportError::TooLarge));
}

#[test]
fn a_file_has_a_limit_of_bytes() {
    let mut file = vec![0; 32 * 1024 * 1024];
    assert_eq!(
        AnyrailLayoutImporter.read(&file),
        Err(ImportError::OtherKind)
    );
    file.push(0);
    assert_eq!(
        AnyrailLayoutImporter.read(&file),
        Err(ImportError::TooLarge)
    );
}

#[test]
fn the_fuzz_target_starts_from_a_station_of_several_versions() {
    let middle = Edition {
        library: 9,
        step: 3,
        ..Edition::LAST
    };
    let oldest = Edition {
        library: 4,
        word: Word::Four,
        step: 0,
        ..Edition::LAST
    };
    for (name, edition) in [
        ("station.any", Edition::LAST),
        ("station-middle.any", middle),
        ("station-oldest.any", oldest),
    ] {
        let file = edition.file(&station().object());
        check_fuzz_seed("anyrail", name, &file).unwrap();
    }
}

proptest! {
    #[test]
    fn a_changed_byte_never_breaks_the_import(
        step in 0_usize..40,
        place in any::<prop::sample::Index>(),
        byte: u8,
    ) {
        let edition = Edition { step, ..Edition::LAST };
        let mut file = edition.file(&station().object());
        let place = place.index(file.len());
        file[place] = byte;
        if let Ok(layout) = AnyrailLayoutImporter.read(&file) {
            let import =
                LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Confirmed);
            prop_assert!(import.is_ok(), "{import:?}");
        }
    }
}
