// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Loads a settings file that anyone could have written, saves what is in force and loads it again.
//!
//! The input is the whole file.

#![no_main]

mod small_stack;

use std::hint;

use libfuzzer_sys::fuzz_target;
use spwk_ports_platform::api::FileService;
use spwk_store_settings::api::SettingsStore;
use spwk_testkit::api::FakeFileService;

const FILE: &str = "settings.toml";

fuzz_target!(|input: &[u8]| small_stack::run(|| load_and_save(input)));

fn load_and_save(input: &[u8]) {
    let files = FakeFileService::default();
    let folder = || FakeFileService::location("");
    let written = files.save(&folder().join(FILE), &mut |out| out.write_all(input));
    written.expect("the folder in memory takes the file");

    let (mut store, problems) = SettingsStore::load(&files, folder());
    for problem in problems {
        hint::black_box(problem.to_string());
    }
    let settings = store.settings().clone();
    if store.save(&files, settings.clone()).is_err() {
        return;
    }
    let (store, problems) = SettingsStore::load(&files, folder());
    assert_eq!(problems, [], "a saved file has problems");
    assert_eq!(store.settings(), &settings, "a save changed a setting");
}
