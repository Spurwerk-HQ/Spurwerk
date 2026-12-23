// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The extension's process: it reads calls and answers, runs the extension and sends stop requests
//! on a channel of their own.

use std::fs::File;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use crate::link::{self, Link, Reader, Writer};
use crate::sandbox::{Loaded, Outside};
use crate::wire::{self, Answer, FromProcess, Request, ToProcess};

/// Stack of the thread that compiles and runs the extension.
const GUEST_STACK: usize = 16 << 20;
/// Messages that wait for the app; a log line beyond them is dropped.
const QUEUE: usize = 256;

#[cfg(windows)]
fn raw(stream: impl std::os::windows::io::AsHandle) -> io::Result<File> {
    Ok(File::from(stream.as_handle().try_clone_to_owned()?))
}

#[cfg(unix)]
fn raw(stream: impl std::os::fd::AsFd) -> io::Result<File> {
    Ok(File::from(stream.as_fd().try_clone_to_owned()?))
}

/// How messages reach the app.
#[derive(Clone)]
enum Output {
    /// Through a bounded queue and a thread of its own.
    Queue(SyncSender<FromProcess>),
    /// Straight from the guest's thread, which then blocks when the app does not read.
    Direct(Arc<Mutex<Writer>>),
}

impl Output {
    fn send(&mut self, message: FromProcess) -> io::Result<()> {
        match self {
            Self::Queue(queue) => queue.send(message).map_err(io::Error::other),
            Self::Direct(to) => wire::send(&mut *to.lock().unwrap_or_else(PoisonError::into_inner), &message),
        }
    }
}

struct App {
    output: Output,
    answers: Receiver<Answer>,
    stop: Writer,
}

impl Outside for App {
    fn ask(&mut self, request: Request) -> wasmtime::Result<Answer> {
        self.output.send(FromProcess::Request(request))?;
        Ok(self.answers.recv()?)
    }

    fn log(&mut self, text: String) {
        match &mut self.output {
            Output::Queue(queue) => {
                let _dropped = queue.try_send(FromProcess::Log(text));
            }
            direct @ Output::Direct(_) => {
                let _closed = direct.send(FromProcess::Log(text));
            }
        }
    }

    fn stop(&mut self, vehicle: u32) -> wasmtime::Result<()> {
        self.stop.write_all(&wire::stop_frame(vehicle))?;
        Ok(())
    }
}

fn guest(
    calls: &Receiver<ToProcess>,
    answers: Receiver<Answer>,
    mut output: Output,
    stop: Writer,
) -> io::Result<()> {
    output.send(FromProcess::Ready)?;
    let Ok(ToProcess::Load { code, settings }) = calls.recv() else { return Ok(()) };
    let app = App { output: output.clone(), answers, stop };
    let loaded = Loaded::new(&code, settings, app);
    drop(code);
    let mut extension = match loaded {
        Ok(extension) => extension,
        Err(error) => return output.send(FromProcess::Refused(format!("{error:#}"))),
    };
    output.send(FromProcess::Loaded {
        compile_us: extension.compile_us,
        instantiate_us: extension.instantiate_us,
        interface: extension.name.to_owned(),
    })?;
    while let Ok(ToProcess::Call { call, budget }) = calls.recv() {
        let start = Instant::now();
        let (result, fuel_used) = extension.call(call, budget);
        let guest_ns = u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
        match result {
            Ok(outcome) => output.send(FromProcess::Returned { outcome, fuel_used, guest_ns })?,
            Err(error) => {
                let reason = error
                    .downcast_ref::<wasmtime::Trap>()
                    .map_or_else(|| error.root_cause().to_string(), ToString::to_string);
                output.send(FromProcess::Failed(reason))?;
            }
        }
    }
    Ok(())
}

/// Runs until the app closes the connection.
pub fn run(link: Link) -> io::Result<()> {
    // Standard error may belong to stop requests alone.
    std::panic::set_hook(Box::new(|_| {}));
    let (mut input, mut to_app, stop): (Reader, Writer, Writer) = if link == Link::Socket {
        link::join()?
    } else {
        (Box::new(raw(io::stdin())?), Box::new(raw(io::stdout())?), Box::new(raw(io::stderr())?))
    };
    let output = if link == Link::PipesDirect {
        Output::Direct(Arc::new(Mutex::new(to_app)))
    } else {
        let (queue, waiting) = mpsc::sync_channel(QUEUE);
        thread::spawn(move || {
            for message in waiting {
                if wire::send(&mut to_app, &message).is_err() {
                    std::process::exit(0);
                }
            }
        });
        Output::Queue(queue)
    };
    let (calls, waiting_calls) = mpsc::channel();
    let (answers, waiting_answers) = mpsc::channel();
    thread::Builder::new().stack_size(GUEST_STACK).spawn(move || {
        if guest(&waiting_calls, waiting_answers, output, stop).is_err() {
            std::process::exit(1);
        }
    })?;
    loop {
        match wire::receive(&mut input) {
            Ok(ToProcess::Answer(answer)) => drop(answers.send(answer)),
            Ok(message) => drop(calls.send(message)),
            Err(_closed) => std::process::exit(0),
        }
    }
}

/// Returns every message to the sender; measures the transport alone.
pub fn echo(mut input: impl io::Read, mut output: impl Write) -> io::Result<()> {
    loop {
        let Ok(message) = wire::receive::<Vec<u8>>(&mut input) else { return Ok(()) };
        wire::send(&mut output, &message)?;
    }
}

pub fn echo_pipes() -> io::Result<()> {
    echo(raw(io::stdin())?, raw(io::stdout())?)
}
