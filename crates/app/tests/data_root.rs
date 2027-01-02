// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Both programs and their data root, run as the user starts them.

#![expect(
    clippy::unwrap_used,
    reason = "a helper that fails has to fail its test"
)]

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::process::Output;

use spwk_data_root::api::DataRoot;
use spwk_data_root::api::ProgramVersion;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::is_plain_line;
use spwk_testkit::api::DiskFileService;
use spwk_testkit::api::TestFolder;

const VERSION: ProgramVersion = ProgramVersion::new(env!("CARGO_PKG_VERSION"));
const HEADLESS: &str = env!("CARGO_BIN_EXE_spurwerk-headless");
#[cfg(feature = "desktop")]
const PROGRAMS: [&str; 2] = [env!("CARGO_BIN_EXE_spurwerk"), HEADLESS];
#[cfg(not(feature = "desktop"))]
const PROGRAMS: [&str; 1] = [HEADLESS];

/// A portable copy of a program, so that no test touches the data of an installation.
struct Installation {
    folder: TestFolder,
    program: FileLocation,
}

impl Installation {
    fn new(program: &str) -> Self {
        let folder = TestFolder::new();
        let name = Path::new(program).file_name().unwrap();
        let copy = folder.location(name.to_str().unwrap());
        copy_program(Path::new(program), copy.as_path());
        fs::write(folder.location("spurwerk.portable").as_path(), "").unwrap();
        Self {
            folder,
            program: copy,
        }
    }

    /// The program without arguments; on macOS, which has no portable version, `HOME` leads it.
    fn command(&self) -> Command {
        let mut command = Command::new(self.program.as_path());
        command
            .env_remove("SPWK_DATA_ROOT")
            .env_remove("XDG_DATA_HOME")
            .env("HOME", self.folder.path());
        command
    }

    fn run_with(&self, data_root: &Path) -> Output {
        let mut command = self.command();
        command.arg("--data-root").arg(data_root).output().unwrap()
    }
}

#[cfg(not(unix))]
fn copy_program(from: &Path, to: &Path) {
    fs::copy(from, to).unwrap();
}

/// Copies in a process of its own: a file that this process writes stays open in every process
/// that another test starts meanwhile, and Unix refuses to run a program that is open for writing.
#[cfg(unix)]
fn copy_program(from: &Path, to: &Path) {
    let status = Command::new("cp").arg(from).arg(to).status().unwrap();
    assert!(status.success(), "cp has to copy the program");
}

