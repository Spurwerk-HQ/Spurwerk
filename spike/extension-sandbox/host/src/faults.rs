// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Interface versions, the limits and the stop request under load.

use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use crate::app::{self, Extension, Failure, Returned, Start, World};
use crate::link::{self, Link};
use crate::model::{Refusal, layout};
use crate::stats::summary;
use crate::wire::{Budget, Call, Settings};
use crate::{Result, component, measure};

fn start(code: &[u8], world: World) -> Result<(Extension, Start)> {
    app::start(code, Settings::default(), world).map_err(|failure| format!("{failure:?}").into())
}

fn ask(kind: &str, amount: u32) -> Call {
    Call::Misbehave { kind: kind.to_owned(), amount }
}

fn describe(result: std::result::Result<Returned, Failure>) -> String {
    match result {
        Ok(returned) => format!("returned {:?}", returned.outcome),
        Err(failure) => format!("{failure:?}"),
    }
}

pub fn versions() -> Result<()> {
    let pieces = layout(40);
    for name in ["ext-1_0.wasm", "ext-1_1.wasm"] {
        let world = World { pieces: Arc::new(pieces.clone()), refusal: Some(Refusal::Locked), ..World::default() };
        let (mut extension, start) = start(&component(name)?, world)?;
        println!("{name}: interface {}", start.interface);
        println!("  check: {}", describe(extension.call(Call::CheckLayout(pieces.clone()), Budget::LARGE)));
        println!(
            "  a refusal `locked`, new in 1.1: {}",
            describe(extension.call(ask("refusal", 1), Budget::LARGE))
        );
    }
    for name in ["cpython-wasi.wasm"] {
        let begin = Instant::now();
        let result = app::start(&component(name)?, Settings::default(), World::default());
        println!("{name}: {:?} after {:?}", result.err(), begin.elapsed());
    }
    Ok(())
}

pub fn limits() -> Result<()> {
    let code = component("ext-1_1.wasm")?;
    let (mut neighbour, _) = start(&code, World::default())?;
    println!("| fault | limit | outcome | after ms | memory of the process, MiB (working set, private) | called again |");
    println!("|---|---|---|---|---|---|");
    let fuel = Budget { fuel: 100_000_000, deadline_ms: 60_000 };
    let deadline = Budget { fuel: u64::MAX / 2, deadline_ms: 100 };
    let cases = [
        ("endless loop", "100,000,000 fuel", ask("spin", 1), fuel),
        ("endless loop", "100 ms", ask("spin", 1), deadline),
        ("unbounded memory", "256 MiB", ask("memory", 1), Budget::LARGE),
        ("unbounded recursion", "wasmtime's 512 KiB stack", ask("recursion", 1), Budget::LARGE),
        ("panic", "none", ask("panic", 1), Budget::LARGE),
        ("a log line of 32 MiB", "16 MiB per host call", ask("big-log", 32 << 20), Budget::LARGE),
        ("log flood of 1,000,000 lines", "bounded queue", ask("log-flood", 1_000_000), Budget::LARGE),
        ("5,000 drive commands", "100 per second", ask("drive-flood", 5_000), Budget::LARGE),
    ];
    for (fault, limit, call, budget) in cases {
        let world = World::default();
        let counters = Arc::clone(&world.counters);
        let (mut extension, _) = start(&code, world)?;
        let begin = Instant::now();
        let outcome = describe(extension.call(call, budget));
        let after = begin.elapsed().as_secs_f64() * 1e3;
        let (working, private) = measure::memory(extension.child.id());
        let again = describe(extension.call(ask("nothing", 5), Budget::LARGE));
        println!(
            "| {fault} | {limit} | {outcome}; {} logs, {} drives refused | {after:.1} | {working:.1}, {private:.1} | {again} |",
            counters.logs.load(Ordering::Relaxed),
            counters.refused_drives.load(Ordering::Relaxed),
        );
    }
    let begin = Instant::now();
    let huge = app::start(&vec![0; app::MAX_CODE + 1], Settings::default(), World::default()).err();
    println!("| a file above the size limit | 64 MiB | {huge:?} | {:.1} | | |", begin.elapsed().as_secs_f64() * 1e3);
    let begin = Instant::now();
    let garbage = app::start(&vec![0; 1 << 20], Settings::default(), World::default()).err();
    println!("| a file that is no component | none | {garbage:?} | {:.1} | | |", begin.elapsed().as_secs_f64() * 1e3);
    let (mut extension, _) = start(&code, World::default())?;
    extension.begin(ask("spin", 1), Budget::LARGE)?;
    let begin = Instant::now();
    let outcome = describe(extension.finish(Duration::from_millis(200)));
    println!("| endless loop, the process's own limits off | the app kills after 200 ms | {outcome} | {:.1} | | |", begin.elapsed().as_secs_f64() * 1e3);
    let (mut extension, _) = start(&code, World::default())?;
    extension.begin(ask("spin", 1), Budget::LARGE)?;
    extension.child.kill()?;
    let begin = Instant::now();
    let outcome = describe(extension.finish(Duration::from_secs(5)));
    println!("| the process dies | none | {outcome} | {:.1} | | |", begin.elapsed().as_secs_f64() * 1e3);
    println!("\nThe neighbour that ran all the time: {}", describe(neighbour.call(ask("nothing", 9), Budget::LARGE)));
    Ok(())
}

