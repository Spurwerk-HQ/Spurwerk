// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The signals with which Unix systems end a program.

use std::future::poll_fn;
use std::io;
use std::process;
use std::task::Poll;
use std::thread;

use tokio::runtime::Builder;
use tokio::signal::unix::Signal;
use tokio::signal::unix::SignalKind;
use tokio::signal::unix::signal;

/// What a shell adds to the number of the signal that ended a program.
const SIGNAL_CODE: i32 = 128;

/// Calls `on_end` on the first signal and then ends the program.
///
/// The signals no longer end the program by themselves from here on.
pub(super) fn watch(on_end: impl FnOnce() + Send + 'static) -> io::Result<()> {
    let runtime = Builder::new_current_thread().enable_io().build()?;
    let mut signals = {
        let _entered = runtime.enter();
        let kinds = [
            SignalKind::terminate(),
            SignalKind::hangup(),
            SignalKind::interrupt(),
        ];
        let listen = |kind| Ok((kind, signal(kind)?));
        kinds
            .into_iter()
            .map(listen)
            .collect::<io::Result<Vec<_>>>()?
    };
    thread::Builder::new()
        .name("system-end".to_owned())
        .spawn(move || {
            let kind = runtime.block_on(first(&mut signals));
            on_end();
            end(kind);
        })?;
    Ok(())
}

/// Waits for the first of `signals`.
async fn first(signals: &mut [(SignalKind, Signal)]) -> SignalKind {
    poll_fn(|context| {
        for (kind, signal) in &mut *signals {
            if signal.poll_recv(context).is_ready() {
                return Poll::Ready(*kind);
            }
        }
        Poll::Pending
    })
    .await
}

#[expect(clippy::exit, reason = "the system has asked the program to end")]
fn end(kind: SignalKind) -> ! {
    process::exit(SIGNAL_CODE + kind.as_raw_value())
}
