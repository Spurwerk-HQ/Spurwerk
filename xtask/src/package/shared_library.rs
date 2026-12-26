// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The shared libraries that a Linux program links or loads while it runs (ADR-0014 rule 3).

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::package::Program;

/// The newest C library that the programs may need (O-40).
const C_LIBRARY_LIMIT: Version = Version(2, 39);

/// A library that a program loads for its window, with the Debian package that holds it.
#[derive(Clone, Copy, Debug)]
struct WindowLibrary {
    file: &'static str,
    debian: &'static str,
}

const fn window(file: &'static str, debian: &'static str) -> WindowLibrary {
    WindowLibrary { file, debian }
}

const WINDOW_LIBRARIES: [WindowLibrary; 11] = [
    window("libEGL.so.1", "libegl1"),
    window("libX11-xcb.so.1", "libx11-xcb1"),
    window("libX11.so.6", "libx11-6"),
    window("libXcursor.so.1", "libxcursor1"),
    window("libXi.so.6", "libxi6"),
    window("libvulkan.so.1", "libvulkan1"),
    window("libwayland-client.so.0", "libwayland-client0"),
    window("libwayland-egl.so.1", "libwayland-egl1"),
    window("libxcb.so.1", "libxcb1"),
    window("libxkbcommon-x11.so.0", "libxkbcommon-x11-0"),
    window("libxkbcommon.so.0", "libxkbcommon0"),
];

/// Names that stand in a program though it loads no such library.
const NEVER_LOADED: [&str; 2] = [
    // The graphics crate uses this debugging tool when a developer has loaded it.
    "librenderdoc.so",
    // `x11-dl` names it for GLX, which no crate opens. A program that opened it would also name
    // `libGL.so.1`.
    "libGL.so",
];

/// Libraries that `x11-dl` can open and no crate does, each with a function of every part that
/// `x11-dl` would load from it. Whether the name of an unused library stays in the program depends
/// on the linker; the names of the functions stand there only if the program opens it.
const UNOPENED: [(&str, &[&str]); 12] = [
    (
        "libXext",
        &[
            "DPMSQueryExtension",
            "XShmQueryExtension",
            "XSyncQueryExtension",
        ],
    ),
    ("libXfixes", &["XFixesQueryExtension"]),
    ("libXft", &["XftFontOpen"]),
    ("libXinerama", &["XineramaQueryExtension"]),
    ("libXmu", &["XmuAddInitializer"]),
    ("libXpresent", &["XPresentQueryExtension"]),
    ("libXrandr", &["XRRQueryExtension"]),
    ("libXrender", &["XRenderQueryExtension"]),
    ("libXss", &["XScreenSaverQueryExtension"]),
    ("libXt", &["XtAddCallback"]),
    ("libXtst", &["XRecordQueryVersion", "XTestQueryExtension"]),
    ("libXxf86vm", &["XF86VidModeAddModeLine"]),
];

/// Why the libraries of a program cannot be declared.
#[derive(Debug, thiserror::Error)]
pub(crate) enum LibraryError {
    #[error("the program could not be read: {0}")]
    Read(#[from] io::Error),
    #[error("`readelf` failed: {0}")]
    Failed(String),
    #[error("it links {0}, which no package declares")]
    Linked(String),
    #[error("it loads {0}, which no package declares")]
    Loaded(String),
    #[error("it no longer loads {0}, which the packages declare")]
    Unused(&'static str),
    #[error("it names no version of the C library")]
    NoCLibrary,
    #[error("it needs version {0} of the C library, newer than the packages support")]
    CLibrary(Version),
}

/// A version of the C library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Version(u32, u32);

impl Version {
    pub(super) const OLDEST: Self = Self(0, 0);
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.0, self.1)
    }
}

