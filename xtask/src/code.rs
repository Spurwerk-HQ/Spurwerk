// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which lines and files of Rust code belong to the program, and which to its tests.

const TEST_ONLY: &str = "#[cfg(test)]";
const ATTRIBUTE: &str = "#[";
/// Files whose modules lie beside them and not in a folder of their name.
const CRATE_ROOTS: [&str; 2] = ["lib", "main"];
/// Folders of a crate that hold no part of the program.
const TEST_FOLDERS: [&str; 2] = ["tests", "benches"];

/// The lines of `text` with their numbers, without comments and tests.
///
/// A test module that is written out ends the program; one in a file of its own does not.
pub(crate) fn lines(text: &str) -> Vec<(usize, &str)> {
    let mut program = Vec::new();
    let mut lines = (1..).zip(text.lines().map(str::trim_start));
    while let Some((number, line)) = lines.next() {
        if line == TEST_ONLY {
            if declared_module(lines.by_ref().map(|(_, line)| line)).is_none() {
                break;
            }
        } else if !line.starts_with("//") {
            program.push((number, line));
        }
    }
    program
}

/// The paths of the test modules that the file at `path` with `text` declares.
pub(crate) fn test_files(path: &str, text: &str) -> Vec<String> {
    let module = path.strip_suffix(".rs").unwrap_or(path);
    let folder = match module.rsplit_once('/') {
        Some((folder, name)) if CRATE_ROOTS.contains(&name) => folder,
        _ => module,
    };
    text.split(TEST_ONLY)
        .skip(1)
        .filter_map(|rest| declared_module(rest.lines().skip(1)))
        .map(|name| format!("{folder}/{name}.rs"))
        .collect()
}

/// Whether Cargo builds the file at `path` only for the tests or the benchmarks of its crate.
pub(crate) fn is_test_target(path: &str) -> bool {
    let folder = path.split('/').nth(2);
    folder.is_some_and(|folder| TEST_FOLDERS.contains(&folder))
}

/// Whether the file at `path` holds the module at `module` or a module inside it.
pub(crate) fn belongs_to(path: &str, module: &str) -> bool {
    let folder = module.strip_suffix(".rs").unwrap_or(module);
    path == module
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The name in `mod name;`, if that follows the attributes that `lines` start with.
fn declared_module<'a>(mut lines: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let item = lines.find(|line| !line.starts_with(ATTRIBUTE))?;
    item.strip_prefix("mod ")?.strip_suffix(';')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_comments_and_tests() {
        let text = "/// Doc.\nfn a() {}\n    // Note.\n#[cfg(test)]\nmod tests {}\n";
        assert_eq!(lines(text), [(2, "fn a() {}")]);
    }

    #[test]
    fn goes_on_after_a_test_module_in_a_file_of_its_own() {
        let text = "mod a;\n#[cfg(test)]\n#[cfg(windows)]\nmod b;\nmod c;\n";
        assert_eq!(lines(text), [(1, "mod a;"), (5, "mod c;")]);
    }

    #[test]
    fn finds_the_files_of_test_modules() {
        let text = "mod a;\n#[cfg(test)]\nmod b;\n#[cfg(test)]\n#[cfg(windows)]\nmod c;\n";
        assert_eq!(
            test_files("x/src/lib.rs", text),
            ["x/src/b.rs", "x/src/c.rs"]
        );
        assert_eq!(
            test_files("x/src/d.rs", text),
            ["x/src/d/b.rs", "x/src/d/c.rs"]
        );
        assert_eq!(test_files("a.rs", "#[cfg(test)]\nmod tests {}\n").len(), 0);
    }

    #[test]
    fn the_folders_for_tests_and_benchmarks_are_no_program() {
        assert!(is_test_target("crates/x/tests/a.rs"));
        assert!(is_test_target("crates/x/benches/a.rs"));
        assert!(!is_test_target("crates/x/src/tests/a.rs"));
        assert!(!is_test_target("crates/x/src/a.rs"));
    }

    #[test]
    fn modules_of_a_test_module_are_tests() {
        assert!(belongs_to("x/src/tests.rs", "x/src/tests.rs"));
        assert!(belongs_to("x/src/tests/a.rs", "x/src/tests.rs"));
        assert!(!belongs_to("x/src/tests_of_track.rs", "x/src/tests.rs"));
        assert!(!belongs_to("x/src/a.rs", "x/src/tests.rs"));
    }
}
