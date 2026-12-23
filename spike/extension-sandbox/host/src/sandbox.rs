// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The engine: its settings, the import check, and one loaded extension with its limits.

use std::time::{Duration, Instant};

use wasmparser::component_types::ComponentEntityType;
use wasmparser::{Parser, Payload, Validator, WasmFeatures};
use wasmtime::component::{Component, HasSelf, Linker};
use wasmtime::{Config, Engine, OptLevel, RegallocAlgorithm, Store, StoreLimits, StoreLimitsBuilder};

use crate::bindings::{script, v1_0, v1_1};
use crate::model;
use crate::ticker::Ticker;
use crate::wire::{Answer, Budget, Call, Outcome, Request, ScriptFailure, Settings};

/// Bytes a guest may hand over in one host call.
const HOSTCALL_FUEL: usize = 16 << 20;
/// Bytes of guard after each memory, kept although Pulley checks every access.
const GUARD: u64 = 32 << 20;

/// The way out of the sandbox.
pub trait Outside: 'static {
    /// Asks the app and waits for its answer.
    fn ask(&mut self, request: Request) -> wasmtime::Result<Answer>;
    /// Hands over a log line without waiting.
    fn log(&mut self, text: String);
    /// Sends a stop request on its own channel.
    fn stop(&mut self, vehicle: u32) -> wasmtime::Result<()>;
}

struct State<O> {
    outside: O,
    limits: StoreLimits,
    ticker: Ticker,
}

impl<O: Outside> State<O> {
    /// Waiting for the app does not count against the deadline.
    fn ask(&mut self, request: Request) -> wasmtime::Result<Answer> {
        self.ticker.pause();
        let answer = self.outside.ask(request);
        self.ticker.resume();
        answer
    }
}

fn unexpected<T>() -> wasmtime::Result<T> {
    Err(wasmtime::Error::msg("the app sent an answer of another kind"))
}

macro_rules! implement_app {
    ($version:ident) => {
        impl<O: Outside> $version::spwk::ext::types::Host for State<O> {}

        impl<O: Outside> $version::spwk::ext::app::Host for State<O> {
            fn log(&mut self, text: String) -> wasmtime::Result<()> {
                self.outside.log(text);
                Ok(())
            }

            fn send_drive(
                &mut self,
                command: $version::Drive,
            ) -> wasmtime::Result<Result<(), $version::spwk::ext::types::Refusal>> {
                match self.ask(Request::Drive(command.into()))? {
                    Answer::Drive(result) => Ok(result.map_err(Into::into)),
                    _ => unexpected(),
                }
            }

            fn stop_vehicle(&mut self, vehicle: u32) -> wasmtime::Result<()> {
                self.outside.stop(vehicle)
            }

            fn find_piece(&mut self, id: u32) -> wasmtime::Result<Option<$version::Piece>> {
                match self.ask(Request::FindPiece(id))? {
                    Answer::Piece(piece) => Ok(piece.map(Into::into)),
                    _ => unexpected(),
                }
            }

            fn list_pieces(&mut self, first: u32, count: u32) -> wasmtime::Result<Vec<$version::Piece>> {
                match self.ask(Request::ListPieces { first, count })? {
                    Answer::Pieces(pieces) => Ok(pieces.into_iter().map(Into::into).collect()),
                    _ => unexpected(),
                }
            }
        }
    };
}

implement_app!(v1_0);
implement_app!(v1_1);

impl<O: Outside> script::spwk::script::app::Host for State<O> {
    fn print(&mut self, text: String) -> wasmtime::Result<()> {
        self.outside.log(text);
        Ok(())
    }

    fn drive(&mut self, vehicle: u32, speed_step: u8) -> wasmtime::Result<Result<(), String>> {
        match self.ask(Request::Drive(model::Drive { vehicle, speed_step }))? {
            Answer::Drive(result) => Ok(result.map_err(|refusal| format!("{refusal:?}"))),
            _ => unexpected(),
        }
    }

    fn stop(&mut self, vehicle: u32) -> wasmtime::Result<()> {
        self.outside.stop(vehicle)
    }

    fn is_free(&mut self, block: u32) -> wasmtime::Result<bool> {
        match self.ask(Request::IsFree(block))? {
            Answer::Flag(free) => Ok(free),
            _ => unexpected(),
        }
    }

    fn wait_free(&mut self, block: u32) -> wasmtime::Result<()> {
        self.ask(Request::WaitFree(block)).map(|_| ())
    }

    fn wait_ms(&mut self, duration: u32) -> wasmtime::Result<()> {
        self.ask(Request::WaitMs(duration)).map(|_| ())
    }

    fn now_ms(&mut self) -> wasmtime::Result<u64> {
        match self.ask(Request::NowMs)? {
            Answer::Millis(millis) => Ok(millis),
            _ => unexpected(),
        }
    }
}

