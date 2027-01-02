// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Runs a parser with the least stack that the program gives it.

use std::panic;
use std::thread;
use std::thread::Builder;

/// The stack of the main thread on Windows in bytes.
const STACK_BYTES: usize = 1024 * 1024;

/// Runs `parse` in a thread whose stack has the size of the smallest main thread.
pub fn run(parse: impl FnOnce() + Send) {
    thread::scope(|scope| {
        let thread = Builder::new().stack_size(STACK_BYTES);
        let thread = thread.spawn_scoped(scope, parse);
        if let Err(panic) = thread.expect("a thread starts").join() {
            panic::resume_unwind(panic);
        }
    });
}
