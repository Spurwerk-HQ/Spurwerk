// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every storage keeps.

use std::fmt::Debug;

use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Storage;

use crate::contract::Violation;
use crate::contract::expect;

/// Checks the rules of the storage port with `scopes`, each in a new storage from `create`.
///
/// # Errors
///
/// Returns the first rule that the storage breaks.
pub fn check_storage<S>(create: impl Fn() -> S, scopes: &[S::Scope]) -> Result<(), Violation>
where
    S: Storage<Scope: Clone + Debug + PartialEq>,
{
    for scope in scopes {
        let mut storage = create();
        let written = storage.write(scope);
        expect("a scope can be written", &written.is_ok(), &true)?;
        let file = written.unwrap_or_default();
        let again = storage.write(scope);
        expect(
            "the same scope gives the same bytes",
            &again.as_ref(),
            &Ok(&file),
        )?;

        let mut reader = create();
        let opened = reader.read(&file);
        let access = opened.as_ref().map(|opened| &opened.access);
        expect(
            "a written file is opened for editing",
            &access,
            &Ok(&Access::Editable),
        )?;
        let read = opened.as_ref().map(|opened| &opened.scope);
        expect("a file gives back its scope", &read, &Ok(scope))?;
        let again = reader.write(scope);
        expect(
            "an opened file is saved unchanged",
            &again.as_ref(),
            &Ok(&file),
        )?;
        let fits = file.len() as u64 <= storage.size_limit();
        expect("a written file keeps the size limit", &fits, &true)?;

        for length in 0..file.len() {
            let refused = file
                .get(..length)
                .is_some_and(|cut| create().read(cut).is_err());
            expect("a file that was cut off is refused", &refused, &true)?;
        }
        let longer = [file.as_slice(), b"\0"].concat();
        let refused = create().read(&longer).is_err();
        expect(
            "a file with something after its end is refused",
            &refused,
            &true,
        )?;
    }
    Ok(())
}
