// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The installer for Windows (ADR-0035 rule 2, ADR-0043).

mod component;
mod compound_file;
mod guid;
mod product;
mod seal;

use std::env;
use std::env::consts;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use crate::guide;
use crate::package::PACKAGE_FOLDER;
use crate::package::PackageError;
use crate::package::at;
use crate::package::msi::product::Product;
use crate::package::msi_trial;
use crate::package::notices::Dependencies;
use crate::package::package_folder;
use crate::package::read;
use crate::package::windows;
use crate::repository::Repository;
use crate::repository::cargo_command;
use crate::verdict::Verdict;

pub(crate) use crate::package::msi::compound_file::CompoundFileError;

const TEMPLATE: &str = "packaging/windows/spurwerk.wxs";
/// Holds what WiX reads and the installers that only the checks use; Git ignores it.
const WORK_FOLDER: &str = "out/msi";
/// Holds the logs of the trial; Git ignores it.
const TRIAL_FOLDER: &str = "out/msi-trial";
const DIALOGS: &str = "WixToolset.UI.wixext";
/// The files of msi-path-guard's release (ADR-0043 rule 2).
const PATH_GUARD_INCLUDE: &str = "path-guard.wxi";
const PATH_GUARD_SCRIPT: &str = "Set-PathGuardPackageCode.ps1";
const HELPER_CRATE: &str = "spwk-path-helper";
/// Names the time of the source in seconds since 1970.
const SOURCE_TIME: &str = "SOURCE_DATE_EPOCH";

/// The installers that one run builds. Only the first is a package.
#[derive(Debug)]
pub(crate) struct Installers {
    pub(crate) current: PathBuf,
    /// The next version of the same product.
    pub(crate) next: PathBuf,
    /// The next version, which fails after it has changed the computer.
    pub(crate) probe: PathBuf,
    /// The other product.
    pub(crate) other: PathBuf,
    /// The name of the product and of its folder.
    pub(crate) name: &'static str,
    /// Its key in the registry.
    pub(crate) id: &'static str,
}

/// Whether an installer fails before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    Success,
    Failure,
}

impl Installers {
    /// The installers of `version` for `architecture` below `folder`, the root of a build.
    fn of(folder: &Path, version: &str) -> Self {
        let check = folder.join(WORK_FOLDER).join("check");
        let product = Product::of(version);
        Self {
            current: folder.join(PACKAGE_FOLDER).join(file_name(version)),
            next: check.join(file_name(&next(version))),
            probe: check.join(format!("Failing-{}", file_name(&next(version)))),
            other: check.join(file_name(&other(version))),
            name: product.name(),
            id: product.installer_id(),
        }
    }
}

/// What every installer of one run is made of.
struct Parts<'a> {
    repository: &'a Repository,
    /// The files to install, laid out as in the installation.
    content: PathBuf,
    names: Vec<String>,
    helpers: PathBuf,
    path_guard: &'a Path,
    source_time: u64,
}

/// Builds the user guide, the programs and the `PATH` helpers and packs them into the MSI for this
/// computer's architecture, then names the file. `path_guard` is the folder with the two WiX files
/// of msi-path-guard.
///
/// The other `Installers` follow for the checks.
pub(crate) fn build(
    repository: &Repository,
    path_guard: &Path,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    if !cfg!(windows) {
        return Err(PackageError::Platform("Windows"));
    }
    if guide::build(repository, out)? == Verdict::Failed {
        return Ok(Verdict::Failed);
    }
    let dependencies = Dependencies::load(repository)?;
    let work = repository.root().join(WORK_FOLDER);
    if work.exists() {
        fs::remove_dir_all(&work).map_err(at(&work))?;
    }
    let content = work.join("content");
    let files = windows::installation(repository, &dependencies, &[HELPER_CRATE])?;
    for (name, file) in &files {
        write(&content.join(name), file)?;
    }

    let parts = Parts {
        repository,
        names: files.into_iter().map(|(name, _)| name).collect(),
        content,
        helpers: build_helpers(repository, &dependencies)?,
        path_guard,
        source_time: source_time(repository)?,
    };
    let version = dependencies.version();
    let installers = Installers::of(repository.root(), version);
    package_folder(repository)?;
    for (version, file, ending) in [
        (version, &installers.current, Ending::Success),
        (&next(version), &installers.next, Ending::Success),
        (&next(version), &installers.probe, Ending::Failure),
        (&other(version), &installers.other, Ending::Success),
    ] {
        parts.pack(version, ending, file)?;
        writeln!(out, "{}", file.display()).map_err(PackageError::Output)?;
    }
    Ok(Verdict::Passed)
}

/// Installs, updates and removes the installers that `build` has written. `foreign` is the one for
/// the other architecture.
pub(crate) fn check(
    repository: &Repository,
    foreign: &Path,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    if !cfg!(windows) {
        return Err(PackageError::Platform("Windows"));
    }
    let dependencies = Dependencies::load(repository)?;
    let installers = Installers::of(repository.root(), dependencies.version());
    let work = repository.root().join(TRIAL_FOLDER);
    let problems = msi_trial::run(&installers, foreign, &work)?;
    for problem in &problems {
        writeln!(out, "{problem}").map_err(PackageError::Output)?;
    }
    Ok(if problems.is_empty() {
        Verdict::Passed
    } else {
        Verdict::Failed
    })
}