pub fn engine(settings: &Settings) -> wasmtime::Result<Engine> {
    let mut config = Config::new();
    config
        .target("pulley64")?
        .cranelift_opt_level(if settings.optimise { OptLevel::Speed } else { OptLevel::None })
        .cranelift_regalloc_algorithm(if settings.single_pass {
            RegallocAlgorithm::SinglePass
        } else {
            RegallocAlgorithm::Backtracking
        })
        .cranelift_nan_canonicalization(true)
        .consume_fuel(settings.fuel)
        .epoch_interruption(settings.epoch)
        .signals_based_traps(false)
        .memory_guard_size(GUARD)
        .memory_init_cow(false)
        .wasm_gc(false)
        .wasm_memory64(false)
        .wasm_simd(settings.simd)
        .wasm_relaxed_simd(false)
        .wasm_multi_memory(false)
        .wasm_tail_call(false);
    let engine = Engine::new(&config)?;
    assert!(engine.is_pulley());
    Ok(engine)
}

enum Interface<O: 'static> {
    V1_0(v1_0::Extension, Store<State<O>>),
    V1_1(v1_1::Extension, Store<State<O>>),
    Script(script::Script, Store<State<O>>),
}

pub struct Loaded<O: 'static> {
    interface: Interface<O>,
    settings: Settings,
    pub name: &'static str,
    pub check_us: u64,
    pub compile_us: u64,
    pub instantiate_us: u64,
    /// Bytes of the compiled bytecode.
    pub bytecode: usize,
}