fn leb(mut value: usize, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        out.push(if value == 0 { byte } else { byte | 0x80 });
        if value == 0 {
            return;
        }
    }
}

fn section(id: u8, body: &[u8], out: &mut Vec<u8>) {
    out.push(id);
    leb(body.len(), out);
    out.extend_from_slice(body);
}

/// A component whose module holds `functions` functions of `rounds` steps each; every step branches
/// and keeps all 200 locals alive.
fn bomb(functions: usize, rounds: usize) -> Vec<u8> {
    const LOCALS: usize = 200;
    let mut code = vec![1];
    leb(LOCALS, &mut code);
    code.push(0x7f);
    for step in 0..rounds {
        let local = |index: usize, op: u8, code: &mut Vec<u8>| {
            code.push(op);
            leb(index % LOCALS, code);
        };
        local(step, 0x20, &mut code);
        code.extend([0x04, 0x40]);
        local(step * 7 + 1, 0x20, &mut code);
        local(step * 13 + 5, 0x20, &mut code);
        code.push(0x6a);
        local(step * 3 + 2, 0x21, &mut code);
        code.push(0x0b);
    }
    code.push(0x0b);
    let mut bodies = Vec::new();
    leb(functions, &mut bodies);
    let mut types = Vec::new();
    leb(functions, &mut types);
    for _ in 0..functions {
        leb(code.len(), &mut bodies);
        bodies.extend_from_slice(&code);
        types.push(0);
    }
    let mut module = b"\0asm\x01\0\0\0".to_vec();
    section(1, &[1, 0x60, 0, 0], &mut module);
    section(3, &types, &mut module);
    section(10, &bodies, &mut module);
    let mut component = b"\0asm\x0d\0\x01\0".to_vec();
    section(1, &module, &mut component);
    component
}

pub fn compile_bomb() -> Result<()> {
    println!("| functions | steps | bytes | outcome | after s | highest memory, MiB (working set, private) |\n|---|---|---|---|---|---|");
    for (functions, rounds) in [(1, 1_000), (1, 10_000), (1, 50_000), (1, 500_000), (100, 5_000)] {
        let code = bomb(functions, rounds);
        let bytes = code.len();
        let mut extension = Extension::spawn(World::default(), Link::chosen())?;
        let id = extension.child.id();
        let watch = thread::spawn(move || {
            let mut highest = (0.0_f64, 0.0_f64);
            loop {
                let (working, private) = measure::memory(id);
                if working == 0.0 {
                    return highest;
                }
                highest = (highest.0.max(working), highest.1.max(private));
                thread::sleep(Duration::from_millis(50));
            }
        });
        let begin = Instant::now();
        let outcome = extension.load(code, Settings::default(), Duration::from_secs(10)).map(|_| ());
        let after = begin.elapsed().as_secs_f64();
        extension.end();
        let highest = watch.join().unwrap_or_default();
        println!("| {functions} | {rounds} | {bytes} | {outcome:?} | {after:.2} | {:.0}, {:.0} |", highest.0, highest.1);
    }
    Ok(())
}

/// How long the app waits for a stop request before it counts as lost.
const STOP_WAIT: Duration = Duration::from_secs(2);

fn stop_case(label: &str, code: &[u8], call: &Call, rounds: usize, link: Link, hung: bool, crowd: usize) -> Result<()> {
    let mut others = Vec::new();
    for _ in 0..crowd {
        let (other, _) = start(code, World::default())?;
        other.begin(ask("log-flood", u32::MAX), Budget::LARGE)?;
        others.push(other);
    }
    let mut times = Vec::new();
    let mut lost = 0;
    let fresh = || -> Result<(Extension, World)> {
        let world = World::default();
        let mut extension = Extension::spawn(world.clone(), link)?;
        extension
            .load(code.to_vec(), Settings::default(), Duration::from_secs(60))
            .map_err(|failure| format!("{failure:?}"))?;
        world.hung.store(hung, Ordering::Relaxed);
        Ok((extension, world))
    };
    let mut pair = fresh()?;
    for _ in 0..rounds {
        pair.0.begin(call.clone(), Budget::LARGE)?;
        match pair.0.stops.recv_timeout(STOP_WAIT) {
            Ok((_, time)) => times.push(time),
            Err(_) => lost += 1,
        }
        if hung {
            // Nothing more comes back from an extension whose messages the app does not read.
            pair = fresh()?;
        } else {
            pair.0.finish(Duration::from_secs(30)).map_err(|failure| format!("{failure:?}"))?;
        }
    }
    println!("| {label} | {} | {lost} | {} |", times.len(), summary(times));
    Ok(())
}

