// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every file service has to do.

use std::io;
use std::io::ErrorKind;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;

use crate::contract::Violation;
use crate::contract::expect;

const FILE: &str = "Project.spwk";
const OLD: &[u8] = b"the old content";
const NEW: &[u8] = b"new";
const LIMIT: ByteLimit = ByteLimit::new(1024);

/// A file service with an empty folder to work in.
pub trait FileServiceFixture {
    /// The implementation under test.
    fn service(&self) -> &dyn FileService;

    /// The place of `name`, which can hold `/`, in the folder.
    fn location(&self, name: &str) -> FileLocation;

    /// How many files the folder holds, temporary ones included.
    fn file_count(&self) -> usize;
}

/// Runs every rule of the contract, each with a fixture of its own.
///
/// # Errors
///
/// Returns the first [`Violation`].
pub fn check_file_service<F: FileServiceFixture>(new: impl Fn() -> F) -> Result<(), Violation> {
    let rules = [
        reads_what_was_saved,
        keeps_the_old_file_when_a_save_is_interrupted,
        leaves_no_trace_of_an_interrupted_first_save,
        reads_no_more_than_the_limit,
        names_what_is_missing,
        knows_a_file_again,
        tells_what_is_at_a_place,
    ];
    for rule in rules {
        rule(&new())?;
    }
    Ok(())
}

fn save(fixture: &dyn FileServiceFixture, name: &str, content: &[u8]) -> Result<(), FileError> {
    let file = fixture.location(name);
    fixture
        .service()
        .save(&file, &mut |out| out.write_all(content))
}

/// Writes a part of the new content and then fails, as a full disk or a cancelled export does.
fn save_and_fail(fixture: &dyn FileServiceFixture) -> Result<(), FileError> {
    fixture.service().save(&fixture.location(FILE), &mut |out| {
        out.write_all(NEW)?;
        out.flush()?;
        Err(io::Error::from(ErrorKind::StorageFull))
    })
}

fn read(fixture: &dyn FileServiceFixture, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
    fixture.service().read(&fixture.location(FILE), limit)
}

fn reads_what_was_saved(fixture: &dyn FileServiceFixture) -> Result<(), Violation> {
    let rule = "a save creates the file or replaces all of its content";
    expect(rule, &save(fixture, FILE, OLD), &Ok(()))?;
    expect(rule, &read(fixture, LIMIT), &Ok(OLD.to_vec()))?;
    expect(rule, &save(fixture, FILE, NEW), &Ok(()))?;
    expect(rule, &read(fixture, LIMIT), &Ok(NEW.to_vec()))?;
    expect("a save leaves no other file", &fixture.file_count(), &1)
}

fn keeps_the_old_file_when_a_save_is_interrupted(
    fixture: &dyn FileServiceFixture,
) -> Result<(), Violation> {
    let rule = "an interrupted save leaves the previous file intact";
    expect(rule, &save(fixture, FILE, OLD), &Ok(()))?;
    expect(rule, &save_and_fail(fixture), &Err(FileError::NoSpace))?;
    expect(rule, &read(fixture, LIMIT), &Ok(OLD.to_vec()))?;
    expect(rule, &fixture.file_count(), &1)
}

fn leaves_no_trace_of_an_interrupted_first_save(
    fixture: &dyn FileServiceFixture,
) -> Result<(), Violation> {
    let rule = "an interrupted first save leaves no file";
    expect(rule, &save_and_fail(fixture), &Err(FileError::NoSpace))?;
    expect(rule, &read(fixture, LIMIT), &Err(FileError::NotFound))?;
    expect(rule, &fixture.file_count(), &0)
}

fn reads_no_more_than_the_limit(fixture: &dyn FileServiceFixture) -> Result<(), Violation> {
    let rule = "a read refuses a file above the limit and takes one at the limit";
    expect(rule, &save(fixture, FILE, b"1234"), &Ok(()))?;
    expect(
        rule,
        &read(fixture, ByteLimit::new(4)),
        &Ok(b"1234".to_vec()),
    )?;
    expect(
        rule,
        &read(fixture, ByteLimit::new(3)),
        &Err(FileError::TooLarge),
    )
}

fn names_what_is_missing(fixture: &dyn FileServiceFixture) -> Result<(), Violation> {
    let rule = "a missing file or folder is reported as such";
    expect(rule, &read(fixture, LIMIT), &Err(FileError::NotFound))?;
    let result = save(fixture, "missing/Project.spwk", NEW);
    expect(rule, &result, &Err(FileError::NotFound))
}

fn knows_a_file_again(fixture: &dyn FileServiceFixture) -> Result<(), Violation> {
    let rule = "a file is the same as itself, and a missing file is the same as none";
    let is_same = |one: &str, other: &str| {
        let (one, other) = (fixture.location(one), fixture.location(other));
        fixture.service().is_same_file(&one, &other)
    };
    expect(rule, &is_same(FILE, FILE), &false)?;
    expect(rule, &save(fixture, FILE, OLD), &Ok(()))?;
    expect(rule, &save(fixture, "Copy.spwk", OLD), &Ok(()))?;
    expect(rule, &is_same(FILE, FILE), &true)?;
    expect(rule, &is_same(FILE, "Copy.spwk"), &false)
}

fn tells_what_is_at_a_place(fixture: &dyn FileServiceFixture) -> Result<(), Violation> {
    let rule = "a place holds a file, a folder or nothing, or its folder is missing";
    let find = |name: &str| fixture.service().find(&fixture.location(name));
    expect(rule, &find(FILE), &Ok(Place::Free))?;
    expect(rule, &save(fixture, FILE, OLD), &Ok(()))?;
    expect(rule, &find(FILE), &Ok(Place::File))?;
    expect(rule, &find(""), &Ok(Place::Folder))?;
    expect(
        rule,
        &find("missing/Project.spwk"),
        &Err(FileError::NotFound),
    )
}
