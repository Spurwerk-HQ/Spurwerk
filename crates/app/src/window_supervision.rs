// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The signs of life of the windows and what makes them possible (ADR-0011 rule 7).

use std::io;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::Scope;
use std::time::Duration;

use spwk_shared_kernel::api::Clock;
use spwk_ui::api::Supervision;
use spwk_ui::api::WindowWaker;

use crate::stop_path::Heart;

/// How often the pulse wakes the windows. While the user moves or resizes a window, Windows runs
/// an event loop of its own that lets no timer of the program through, only messages.
const PULSE_PAUSE: Duration = Duration::from_millis(500);

/// The windows' end; the pulse ends once it is dropped.
#[derive(Debug)]
pub(crate) struct WindowSupervision<C> {
    heart: Heart<C>,
    windows: Sender<WindowWaker>,
}

impl<C> WindowSupervision<C> {
    /// Watches the windows of an operation, which needs a pulse only while something can run.
    pub(crate) fn start<'scope>(
        scope: &'scope Scope<'scope, '_>,
        heart: Heart<C>,
        stations: Stations,
    ) -> io::Result<Self> {
        let (windows, opened) = mpsc::channel();
        if stations == Stations::Connected {
            thread::Builder::new()
                .name("window-pulse".to_owned())
                .spawn_scoped(scope, move || pulse(&opened, WindowWaker::wake))?;
        }
        Ok(Self { heart, windows })
    }
}

/// Whether a command station is connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stations {
    None,
    Connected,
}

impl<C: Clock> Supervision for WindowSupervision<C> {
    fn beat(&self) {
        self.heart.beat();
    }

    fn keep_awake(&self, windows: WindowWaker) {
        // Without a command station there is no pulse.
        let _received = self.windows.send(windows);
    }
}

/// Calls `wake` with the windows until they are gone.
fn pulse<T>(opened: &Receiver<T>, wake: impl Fn(&T)) {
    let Ok(windows) = opened.recv() else {
        return;
    };
    while let Err(RecvTimeoutError::Timeout) = opened.recv_timeout(PULSE_PAUSE) {
        wake(&windows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_are_woken_until_they_are_gone() {
        let (windows, opened) = mpsc::channel();
        let (woken, wakes) = mpsc::channel();
        thread::scope(|scope| {
            scope.spawn(move || pulse(&opened, |number| woken.send(*number).unwrap()));
            windows.send(7).unwrap();
            for _ in 0..2 {
                assert_eq!(wakes.recv_timeout(10 * PULSE_PAUSE), Ok(7));
            }
            drop(windows);
        });
    }

    #[test]
    fn a_window_that_never_opened_ends_the_pulse() {
        let (windows, opened) = mpsc::channel::<()>();
        drop(windows);
        pulse(&opened, |()| panic!("nothing is open"));
    }
}