/// Finds the version of the C library that the program in the file `path` needs, and refuses a
/// program whose libraries differ from those that the packages declare.
pub(super) fn c_library(program: Program, path: &Path) -> Result<Version, LibraryError> {
    let output = Command::new("readelf")
        .args(["--dynamic", "--version-info", "--wide"])
        .arg(path)
        .env("LC_ALL", "C")
        .output()?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(LibraryError::Failed(message.trim().to_owned()));
    }
    let description = String::from_utf8_lossy(&output.stdout);
    let linked = linked(&description);
    if let Some(unknown) = linked.iter().find(|library| !is_of_the_system(library)) {
        return Err(LibraryError::Linked((*unknown).to_owned()));
    }
    let content = fs::read(path)?;
    let names = names(&content);
    let names = names.iter().filter(|name| !linked.contains(name.as_str()));
    check_loaded(program, names.filter(|name| !is_unopened(name, &content)))?;
    let version = newest_c_library(&description).ok_or(LibraryError::NoCLibrary)?;
    if version > C_LIBRARY_LIMIT {
        return Err(LibraryError::CLibrary(version));
    }
    Ok(version)
}

/// The Debian packages with the libraries that only the window loads.
pub(super) fn debian_window_packages() -> impl Iterator<Item = &'static str> {
    WINDOW_LIBRARIES.iter().map(|library| library.debian)
}

/// The libraries that only the window loads.
pub(super) fn window_libraries() -> impl Iterator<Item = &'static str> {
    WINDOW_LIBRARIES.iter().map(|library| library.file)
}

/// These libraries, one per line.
pub(super) fn window_library_list() -> String {
    window_libraries().fold(String::new(), |list, file| list + file + "\n")
}

/// Whether `library` belongs to the C library or to the run-time library of the compiler.
fn is_of_the_system(library: &str) -> bool {
    library.starts_with("ld-linux-")
        || ["libc.so.6", "libm.so.6", "libgcc_s.so.1"].contains(&library)
}

/// The libraries in lines of `readelf` such as `(NEEDED)  Shared library: [libc.so.6]`.
fn linked(description: &str) -> BTreeSet<&str> {
    description
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split_once('[')?.1.split_once(']'))
        .map(|(library, _)| library)
        .collect()
}

/// The newest version in names such as `GLIBC_2.39` or `GLIBC_2.2.5`.
fn newest_c_library(description: &str) -> Option<Version> {
    description
        .split("GLIBC_")
        .skip(1)
        .filter_map(|rest| {
            let end = |c: char| !c.is_ascii_digit() && c != '.';
            let mut numbers = rest.split(end).next()?.split('.');
            Some(Version(
                numbers.next()?.parse().ok()?,
                numbers.next()?.parse().ok()?,
            ))
        })
        .max()
}

/// The names of libraries among the texts of a program, such as `libX11.so.6`.
fn names(program: &[u8]) -> BTreeSet<String> {
    const START: &[u8] = b"lib";
    const END: &[u8] = b".so";
    let is_in_stem = |byte: &u8| byte.is_ascii_alphanumeric() || b"_+-".contains(byte);
    let mut names = BTreeSet::new();
    let mut rest = program;
    while let Some(start) = rest.windows(START.len()).position(|part| part == START) {
        rest = rest.get(start..).unwrap_or_default();
        let stem = rest.iter().take_while(|byte| is_in_stem(byte)).count();
        let after = rest.get(stem..).unwrap_or_default();
        if stem > START.len()
            && let Some(version) = after.strip_prefix(END)
        {
            let version = version_length(version);
            let name = rest.get(..stem + END.len() + version).unwrap_or_default();
            names.insert(String::from_utf8_lossy(name).into_owned());
        }
        rest = rest.get(START.len()..).unwrap_or_default();
    }
    names
}

/// Whether `program` names `library` without a function that it would load from it.
fn is_unopened(library: &str, program: &[u8]) -> bool {
    let has = |function: &str| {
        let mut parts = program.windows(function.len());
        parts.any(|part| part == function.as_bytes())
    };
    let known = UNOPENED.iter().find(|(name, _)| *name == stem(library));
    known.is_some_and(|(_, functions)| !functions.iter().any(|function| has(function)))
}

/// The length of a version such as `.6` or `.0.1` at the start of `text`.
fn version_length(text: &[u8]) -> usize {
    let mut length = 0;
    while let Some((b'.', digits)) = text.get(length..).and_then(<[u8]>::split_first) {
        let count = digits
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if count == 0 {
            break;
        }
        length += 1 + count;
    }
    length
}