/// Names of the imports that carry a function, a module or a component; pure types are left out.
/// Validates the whole component, but compiles nothing.
fn imports_with_functions(code: &[u8]) -> wasmtime::Result<Vec<String>> {
    let types = Validator::new_with_features(WasmFeatures::default()).validate_all(code)?;
    let types = types.as_ref();
    let mut names = Vec::new();
    let mut depth = 0_u32;
    for payload in Parser::new(0).parse_all(code) {
        match payload? {
            Payload::ModuleSection { .. } | Payload::ComponentSection { .. } => depth += 1,
            Payload::End(_) => depth = depth.saturating_sub(1),
            Payload::ComponentImportSection(section) if depth == 0 => {
                for import in section {
                    let name = import?.name.name;
                    let only_types = match types.component_item_for_import(name).map(|item| item.ty) {
                        Some(ComponentEntityType::Type { .. }) => true,
                        Some(ComponentEntityType::Instance(id)) => types[id]
                            .exports
                            .values()
                            .all(|item| matches!(item.ty, ComponentEntityType::Type { .. })),
                        _ => false,
                    };
                    if !only_types {
                        names.push(name.to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    Ok(names)
}
const APP_1_0: &str = "spwk:ext/app@1.0.0";
const APP_1_1: &str = "spwk:ext/app@1.1.0";
const APP_SCRIPT: &str = "spwk:script/app@1.0.0";

#[cfg(feature = "precompiled")]
fn load_bytecode(engine: &Engine, code: &[u8]) -> wasmtime::Result<Component> {
    // SAFETY: the scenario passes only bytes that `precompile` of the same engine wrote.
    #[expect(unsafe_code, reason = "measures what loading compiled bytecode would save")]
    unsafe {
        Component::deserialize(engine, code)
    }
}

#[cfg(not(feature = "precompiled"))]
fn load_bytecode(_: &Engine, _: &[u8]) -> wasmtime::Result<Component> {
    Err(wasmtime::Error::msg("built without the feature `precompiled`"))
}

fn micros(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_micros()).unwrap_or(u64::MAX)
}

impl<O: Outside> Loaded<O> {
    /// Compiles the code, checks its imports and instantiates it.
    pub fn new(code: &[u8], settings: Settings, outside: O) -> wasmtime::Result<Self> {
        let engine = engine(&settings)?;
        let start = Instant::now();
        let mut version = APP_1_0.to_owned();
        if !settings.precompiled {
            let imports = imports_with_functions(code)?;
            let known = [APP_1_0, APP_1_1, APP_SCRIPT];
            if let Some(foreign) = imports.iter().find(|name| !known.contains(&name.as_str())) {
                return Err(wasmtime::Error::msg(format!("refused: the extension imports `{foreign}`")));
            }
            version = imports.into_iter().next().unwrap_or(version);
        }
        let check_us = micros(start);
        let start = Instant::now();
        let component =
            if settings.precompiled { load_bytecode(&engine, code)? } else { Component::new(&engine, code)? };
        let compile_us = micros(start);
        if settings.precompiled {
            let ours = |name: &str| component.component_type().imports(&engine).any(|(import, _)| import == name);
            version = [APP_1_1, APP_SCRIPT].into_iter().find(|name| ours(name)).unwrap_or(APP_1_0).to_owned();
        }
        let limits = StoreLimitsBuilder::new()
            .memory_size(settings.max_memory)
            .table_elements(100_000)
            .instances(100)
            .tables(20)
            .memories(4)
            .build();
        let state = State { outside, limits, ticker: Ticker::new(engine.clone()) };
        let mut store = Store::new(&engine, state);
        store.limiter(|state| &mut state.limits);
        store.set_hostcall_fuel(HOSTCALL_FUEL);
        store.set_max_component_handles(1_000);
        if settings.fuel {
            store.set_fuel(u64::MAX / 2)?;
        }
        if settings.epoch {
            store.epoch_deadline_trap();
            store.set_epoch_deadline(u64::MAX / 2);
        }
        let start = Instant::now();
        let mut linker = Linker::new(&engine);
        let (interface, name) = match version.as_str() {
            APP_1_1 => {
                v1_1::Extension::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;
                (Interface::V1_1(v1_1::Extension::instantiate(&mut store, &component, &linker)?, store), "1.1")
            }
            APP_SCRIPT => {
                script::Script::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;
                (Interface::Script(script::Script::instantiate(&mut store, &component, &linker)?, store), "script")
            }
            _ => {
                v1_0::Extension::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;
                (Interface::V1_0(v1_0::Extension::instantiate(&mut store, &component, &linker)?, store), "1.0")
            }
        };
        let instantiate_us = micros(start);
        let image = component.image_range();
        let bytecode = image.end.addr() - image.start.addr();
        Ok(Self { interface, settings, name, check_us, compile_us, instantiate_us, bytecode })
    }

    /// Runs one call; the second value is the fuel it used.
    pub fn call(&mut self, call: Call, budget: Budget) -> (wasmtime::Result<Outcome>, u64) {
        macro_rules! run {
            ($extension:ident, $store:ident) => {{
                if let Err(error) = arm(self.settings, $store, budget) {
                    return (Err(error), 0);
                }
                let result = match call {
                    Call::CheckLayout(pieces) => {
                        let pieces: Vec<_> = pieces.into_iter().map(Into::into).collect();
                        $extension
                            .call_check_layout(&mut *$store, &pieces)
                            .map(|list| Outcome::Findings(list.into_iter().map(Into::into).collect()))
                    }
                    Call::CheckByQuery { total, page } => $extension
                        .call_check_by_query(&mut *$store, total, page)
                        .map(|list| Outcome::Findings(list.into_iter().map(Into::into).collect())),
                    Call::OnOccupancy { section, occupied } => $extension
                        .call_on_occupancy(&mut *$store, section, occupied)
                        .map(|list| Outcome::Drives(list.into_iter().map(Into::into).collect())),
                    Call::Simulate { dt_ms, vehicles } => {
                        let vehicles: Vec<_> = vehicles.into_iter().map(Into::into).collect();
                        $extension
                            .call_simulate(&mut *$store, dt_ms, &vehicles)
                            .map(|list| Outcome::Vehicles(list.into_iter().map(Into::into).collect()))
                    }
                    Call::Misbehave { kind, amount } => {
                        $extension.call_misbehave(&mut *$store, &kind, amount).map(Outcome::Number)
                    }
                    Call::Script { .. } => Err(wasmtime::Error::msg("this extension runs no scripts")),
                };
                (result, disarm(self.settings, $store, budget))
            }};
        }
        match &mut self.interface {
            Interface::V1_0(extension, store) => run!(extension, store),
            Interface::V1_1(extension, store) => run!(extension, store),
            Interface::Script(script, store) => {
                let Call::Script { source, seed, memory_limit } = call else {
                    return (Err(wasmtime::Error::msg("this component runs only scripts")), 0);
                };
                if let Err(error) = arm(self.settings, store, budget) {
                    return (Err(error), 0);
                }
                let result = script.call_run(&mut *store, &source, seed, memory_limit).map(|result| {
                    Outcome::Script(result.map_err(|failure| ScriptFailure {
                        line: failure.line,
                        kind: failure.kind,
                        message: failure.message,
                    }))
                });
                (result, disarm(self.settings, store, budget))
            }
        }
    }
}

fn arm<O>(settings: Settings, store: &mut Store<State<O>>, budget: Budget) -> wasmtime::Result<()> {
    if settings.fuel {
        store.set_fuel(budget.fuel)?;
    }
    if settings.epoch {
        store.set_epoch_deadline(1);
        store.data().ticker.begin(Duration::from_millis(budget.deadline_ms));
    }
    Ok(())
}

fn disarm<O>(settings: Settings, store: &mut Store<State<O>>, budget: Budget) -> u64 {
    if settings.epoch {
        store.data().ticker.pause();
    }
    if settings.fuel { budget.fuel - store.get_fuel().unwrap_or(0) } else { 0 }
}

