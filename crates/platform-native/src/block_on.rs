// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Waiting for a future on a thread that has nothing else to do.

use std::pin::pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::task::Wake;
use std::task::Waker;
use std::thread;
use std::thread::Thread;

/// Wakes the thread that waits.
struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs `future` to its end on this thread.
pub(crate) fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        thread::park();
    }
}

#[cfg(test)]
mod tests {
    use std::future::poll_fn;
    use std::sync::mpsc;
    use std::sync::mpsc::TryRecvError;

    use super::*;

    #[test]
    fn waits_until_another_thread_wakes_it() {
        let (done, result) = mpsc::channel();
        let mut done = Some(done);
        let answer = poll_fn(|context| {
            if let Some(done) = done.take() {
                let waker = context.waker().clone();
                thread::spawn(move || {
                    done.send(42).unwrap();
                    waker.wake();
                });
            }
            match result.try_recv() {
                Ok(value) => Poll::Ready(value),
                Err(TryRecvError::Empty) => Poll::Pending,
                Err(TryRecvError::Disconnected) => panic!("the other thread is gone"),
            }
        });
        assert_eq!(block_on(answer), 42);
    }
}