/// Compares the libraries that a program names with those that the packages declare for it.
fn check_loaded<'names>(
    program: Program,
    names: impl Iterator<Item = &'names String>,
) -> Result<(), LibraryError> {
    let declared: &[WindowLibrary] = match program {
        Program::Window => &WINDOW_LIBRARIES,
        Program::Headless => &[],
    };
    let mut found = BTreeSet::new();
    for name in names.filter(|name| !NEVER_LOADED.contains(&name.as_str())) {
        // Crates also try a name without a version.
        let library = declared
            .iter()
            .find(|one| one.file == name || name.strip_suffix(".so") == Some(stem(one.file)));
        let library = library.ok_or_else(|| LibraryError::Loaded(name.clone()))?;
        found.insert(library.file);
    }
    match declared.iter().find(|one| !found.contains(one.file)) {
        Some(unused) => Err(LibraryError::Unused(unused.file)),
        None => Ok(()),
    }
}

fn stem(library: &str) -> &str {
    library.split_once(".so").map_or(library, |(stem, _)| stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESCRIPTION: &str = "
 0x0000000000000001 (NEEDED)             Shared library: [libgcc_s.so.1]
 0x0000000000000001 (NEEDED)             Shared library: [libc.so.6]
 0x000000000000001e (FLAGS)              BIND_NOW
  0x0020:   Name: GLIBC_2.2.5  Flags: none  Version: 9
  0x0030:   Name: GLIBC_2.39  Flags: none  Version: 3
  0x0040:   Name: GLIBC_2.4  Flags: none  Version: 2
";

    fn window_names() -> Vec<String> {
        let files = WINDOW_LIBRARIES.iter();
        files.map(|library| library.file.to_owned()).collect()
    }

    #[test]
    fn reads_the_linked_libraries_and_the_c_library() {
        let expected = ["libc.so.6", "libgcc_s.so.1"];
        assert_eq!(linked(DESCRIPTION), BTreeSet::from(expected));
        assert_eq!(newest_c_library(DESCRIPTION), Some(Version(2, 39)));
        assert_eq!(newest_c_library("nothing"), None);
    }

    #[test]
    fn finds_the_names_of_libraries_in_a_program() {
        let program = b"\0libX11.so.6libX11.so\0/usr/lib/libz.so.1.2x calib.so. liberty\0lib";
        let names: Vec<_> = names(program).into_iter().collect();
        assert_eq!(names, ["libX11.so", "libX11.so.6", "libz.so.1.2"]);
    }

    #[test]
    fn a_library_counts_as_unopened_until_the_program_names_its_functions() {
        let program = b"\0libXinerama.so.1\0libXext.so.6\0XShmQueryExtension\0";
        assert!(is_unopened("libXinerama.so.1", program));
        assert!(is_unopened("libXinerama.so", program));
        assert!(!is_unopened("libXext.so.6", program));
        assert!(!is_unopened("libudev.so.1", program));
    }

    #[test]
    fn accepts_exactly_the_declared_libraries() {
        let mut names = window_names();
        names.push("libX11.so".to_owned());
        names.extend(NEVER_LOADED.map(str::to_owned));
        assert!(check_loaded(Program::Window, names.iter()).is_ok());
        assert!(check_loaded(Program::Headless, [].iter()).is_ok());
    }

    #[test]
    fn names_a_library_that_is_not_declared() {
        let mut names = window_names();
        names.push("libudev.so.1".to_owned());
        let error = check_loaded(Program::Window, names.iter()).unwrap_err();
        assert!(matches!(error, LibraryError::Loaded(name) if name == "libudev.so.1"));
        let mut names = window_names();
        names.push("libGL.so.1".to_owned());
        let error = check_loaded(Program::Window, names.iter()).unwrap_err();
        assert!(matches!(error, LibraryError::Loaded(name) if name == "libGL.so.1"));
        let names = ["libX11.so.6".to_owned()];
        let error = check_loaded(Program::Headless, names.iter()).unwrap_err();
        assert!(matches!(error, LibraryError::Loaded(name) if name == "libX11.so.6"));
    }

    #[test]
    fn names_a_declared_library_that_is_not_loaded() {
        let names = window_names();
        let error = check_loaded(Program::Window, names.iter().skip(1)).unwrap_err();
        assert!(matches!(error, LibraryError::Unused("libEGL.so.1")));
    }
}
