// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for ADR-0057: one process per extension, wasmtime with Pulley inside it.

mod app;
mod bindings;
mod faults;
#[cfg(feature = "incremental")]
mod incremental;
mod link;
mod measure;
mod model;
mod process;
mod sandbox;
mod scripts;
mod stats;
mod ticker;
mod wire;

use std::error::Error;
use std::path::Path;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Bytes of a component that `build-guests.ps1` wrote.
pub fn component(name: &str) -> Result<Vec<u8>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../components").join(name);
    std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()).into())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["--role", role, rest @ ..] = &args[..] {
        return Ok(match (*role, rest) {
            ("extension", []) => process::run(link::Link::Pipes)?,
            ("extension-direct", []) => process::run(link::Link::PipesDirect)?,
            ("extension-socket", []) => process::run(link::Link::Socket)?,
            ("intruder", [name]) => faults::intrude(name)?,
            ("abandon", [link]) => faults::abandon(link)?,
            ("echo", []) => process::echo_pipes()?,
            ("echo-socket", [name]) => measure::echo_socket(name)?,
            ("nothing", []) => {}
            _ => return Err("unknown role".into()),
        });
    }
    // The run script sets affinity and priority right after the start.
    std::thread::sleep(std::time::Duration::from_millis(500));
    match args[..] {
        ["transport"] => measure::transport(),
        ["start", name, count] => measure::start(name, count.parse()?, false),
        ["start-bytecode", name, count] => measure::start(name, count.parse()?, true),
        ["compile", name, variant] => measure::compile(name, variant),
        #[cfg(feature = "incremental")]
        ["incremental", name] => incremental::compare(name),
        ["write-bytecode", name, file] => measure::write_bytecode(name, file),
        ["calls"] => measure::calls(),
        ["versions"] => faults::versions(),
        ["limits"] => faults::limits(),
        ["compile-bomb"] => faults::compile_bomb(),
        ["stop"] => faults::stop(),
        ["connection"] => faults::connection(),
        ["scripts"] => scripts::same_results(),
        ["script-speed"] => scripts::speed(),
        ["script-limits"] => scripts::limits(),
        _ => Err("name a scenario, see README.md".into()),
    }
}



