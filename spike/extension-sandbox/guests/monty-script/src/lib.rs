// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Runs a script with Monty and answers its calls through the imports of the script world.

wit_bindgen::generate!({ path: "../../wit/script", world: "script" });

use monty::{FunctionCall, MontyRun, RunProgress};
use monty_types::{
    CallArgs, CompileOptions, DateTimeSource, ExcType, ExtFunctionResult, MontyException,
    MontyObject, MontyUuid, OsFunctionCall, OsPolicy, PrintWriter, RandomSeed, RandomStart,
    ResourceLimits, ResourceTracker, SleepMode, memory_limit_with_headroom,
};
use spwk::script::app;

#[global_allocator]
static ALLOC: monty_alloc::LimitedAllocator = monty_alloc::LimitedAllocator;

struct Interpreter;

const MODULE: &str = "spwk";
const FUNCTIONS: [&str; 6] = ["drive", "stop", "is_free", "wait_free", "wait_ms", "now_ms"];

fn failure(error: &MontyException) -> Failure {
    Failure {
        line: error.traceback().last().map_or(0, |frame| frame.start.line),
        kind: format!("{:?}", error.exc_type()),
        message: error.summary(),
    }
}

fn number(args: &CallArgs, index: usize) -> Result<u32, MontyException> {
    args.arg(index)
        .and_then(|value| value.as_int())
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| MontyException::new(ExcType::TypeError, Some(format!("argument {index} is no whole number"))))
}

fn answer(call: &FunctionCall) -> Result<MontyObject, MontyException> {
    let args = &call.args;
    match call.function_name.as_str() {
        "drive" => {
            let step = u8::try_from(number(args, 1)?)
                .map_err(|_| MontyException::new(ExcType::ValueError, Some("speed step above 255".to_owned())))?;
            app::drive(number(args, 0)?, step)
                .map(|()| MontyObject::none())
                .map_err(|refusal| MontyException::new(ExcType::RuntimeError, Some(refusal)))
        }
        "stop" => {
            app::stop(number(args, 0)?);
            Ok(MontyObject::none())
        }
        "is_free" => Ok(MontyObject::bool(app::is_free(number(args, 0)?))),
        "wait_free" => {
            app::wait_free(number(args, 0)?);
            Ok(MontyObject::none())
        }
        "wait_ms" => {
            app::wait_ms(number(args, 0)?);
            Ok(MontyObject::none())
        }
        "now_ms" => Ok(MontyObject::int(app::now_ms().cast_signed())),
        other => Err(MontyException::new(ExcType::NameError, Some(other.to_owned()))),
    }
}

fn os_answer(call: OsFunctionCall) -> ExtFunctionResult {
    match call {
        OsFunctionCall::Import(import) if import.module == MODULE => {
            let attributes = FUNCTIONS
                .map(|name| (MontyObject::string(name), MontyObject::function(name, None)));
            ExtFunctionResult::Return(MontyObject::module(MODULE, MontyUuid::from_u128(1), attributes))
        }
        OsFunctionCall::Time(_) => {
            ExtFunctionResult::Return(MontyObject::float(app::now_ms() as f64 / 1000.0))
        }
        OsFunctionCall::Sleep(duration) | OsFunctionCall::AsyncSleep(duration) => {
            app::wait_ms(u32::try_from(duration.as_millis()).unwrap_or(u32::MAX));
            ExtFunctionResult::Return(MontyObject::none())
        }
        other => other.no_handler_result(),
    }
}

fn execute(source: String, seed: u64, memory_limit: u32) -> Result<(), MontyException> {
    let limit = memory_limit as usize;
    // Without this budget `max_memory` has no effect.
    monty_alloc::set_hard_limit(memory_limit_with_headroom(Some(limit), false))
        .map_err(MontyException::runtime_error)?;
    let policy = OsPolicy {
        datetime: DateTimeSource::CallHost,
        sleep: SleepMode::CallHost,
        random_start: RandomStart::Seed(RandomSeed::Int(seed.into())),
        ..OsPolicy::default()
    };
    let limits = ResourceLimits::default().max_memory(limit).max_suspensions(usize::MAX);
    let mut printed = String::new();
    let mut progress = MontyRun::new(source, "script.py", Vec::new(), CompileOptions::default())?
        .with_os_policy(policy)
        .start(Vec::new(), ResourceTracker::new(limits), PrintWriter::collect_string(&mut printed));
    loop {
        if !printed.is_empty() {
            app::print(&printed);
            printed.clear();
        }
        let print = PrintWriter::collect_string(&mut printed);
        progress = match progress? {
            RunProgress::Complete(_) => return Ok(()),
            RunProgress::FunctionCall(call) => {
                let result = answer(&call).map_or_else(ExtFunctionResult::Error, ExtFunctionResult::Return);
                call.resume(result, print)
            }
            RunProgress::OsCall(call) => call.resume_with(print, os_answer),
            RunProgress::NameLookup(lookup) => lookup.resume(None::<MontyObject>, print),
            RunProgress::ResolveFutures(_) => {
                return Err(MontyException::runtime_error("a future without an answer"));
            }
        };
    }
}

impl Guest for Interpreter {
    fn run(source: String, seed: u64, memory_limit: u32) -> Result<(), Failure> {
        execute(source, seed, memory_limit).map_err(|error| failure(&error))
    }
}

export!(Interpreter);
