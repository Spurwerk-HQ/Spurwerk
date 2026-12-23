// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the sandbox costs: transport, start, compilation and calls.

use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Stream};
use sysinfo::{Pid, ProcessesToUpdate, System};

use crate::app::{self, Desk, World};
use crate::model::{Finding, Piece, PieceKind, Severity, layout, trains};
use crate::process;
use crate::sandbox::{self, Loaded, Outside};
use crate::stats::{nanos, summary};
use crate::wire::{self, Answer, Budget, Call, Request, Settings};
use crate::{Result, component};

/// Working set and private memory of a process in MiB.
pub fn memory(id: u32) -> (f64, f64) {
    let pid = Pid::from_u32(id);
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    system.process(pid).map_or((0.0, 0.0), |process| {
        (process.memory() as f64 / 1_048_576.0, process.virtual_memory() as f64 / 1_048_576.0)
    })
}

fn ping(
    input: &mut impl std::io::Write,
    output: &mut impl std::io::Read,
    label: &str,
) -> Result<()> {
    for (size, rounds) in [(16, 5_000), (1 << 10, 5_000), (64 << 10, 2_000), (1 << 20, 100)] {
        let message = vec![7_u8; size];
        let mut times = Vec::with_capacity(rounds);
        for _ in 0..rounds {
            let start = Instant::now();
            wire::send(input, &message)?;
            let _back: Vec<u8> = wire::receive(output)?;
            times.push(nanos(start.elapsed()));
        }
        println!("| {label} | {size} | {} |", summary(times));
    }
    Ok(())
}

pub fn echo_socket(name: &str) -> std::io::Result<()> {
    let stream = Stream::connect(name.to_ns_name::<GenericNamespaced>()?)?;
    let (receiver, sender) = stream.split();
    process::echo(receiver, sender)
}

