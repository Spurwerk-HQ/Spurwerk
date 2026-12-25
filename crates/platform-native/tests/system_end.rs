// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ends a program with a signal, which needs a program without the test harness.

use std::error::Error;
#[cfg(unix)]
use std::io;
#[cfg(unix)]
use std::io::Write as _;

/// Makes this program the one that is ended.
#[cfg(unix)]
const WATCHED: &str = "--watched";

#[cfg(unix)]
fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args().any(|argument| argument == WATCHED) {
        return wait_for_the_end();
    }
    for (signal, code) in [("-TERM", 143), ("-HUP", 129), ("-INT", 130)] {
        check(signal, code)?;
    }
    Ok(())
}

/// Ends a copy of this program with `signal`; it has to do its last work and end with `code`.
#[cfg(unix)]
fn check(signal: &str, code: i32) -> Result<(), Box<dyn Error>> {
    use std::io::BufRead as _;
    use std::io::BufReader;
    use std::process::Command;
    use std::process::Stdio;

    let mut command = Command::new(std::env::current_exe()?);
    let mut program = command.arg(WATCHED).stdout(Stdio::piped()).spawn()?;
    let output = program.stdout.take().ok_or("there is no output")?;
    let mut lines = BufReader::new(output).lines();
    let ready = lines.next().transpose()?;
    assert_eq!(ready.as_deref(), Some("ready"));
    let sent = Command::new("kill")
        .args([signal, &program.id().to_string()])
        .status()?;
    assert!(sent.success(), "kill {signal}");
    let last = lines.next().transpose()?;
    assert_eq!(last.as_deref(), Some("last work"), "{signal}");
    assert_eq!(program.wait()?.code(), Some(code), "{signal}");
    Ok(())
}

#[cfg(unix)]
fn wait_for_the_end() -> Result<(), Box<dyn Error>> {
    let _watch = spwk_platform_native::api::watch_system_end(|| say("last work"))?;
    say("ready");
    std::thread::sleep(std::time::Duration::from_secs(60));
    Err("no signal came".into())
}

#[cfg(unix)]
fn say(text: &str) {
    let mut output = io::stdout().lock();
    writeln!(output, "{text}").unwrap_or_default();
}

/// Windows sends its messages to every window of the session, so only the start is tried here; the
/// crate `session-end-guard` tests the rest.
#[cfg(windows)]
fn main() -> Result<(), Box<dyn Error>> {
    let _watch = spwk_platform_native::api::watch_system_end(|| {})?;
    Ok(())
}