pub fn stop() -> Result<()> {
    let code = component("ext-1_1.wasm")?;
    println!("| case | stops received | lost | median us | p99 us | max us |\n|---|---|---|---|---|---|");
    let logs = ask("log-flood-then-stop", 5_000);
    let drives = ask("drive-flood-then-stop", 500);
    stop_case("idle", &code, &ask("stop", 1), 1_000, Link::chosen(), false, 0)?;
    stop_case("after 5,000 log lines", &code, &logs, 200, Link::chosen(), false, 0)?;
    stop_case("after 500 drive commands", &code, &drives, 100, Link::chosen(), false, 0)?;
    stop_case("after 5,000 log lines, the app does not read", &code, &logs, 10, Link::chosen(), true, 0)?;
    stop_case("after a question the app does not answer", &code, &ask("drive-flood-then-stop", 1), 3, Link::chosen(), true, 0)?;
    stop_case("same, log lines written by the guest's own thread", &code, &logs, 3, Link::PipesDirect, true, 0)?;
    stop_case("19 other extensions flood without end", &code, &logs, 100, Link::chosen(), false, 19)?;
    Ok(())
}


/// Connects to the app's socket again and again without the key, holding each connection open.
pub fn intrude(name: &str) -> Result<()> {
    let mut held = Vec::new();
    loop {
        if let Ok(stream) = link::connect(name) {
            held.push(stream);
        }
    }
}

/// An app that starts an extension with an endless loop, prints its process id and dies.
pub fn abandon(link: &str) -> Result<()> {
    let link = if link == "pipes" { Link::Pipes } else { Link::Socket };
    let mut extension = Extension::spawn(World::default(), link)?;
    extension
        .load(component("ext-1_1.wasm")?, Settings::default(), Duration::from_secs(60))
        .map_err(|failure| format!("{failure:?}"))?;
    extension.begin(ask("spin", 1), Budget::LARGE)?;
    println!("{}", extension.child.id());
    std::process::abort();
}

/// How the connection behaves when others interfere and when the app dies.
pub fn connection() -> Result<()> {
    let program = std::env::current_exe()?;
    println!("| case | extensions started | failed | foreign connections refused | median ms to connect |\n|---|---|---|---|---|");
    for (case, intruders) in [("undisturbed", 0), ("4 processes connect to the same name", 4)] {
        let (mut started, mut failed, mut times) = (0, 0, Vec::new());
        let before = link::REFUSED.load(Ordering::Relaxed);
        for _ in 0..20 {
            let mut others = Vec::new();
            let begin = Instant::now();
            let extension = Extension::spawn_announced(World::default(), Link::Socket, |name| {
                for _ in 0..intruders {
                    others.extend(Command::new(&program).args(["--role", "intruder", name]).spawn());
                }
                if intruders > 0 {
                    thread::sleep(Duration::from_millis(200));
                }
            });
            times.push(begin.elapsed().as_secs_f64() * 1e3);
            match extension {
                Ok(_) => started += 1,
                Err(error) => {
                    failed += 1;
                    println!("{error}");
                }
            }
            for mut other in others {
                other.kill()?;
                other.wait()?;
            }
        }
        times.sort_by(f64::total_cmp);
        let refused = link::REFUSED.load(Ordering::Relaxed) - before;
        println!("| {case} | {started} | {failed} | {refused} | {:.1} |", times[times.len() / 2]);
    }
    println!("\n| the app dies while its extension loops | the process is gone after ms |\n|---|---|");
    for link in ["socket", "pipes"] {
        let output = Command::new(&program).args(["--role", "abandon", link]).output()?;
        let begin = Instant::now();
        let id: u32 = String::from_utf8(output.stdout)?.trim().parse()?;
        while measure::memory(id).0 > 0.0 && begin.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(1));
        }
        println!("| {link} | {:.1}{} |", begin.elapsed().as_secs_f64() * 1e3, if measure::memory(id).0 > 0.0 { ", still running" } else { "" });
    }
    Ok(())
}