pub fn transport() -> Result<()> {
    println!("| transport | bytes | median us | p99 us | max us |\n|---|---|---|---|---|");
    let program = std::env::current_exe()?;
    let mut child = Command::new(&program)
        .args(["--role", "echo"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let (Some(mut input), Some(mut output)) = (child.stdin.take(), child.stdout.take()) {
        ping(&mut input, &mut output, "standard pipes")?;
    }
    child.wait()?;
    let name = format!("spwk-spike-{}", std::process::id());
    let listener =
        ListenerOptions::new().name(name.as_str().to_ns_name::<GenericNamespaced>()?).create_sync()?;
    let mut child =
        Command::new(&program).args(["--role", "echo-socket", &name]).stderr(Stdio::null()).spawn()?;
    let (mut output, mut input) = listener.accept()?.split();
    ping(&mut input, &mut output, "interprocess socket")?;
    drop((input, output));
    child.kill()?;
    child.wait()?;
    let mut times = Vec::new();
    for _ in 0..20 {
        let start = Instant::now();
        Command::new(&program).args(["--role", "nothing"]).status()?;
        times.push(nanos(start.elapsed()));
    }
    println!("\nA process of this program that ends at once, us: {}", summary(times));
    Ok(())
}

/// Starts `count` processes at once and reads their memory when they are idle.
pub fn start(name: &str, count: usize, precompiled: bool) -> Result<()> {
    let settings = Settings { precompiled, ..settings_for(name) };
    let code = component(name)?;
    let code = if precompiled { bytecode(&code, &settings_for(name))? } else { code };
    let world = World::default();
    let begin = Instant::now();
    let started: Vec<_> = thread::scope(|scope| {
        let handles: Vec<_> = (0..count)
            .map(|_| scope.spawn(|| app::start(&code, settings, world.clone())))
            .collect();
        handles.into_iter().filter_map(|handle| handle.join().ok()).collect()
    });
    let all = begin.elapsed();
    let mut running = Vec::new();
    for result in started {
        running.push(result.map_err(|failure| format!("{failure:?}"))?);
    }
    thread::sleep(Duration::from_millis(500));
    let median = |value: &dyn Fn(&app::Start) -> f64| {
        let mut values: Vec<f64> = running.iter().map(|(_, start)| value(start)).collect();
        values.sort_by(f64::total_cmp);
        values[values.len() / 2]
    };
    let sizes: Vec<_> = running.iter().map(|(extension, _)| memory(extension.child.id())).collect();
    let mean = |part: fn(&(f64, f64)) -> f64| sizes.iter().map(part).sum::<f64>() / count as f64;
    println!(
        "| {name}{} | {count} | {:.1} | {:.1} | {:.2} | {:.1} | {:.1} | {:.1} | {:.1} |",
        if precompiled { ", bytecode" } else { "" },
        median(&|start| start.ready.as_secs_f64() * 1e3),
        median(&|start| start.compile_us as f64 / 1e3),
        median(&|start| start.instantiate_us as f64 / 1e3),
        median(&|start| start.total.as_secs_f64() * 1e3),
        all.as_secs_f64() * 1e3,
        mean(|size| size.0),
        mean(|size| size.1),
    );
    Ok(())
}

/// The app's side without a process between it and the extension.
struct Local(Desk);

impl Outside for Local {
    fn ask(&mut self, request: Request) -> wasmtime::Result<Answer> {
        self.0.answer(&request).ok_or_else(|| wasmtime::Error::msg("no answer"))
    }
    fn log(&mut self, _: String) {}
    fn stop(&mut self, _: u32) -> wasmtime::Result<()> {
        Ok(())
    }
}

fn local(code: &[u8], settings: Settings, world: World) -> wasmtime::Result<Loaded<Local>> {
    Loaded::new(code, settings, Local(Desk::new(world)))
}

/// Compiles one component once with one set of settings.
pub fn compile(name: &str, variant: &str) -> Result<()> {
    let code = component(name)?;
    let normal = settings_for(name);
    let settings = match variant {
        "speed" => normal,
        "speed-single" => Settings { single_pass: true, ..normal },
        "none" => Settings { optimise: false, ..normal },
        "none-single" => Settings { optimise: false, single_pass: true, ..normal },
        "no-fuel" => Settings { fuel: false, ..normal },
        "no-limits" => Settings { fuel: false, epoch: false, ..normal },
        "bytecode" => Settings { precompiled: true, ..normal },
        _ => return Err("unknown variant".into()),
    };
    let code = if settings.precompiled { bytecode(&code, &normal)? } else { code };
    let loaded = local(&code, settings, World::default())?;
    let (working, private) = memory(std::process::id());
    let parallel = if cfg!(feature = "parallel") { ", parallel" } else { "" };
    println!(
        "| {name} | {variant}{parallel} | {:.1} | {:.1} | {:.2} | {:.1} | {working:.0} | {private:.0} |",
        loaded.check_us as f64 / 1e3,
        loaded.compile_us as f64 / 1e3,
        loaded.instantiate_us as f64 / 1e3,
        loaded.bytecode as f64 / 1_048_576.0,
    );
    Ok(())
}

pub fn bytecode(code: &[u8], settings: &Settings) -> Result<Vec<u8>> {
    Ok(sandbox::engine(settings)?.precompile_component(code)?)
}

/// Monty's component holds vector instructions, so it needs them switched on.
pub fn settings_for(name: &str) -> Settings {
    Settings { simd: name == "monty.wasm", ..Settings::default() }
}
/// The check rule of the test extension as native code.
fn native_check(pieces: &[Piece]) -> Vec<Finding> {
    let finding = |piece, severity, code: &str| Finding { piece, severity, code: code.to_owned(), position_mm: 0.0 };
    let mut findings = Vec::new();
    for piece in pieces {
        match piece.kind {
            PieceKind::Curve if piece.radius_mm < 425.0 => {
                findings.push(finding(piece.id, Severity::Warning, "radius-too-small"));
            }
            PieceKind::Crossing => findings.push(finding(piece.id, Severity::Hint, "crossing")),
            _ => {}
        }
    }
    for pair in pieces.windows(2) {
        let heading = pair[0].heading_deg.to_radians();
        let (length, direction) = if pair[0].kind == PieceKind::Curve {
            let turn = pair[0].angle_deg.to_radians();
            (2.0 * pair[0].radius_mm * (turn / 2.0).sin(), heading + turn / 2.0)
        } else {
            (pair[0].length_mm, heading)
        };
        let gap = (pair[0].x_mm + length * direction.cos() - pair[1].x_mm)
            .hypot(pair[0].y_mm + length * direction.sin() - pair[1].y_mm);
        if gap > 1.0 {
            findings.push(finding(pair[1].id, Severity::Error, "gap"));
        }
    }
    findings
}

pub fn calls() -> Result<()> {
    let code = component("ext-1_1.wasm")?;
    let world = |pieces| World { pieces: std::sync::Arc::new(layout(pieces)), ..World::default() };
    let simulate = |count| Call::Simulate { dt_ms: 20.0, vehicles: trains(count) };
    let nothing = || Call::Misbehave { kind: "nothing".into(), amount: 1 };
    let query = || Call::Misbehave { kind: "query".into(), amount: 17 };
    let work = || Call::Misbehave { kind: "work".into(), amount: 10_000_000 };
    let rows: Vec<(&str, u32, usize, Call)> = vec![
        ("empty call", 0, 3_000, nothing()),
        ("empty call with one question to the app", 100, 3_000, query()),
        ("rule action", 0, 3_000, Call::OnOccupancy { section: 7, occupied: true }),
        ("simulation step, 1 vehicle", 0, 3_000, simulate(1)),
        ("simulation step, 50 vehicles", 0, 3_000, simulate(50)),
        ("check, 5,000 pieces in the call", 0, 30, Call::CheckLayout(layout(5_000))),
        ("check, 20,000 pieces in the call", 0, 10, Call::CheckLayout(layout(20_000))),
        ("check, 5,000 pieces asked in pages of 100", 5_000, 30, Call::CheckByQuery { total: 5_000, page: 100 }),
        ("check, 5,000 pieces asked in pages of 1,000", 5_000, 30, Call::CheckByQuery { total: 5_000, page: 1_000 }),
        ("check, 5,000 pieces asked one by one", 5_000, 5, Call::CheckByQuery { total: 5_000, page: 1 }),
        ("loop of 10,000,000 rounds", 0, 3, work()),
    ];
    println!("| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for (label, pieces, rounds, call) in rows {
        let (mut extension, _) = app::start(&code, Settings::default(), world(pieces))
            .map_err(|failure| format!("{failure:?}"))?;
        let mut direct = local(&code, Settings::default(), world(pieces))?;
        let (mut times, mut inside, mut same) = (Vec::new(), Vec::new(), Vec::new());
        let mut fuel = 0;
        for _ in 0..rounds {
            let copy = call.clone();
            let start = Instant::now();
            let returned = extension.call(copy, Budget::LARGE).map_err(|failure| format!("{failure:?}"))?;
            times.push(nanos(start.elapsed()));
            inside.push(returned.guest_ns);
            fuel = returned.fuel_used;
            let copy = call.clone();
            let start = Instant::now();
            let (result, _) = direct.call(copy, Budget::LARGE);
            same.push(nanos(start.elapsed()));
            assert_eq!(result?, returned.outcome);
        }
        println!(
            "| {label} | {rounds} | {} | {} | {:.1} | {fuel} |",
            summary(times),
            summary(same),
            summary(inside).median
        );
    }
    for count in [5_000, 20_000] {
        let pieces = layout(count);
        let mut times = Vec::new();
        for _ in 0..50 {
            let start = Instant::now();
            std::hint::black_box(native_check(&pieces));
            times.push(nanos(start.elapsed()));
        }
        println!("| native check, {count} pieces, us: {} |", summary(times));
    }
    Ok(())
}

/// Writes the bytecode of a component, to compare what separate runs produce.
pub fn write_bytecode(name: &str, file: &str) -> Result<()> {
    let code = bytecode(&component(name)?, &settings_for(name))?;
    println!("{} bytes", code.len());
    Ok(std::fs::write(file, code)?)
}