impl Parts<'_> {
    /// Builds, seals and validates the installer of `version`.
    fn pack(&self, version: &str, ending: Ending, file: &Path) -> Result<(), PackageError> {
        let product = Product::of(version);
        let work = self.repository.root().join(WORK_FOLDER);
        let names: Vec<&str> = self.names.iter().map(String::as_str).collect();
        let components = work.join("components.wxs");
        write(&components, component::source(product, &names)?.as_bytes())?;
        let mut wix = Command::new("wix");
        wix.args(["build", "-acceptEula", "wix7", "-pdbtype", "none"])
            .args(["-arch", wix_architecture(), "-ext", DIALOGS])
            .arg("-intermediatefolder")
            .arg(work.join("wix"));
        let helper = Path::new(product.path_helper()).with_extension(consts::EXE_EXTENSION);
        let helper = self.helpers.join(helper);
        let include = self.path_guard.join(PATH_GUARD_INCLUDE);
        for (name, value) in [
            ("ProductId", product.id()),
            ("ProductName", product.name()),
            ("InstallerId", product.installer_id()),
            ("PathGuardInstallerId", product.installer_id()),
            ("ProductVersion", &product::product_version(version)?),
            ("ProductCode", &product::product_code(version, consts::ARCH)),
            ("Content", &self.content.to_string_lossy()),
            ("PathGuardHelper", &helper.to_string_lossy()),
            ("PathGuardInclude", &include.to_string_lossy()),
        ] {
            wix.arg("-d").arg(format!("{name}={value}"));
        }
        if ending == Ending::Failure {
            wix.args(["-d", "Failing=yes"]);
        }
        wix.arg("-out")
            .arg(file)
            .arg(self.repository.root().join(TEMPLATE))
            .arg(&components);
        run(&mut wix, "wix build")?;

        let sealed = seal::seal(read(file)?, self.source_time)?;
        fs::write(file, sealed).map_err(at(file))?;
        let mut stamp = Command::new("pwsh");
        stamp
            .args(["-NoProfile", "-File"])
            .arg(self.path_guard.join(PATH_GUARD_SCRIPT))
            .arg("-Path")
            .arg(file);
        run(&mut stamp, PATH_GUARD_SCRIPT)?;
        fs::write(file, seal::clear_times(read(file)?)?).map_err(at(file))?;
        validate(file)
    }
}

/// Runs every check of Windows Installer's own suite on `file`. The two folders above the files
/// are removed through properties, which ICE64 cannot follow (ADR-0043 rule 5).
fn validate(file: &Path) -> Result<(), PackageError> {
    let program = "wix msi validate";
    let output = Command::new("wix")
        .args(["msi", "validate", "-acceptEula", "wix7"])
        .arg(file)
        .output()
        .map_err(|source| PackageError::Start { program, source })?;
    let text = String::from_utf8_lossy(&output.stdout);
    let errors: Vec<&str> = text.lines().filter(|line| line.contains("error")).collect();
    let accepted = |line: &&&str| {
        line.contains("ICE64: The directory APPLICATIONFOLDER ")
            || line.contains("ICE64: The directory UserPrograms ")
    };
    let known = errors.iter().filter(accepted).count();
    if known == errors.len() && (known > 0 || output.status.success()) {
        return Ok(());
    }
    Err(PackageError::Validation(errors.join("\n")))
}

/// Builds the `PATH` helpers and returns their folder.
fn build_helpers(
    repository: &Repository,
    dependencies: &Dependencies,
) -> Result<PathBuf, PackageError> {
    let mut cargo = cargo_command(repository);
    cargo.args(["build", "--release", "--locked", "--package", HELPER_CRATE]);
    run(&mut cargo, "cargo build")?;
    let folder = dependencies.target_folder().join("release");
    for product in [Product::Release, Product::PreRelease] {
        let name = product.path_helper();
        let file = folder.join(name).with_extension(consts::EXE_EXTENSION);
        windows::check_imports(name, &read(&file)?)?;
    }
    Ok(folder)
}

/// The time that the packages name: `SOURCE_DATE_EPOCH`, or that of the commit.
fn source_time(repository: &Repository) -> Result<u64, PackageError> {
    let time = match env::var(SOURCE_TIME) {
        Ok(time) => time,
        Err(_) => repository.git(&["log", "-1", "--format=%ct"])?,
    };
    let time = time.trim();
    time.parse()
        .map_err(|_not_a_number| PackageError::SourceTime(time.to_owned()))
}

const fn wix_architecture() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    }
}

fn file_name(version: &str) -> String {
    format!("Spurwerk-{version}-{}.msi", consts::ARCH)
}

/// The version after `version`, for the check of the update.
fn next(version: &str) -> String {
    let (start, number) = version.rsplit_once('.').unwrap_or(("", version));
    let number: u16 = number.parse().unwrap_or_default();
    format!("{start}.{}", number.saturating_add(1))
}

/// A version of the product that `version` does not belong to.
fn other(version: &str) -> String {
    match Product::of(version) {
        Product::Release => "1.0.0-alpha.1".to_owned(),
        Product::PreRelease => "1.0.0".to_owned(),
    }
}

fn write(path: &Path, content: &[u8]) -> Result<(), PackageError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(at(folder))?;
    }
    fs::write(path, content).map_err(at(path))
}

fn run(command: &mut Command, program: &'static str) -> Result<(), PackageError> {
    let status = command
        .status()
        .map_err(|source| PackageError::Start { program, source })?;
    if status.success() {
        Ok(())
    } else {
        Err(PackageError::Failed(program))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checks_get_a_later_version_and_the_other_product() {
        assert_eq!(next("1.0.0"), "1.0.1");
        assert_eq!(next("1.0.0-alpha.9"), "1.0.0-alpha.10");
        for version in ["1.0.0", "1.0.0-rc.1"] {
            assert_eq!(Product::of(&next(version)), Product::of(version));
            assert_ne!(Product::of(&other(version)), Product::of(version));
        }
    }
}