fn error_text(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn a_program_leaves_a_data_root_in_use_alone_and_names_it() {
    let folder = TestFolder::new();
    let root = folder.location("first root");
    let _running = DataRoot::open(&DiskFileService, &root, VERSION).unwrap();
    for program in PROGRAMS {
        let output = Installation::new(program).run_with(root.as_path());
        assert!(!output.status.success(), "{program} has to stop");
        let text = error_text(&output);
        assert!(text.contains("already running"), "{text}");
        assert!(text.contains("first root"), "{text}");
    }
    let other = folder.location("second root");
    let output = Installation::new(HEADLESS).run_with(other.as_path());
    assert!(output.status.success(), "{}", error_text(&output));
}

#[test]
fn a_program_writes_nothing_into_a_folder_with_other_files() {
    let folder = TestFolder::new();
    fs::write(folder.location("letter.txt").as_path(), "").unwrap();
    for program in PROGRAMS {
        let output = Installation::new(program).run_with(folder.path());
        assert!(!output.status.success(), "{program} has to stop");
        assert_eq!(folder.names().unwrap(), ["letter.txt"]);
    }
}

#[test]
fn the_option_beats_the_variable_and_the_variable_the_installation() {
    let folder = TestFolder::new();
    let installation = Installation::new(HEADLESS);
    let variable = folder.location("variable");
    let mut command = installation.command();
    command.env("SPWK_DATA_ROOT", variable.as_path());
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", error_text(&output));
    assert_eq!(folder.names().unwrap(), ["variable"]);
    fs::remove_dir_all(variable.as_path()).unwrap();
    command
        .arg("--data-root")
        .arg(folder.location("option").as_path());
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", error_text(&output));
    assert_eq!(folder.names().unwrap(), ["option"]);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_portable_program_keeps_its_data_beside_it_or_stops() {
    let installation = Installation::new(HEADLESS);
    let data = installation.folder.location("spurwerk-data");
    fs::write(data.as_path(), "in the way").unwrap();
    let output = installation.command().output().unwrap();
    assert!(!output.status.success(), "the program has to stop");
    assert!(error_text(&output).contains("spurwerk-data"));
    fs::remove_file(data.as_path()).unwrap();
    assert!(installation.command().status().unwrap().success());
    assert!(data.join("pre-releases").as_path().is_dir());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn an_installation_in_use_remembers_the_folders_chosen_instead() {
    let folder = TestFolder::new();
    let installation = Installation::new(HEADLESS);
    let own = installation.folder.location("spurwerk-data/pre-releases");
    let list = own.join(env!("CARGO_PKG_VERSION")).join("overrides.toml");
    installation.run_with(folder.location("first").as_path());
    assert!(!list.as_path().exists());
    assert!(installation.command().status().unwrap().success());
    installation.run_with(folder.location("second").as_path());
    let list = fs::read_to_string(list.as_path()).unwrap();
    assert!(list.contains("second") && !list.contains("first"), "{list}");
}

/// A terminal obeys control characters and shows text in the direction that it asks for.
#[test]
fn the_terminal_gets_no_hidden_characters() {
    let folder = TestFolder::new();
    let installation = Installation::new(HEADLESS);
    let root = folder.location("root");
    let mut wrong_option = installation.command();
    let output = wrong_option.arg("--a\u{1b}[2J\u{202e}").output().unwrap();
    assert_plain_lines(&output);

    assert!(installation.run_with(root.as_path()).status.success());
    let own = root.join("pre-releases").join(env!("CARGO_PKG_VERSION"));
    fs::create_dir_all(own.join("languages/a\u{202e}b").as_path()).unwrap();
    let pack = own.join("languages/fr-FR");
    fs::create_dir_all(pack.as_path()).unwrap();
    let manifest = "tag = \"fr-FR\"\nnative-name = \"n\"\nenglish-name = \"e\"\n\
                    version = \"1\"\nlicence = \"MIT\"\n[formats]\ndecimal-separator = \",\"\n\
                    group-separator = \" \"\ndate = \"dd.MM.yyyy\"\n";
    fs::write(pack.join("language.toml").as_path(), manifest).unwrap();
    let message = "start-language-pack-refused = { \"\\u001b\" }[2J { $name }: { $cause }\n";
    fs::write(pack.join("start.ftl").as_path(), message).unwrap();
    let settings = own.join("settings/settings.toml");
    fs::write(settings.as_path(), "schema = 1\nlanguage = \"fr-FR\"\n").unwrap();
    let output = installation.run_with(root.as_path());
    assert!(output.status.success(), "{}", error_text(&output));
    assert_plain_lines(&output);
    assert!(error_text(&output).contains("\\u{1b}[2J"));
}

fn assert_plain_lines(output: &Output) {
    let text = error_text(output);
    assert!(text.contains("[2J"), "{}", text.escape_debug());
    let are_plain = text.lines().all(|line| is_plain_line(line, 1000));
    assert!(are_plain, "{}", text.escape_debug());
}

#[test]
fn the_log_names_no_user_no_computer_and_no_path() {
    let folder = TestFolder::new();
    let root = folder.location("private folder");
    let version = env!("CARGO_PKG_VERSION");
    let own = root.join("pre-releases").join(version);
    let installation = Installation::new(HEADLESS);
    assert!(installation.run_with(root.as_path()).status.success());
    let settings = own.join("settings").join("settings.toml");
    for content in [
        "schema = 1\nlanguage = private text\n",
        "schema = 1\nlanguage = \"private text\"\ntheme = \"private text\"\n",
        "schema = 1\nlanguage = [\"private text\"]\n",
        "schema = 9\n",
    ] {
        fs::write(settings.as_path(), content).unwrap();
        let output = installation.run_with(root.as_path());
        assert!(output.status.success(), "{}", error_text(&output));
        assert!(
            !output.stderr.is_empty(),
            "the user has to learn of {content}"
        );
    }
    let log = own.join("logs").join("spurwerk.log");
    let log = fs::read_to_string(log.as_path()).unwrap();
    assert_eq!(log.matches("started with a problem").count(), 4, "{log}");
    let users = ["USERNAME", "USER", "COMPUTERNAME", "HOSTNAME"].map(env::var);
    let users = users.into_iter().flatten().map(|name| format!(" {name} "));
    let home = env::home_dir().unwrap().to_string_lossy().into_owned();
    let folder = folder.path().to_string_lossy().into_owned();
    for private in users.chain([home, folder, "private".to_owned()]) {
        assert!(!log.contains(&private), "{private} is in the log:\n{log}");
    }
}

fn remove_unattended(mut command: Command) -> Output {
    command.arg("--remove-data-unattended").output().unwrap()
}

#[test]
fn an_unattended_removal_deletes_the_own_data_and_names_the_chosen_folders() {
    for program in PROGRAMS {
        let installation = Installation::new(HEADLESS);
        let folder = TestFolder::new();
        let chosen = folder.location("chosen");
        let output = installation.command().output().unwrap();
        assert!(output.status.success(), "{}", error_text(&output));
        let output = installation.run_with(chosen.as_path());
        assert!(output.status.success(), "{}", error_text(&output));

        let copy = installation.folder.location("remover.exe");
        copy_program(Path::new(program), copy.as_path());
        let remover = || {
            let mut command = Command::new(copy.as_path());
            command
                .env_remove("SPWK_DATA_ROOT")
                .env_remove("XDG_DATA_HOME")
                .env("HOME", installation.folder.path());
            command
        };
        let output = remove_unattended(remover());
        let text = error_text(&output);
        assert!(output.status.success(), "{program}: {text}");
        assert!(text.contains("Deleted"), "{program}: {text}");
        assert!(text.contains("chosen"), "{program}: {text}");
        assert!(chosen.as_path().exists(), "{program}");

        let output = remove_unattended(remover());
        assert!(output.status.success(), "{program} finds nothing left");
        assert_eq!(error_text(&output), "", "{program}");

        let mut command = remover();
        command.arg("--data-root").arg(chosen.as_path());
        let output = remove_unattended(command);
        assert!(output.status.success(), "{}", error_text(&output));
        assert_eq!(folder.names().unwrap(), Vec::<String>::new(), "{program}");
    }
}

#[test]
fn an_unattended_removal_fails_while_the_data_is_in_use() {
    let folder = TestFolder::new();
    let root = folder.location("root");
    let running = DataRoot::open(&DiskFileService, &root, VERSION).unwrap();
    for program in PROGRAMS {
        let installation = Installation::new(program);
        let mut command = installation.command();
        command.arg("--data-root").arg(root.as_path());
        let output = remove_unattended(command);
        assert!(!output.status.success(), "{program}");
        let text = error_text(&output);
        assert!(text.contains("another program uses it"), "{text}");
        assert!(root.as_path().exists(), "{program}");
    }
    drop(running);
}
