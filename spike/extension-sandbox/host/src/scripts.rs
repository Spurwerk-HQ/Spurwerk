// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The same scripts on Monty and CPython.

use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::app::{self, Extension, Failure, Returned, World};
use crate::wire::{Budget, Call, Outcome, Settings};
use crate::{Result, component, measure};

const INTERPRETERS: [(&str, &str); 2] = [("Monty", "monty-nosimd.wasm"), ("CPython", "cpython.wasm")];
const MEMORY_LIMIT: u32 = 64 << 20;

fn read(folder: &str) -> Result<Vec<(String, String)>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../python").join(folder);
    let mut scripts = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        scripts.push((name, std::fs::read_to_string(path)?));
    }
    scripts.sort();
    Ok(scripts)
}

fn script(source: &str) -> Call {
    Call::Script { source: source.to_owned(), seed: 42, memory_limit: MEMORY_LIMIT }
}

fn take(lines: &Mutex<String>) -> String {
    std::mem::take(&mut lines.lock().unwrap_or_else(PoisonError::into_inner))
}

/// The interpreter as bytecode, so that every case starts at once.
fn prepare(file: &str) -> Result<Vec<u8>> {
    measure::bytecode(&component(file)?, &measure::settings_for(file))
}

fn load(file: &str, code: &[u8], world: World) -> Result<Extension> {
    app::start(code, Settings { precompiled: true, ..measure::settings_for(file) }, world)
        .map(|(extension, _)| extension)
        .map_err(|failure| format!("{failure:?}").into())
}

fn describe(result: std::result::Result<Returned, Failure>) -> String {
    match result {
        Ok(Returned { outcome: Outcome::Script(Ok(())), .. }) => "finished".to_owned(),
        Ok(Returned { outcome: Outcome::Script(Err(failure)), .. }) => {
            let message = failure.message.trim_start_matches(&format!("{}: ", failure.kind));
            format!("{} in line {}: {message}", failure.kind, failure.line)
        }
        Ok(returned) => format!("{:?}", returned.outcome),
        Err(failure) => format!("{failure:?}"),
    }
}

pub fn same_results() -> Result<()> {
    let mut results = Vec::new();
    for (_, file) in INTERPRETERS {
        let world = World { print: true, ..World::default() };
        let code = prepare(file)?;
        let mut extension = load(file, &code, world.clone())?;
        let mut outputs = Vec::new();
        for (_, source) in read("subset")? {
            let end = describe(extension.call(script(&source), Budget::LARGE));
            if end.starts_with("Failed") {
                extension = load(file, &code, world.clone())?;
            }
            outputs.push((end, take(&world.lines)));
        }
        results.push(outputs);
    }
    println!("| script | same | Monty | CPython |\n|---|---|---|---|");
    for (index, (name, _)) in read("subset")?.into_iter().enumerate() {
        let (monty, cpython) = (&results[0][index], &results[1][index]);
        println!("| {name} | {} | {} | {} |", if monty == cpython { "yes" } else { "NO" }, monty.0, cpython.0);
        if monty != cpython {
            println!("```\n{}\n--- CPython\n{}```", monty.1, cpython.1);
        }
    }
    Ok(())
}

pub fn speed() -> Result<()> {
    println!("| script | interpreter | median ms of 3 | fuel |\n|---|---|---|---|");
    for (interpreter, file) in INTERPRETERS {
        let code = prepare(file)?;
        for (name, source) in read("speed")? {
            let mut extension = load(file, &code, World::default())?;
            let mut times = Vec::new();
            let mut fuel = 0;
            for _ in 0..3 {
                let begin = Instant::now();
                let result = extension.call(script(&source), Budget::LARGE);
                times.push(begin.elapsed().as_secs_f64() * 1e3);
                match result {
                    Ok(Returned { outcome: Outcome::Script(Ok(())), fuel_used, .. }) => fuel = fuel_used,
                    other => println!("| {name} | {interpreter} | {} | |", describe(other)),
                }
            }
            times.sort_by(f64::total_cmp);
            println!("| {name} | {interpreter} | {:.2} | {fuel} |", times[1]);
        }
    }
    Ok(())
}

pub fn limits() -> Result<()> {
    println!("| interpreter | case | outcome | after ms | memory, MiB (working set, private) | next script |\n|---|---|---|---|---|---|");
    let cases = [
        ("endless loop, 500 ms", "while True:\n    pass\n", Budget { deadline_ms: 500, ..Budget::LARGE }),
        ("endless loop caught, 500 ms", "while True:\n    try:\n        while True:\n            pass\n    except BaseException:\n        pass\n", Budget { deadline_ms: 500, ..Budget::LARGE }),
        ("memory in small pieces", "x = []\nwhile True:\n    x.append('a' * 1000 + str(len(x)))\n", Budget::LARGE),
        ("memory at once", "x = 'a' * 2_000_000_000\n", Budget::LARGE),
        ("deep recursion", "def f(n):\n    return f(n + 1)\nf(0)\n", Budget::LARGE),
        ("deep nesting in the source", "x = NEST\n", Budget::LARGE),
        ("huge number", "x = 10 ** 1_000_000_00\n", Budget { deadline_ms: 5_000, ..Budget::LARGE }),
    ];
    for (interpreter, file) in INTERPRETERS {
        let code = prepare(file)?;
        for (label, source, budget) in &cases {
            let mut extension = load(file, &code, World::default())?;
            let source = source.replace("NEST", &format!("{}1{}", "(".repeat(5_000), ")".repeat(5_000)));
            let begin = Instant::now();
            let outcome = describe(extension.call(script(&source), *budget));
            let after = begin.elapsed().as_secs_f64() * 1e3;
            let (working, private) = measure::memory(extension.child.id());
            let again = describe(extension.call(script("x = 1\n"), Budget::LARGE));
            println!("| {interpreter} | {label} | {outcome} | {after:.0} | {working:.0}, {private:.0} | {again} |");
        }
        let world = World { hold_waits: true, ..World::default() };
        let mut extension = load(file, &code, world)?;
        let before = measure::memory(extension.child.id());
        let source = &read("speed")?.into_iter().find(|(name, _)| name == "rule").ok_or("no rule")?.1;
        extension.begin(script(source), Budget::LARGE)?;
        std::thread::sleep(Duration::from_millis(500));
        let waiting = measure::memory(extension.child.id());
        println!("| {interpreter} | loaded, then a script that waits for a block | waits | | {:.1}, {:.1} then {:.1}, {:.1} | |", before.0, before.1, waiting.0, waiting.1);
        extension.end();
    }
    Ok(())
}


