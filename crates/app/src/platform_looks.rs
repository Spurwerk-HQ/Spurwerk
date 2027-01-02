// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Following the platform's look on a thread of its own, so that the window never waits for it.

use std::io;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use spwk_ports_platform::api::LookAsker;
use spwk_ports_platform::api::LookAsks;
use spwk_ports_platform::api::LookSource;
use spwk_ports_platform::api::PlatformLook;
use spwk_ui::api::PlatformLooks;

/// How long the start waits for the platform, so that the window opens with its final look.
const PATIENCE: Duration = Duration::from_millis(500);

type Notify = Box<dyn Fn() + Send + Sync>;

/// What the thread has reported so far.
#[derive(Debug)]
pub(crate) struct LookFollower {
    asker: LookAsker,
    reports: Receiver<PlatformLook>,
    latest: Option<PlatformLook>,
    notify: Notifier,
}

/// What the thread calls after a report, once the window is there.
#[derive(Clone, Default)]
struct Notifier(Arc<OnceLock<Notify>>);

impl std::fmt::Debug for Notifier {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let is_set = self.0.get().is_some();
        formatter.debug_tuple("Notifier").field(&is_set).finish()
    }
}

impl LookFollower {
    /// Follows `source` until the program ends, on a thread that nothing waits for because the
    /// platform may take its time.
    pub(crate) fn start(source: &'static dyn LookSource) -> io::Result<Self> {
        let asks = LookAsks::new();
        let asker = asks.asker();
        let (sender, reports) = mpsc::channel();
        let notify = Notifier::default();
        let notifier = notify.clone();
        thread::Builder::new()
            .name("platform look".to_owned())
            .spawn(move || follow(source, &asks, &sender, &notifier))?;
        Ok(Self {
            asker,
            reports,
            latest: None,
            notify,
        })
    }

    /// Waits a moment for the first report.
    pub(crate) fn wait_for_first(&mut self) {
        self.latest = self.reports.recv_timeout(PATIENCE).ok();
    }
}

impl PlatformLooks for LookFollower {
    fn on_change(&mut self, notify: Notify) {
        // The window asks once; a second one would find the first in its place.
        let _set = self.notify.0.set(notify);
    }

    fn latest(&mut self) -> Option<PlatformLook> {
        self.latest = self.reports.try_iter().last().or(self.latest);
        self.latest
    }

    fn for_each_report(&mut self, visit: &mut dyn FnMut(PlatformLook)) {
        for report in self.reports.try_iter() {
            self.latest = Some(report);
            visit(report);
        }
    }

    fn ask(&mut self) {
        self.asker.ask();
    }
}

/// Sends every look that differs from the one before.
fn follow(
    source: &dyn LookSource,
    asks: &LookAsks,
    reports: &Sender<PlatformLook>,
    notify: &Notifier,
) {
    let mut last = None;
    source.follow(asks, &mut |look| {
        if last.replace(look) == Some(look) {
            return ControlFlow::Continue(());
        }
        if reports.send(look).is_err() {
            return ControlFlow::Break(());
        }
        if let Some(notify) = notify.0.get() {
            notify();
        }
        ControlFlow::Continue(())
    });
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering;

    use spwk_ports_platform::api::ColourScheme;
    use spwk_ports_platform::api::InputCapabilities;
    use spwk_ports_platform::api::PlatformScheme;

    use super::*;

    #[derive(Debug)]
    struct Pointers;

    impl LookSource for Pointers {
        fn follow(
            &self,
            _asks: &LookAsks,
            report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>,
        ) {
            for input in [
                InputCapabilities::Precise,
                InputCapabilities::Precise,
                InputCapabilities::Hybrid,
                InputCapabilities::Touch,
                InputCapabilities::Unknown,
                InputCapabilities::Precise,
            ] {
                if report(PlatformLook {
                    input,
                    ..PlatformLook::default()
                })
                .is_break()
                {
                    return;
                }
            }
        }
    }

    #[test]
    fn touch_confirmation_and_removal_between_frames_both_reach_the_window() {
        let (sender, reports) = mpsc::channel();
        let mut follower = LookFollower {
            asker: LookAsks::new().asker(),
            reports,
            latest: None,
            notify: Notifier::default(),
        };
        let report = |input| PlatformLook {
            input,
            ..PlatformLook::default()
        };
        let precise = report(InputCapabilities::Precise);
        let hybrid = report(InputCapabilities::Hybrid);
        sender.send(precise).unwrap();
        assert_eq!(follower.latest(), Some(precise));
        sender.send(hybrid).unwrap();
        sender.send(precise).unwrap();
        let mut received = Vec::new();
        follower.for_each_report(&mut |look| received.push(look));
        assert_eq!(received, [hybrid, precise]);
        assert_eq!(follower.latest(), Some(precise));
    }

    #[test]
    fn pointer_changes_reach_the_window_even_when_colours_are_unchanged() {
        let (sender, reports) = mpsc::channel();
        follow(&Pointers, &LookAsks::new(), &sender, &Notifier::default());
        let changes: Vec<_> = reports.try_iter().map(|look| look.input).collect();
        assert_eq!(
            changes,
            [
                InputCapabilities::Precise,
                InputCapabilities::Hybrid,
                InputCapabilities::Touch,
                InputCapabilities::Unknown,
                InputCapabilities::Precise,
            ]
        );
    }

    /// Reports dark until the first ask and light from then on.
    #[derive(Debug)]
    struct Evening;

    impl LookSource for Evening {
        fn follow(&self, asks: &LookAsks, report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>) {
            let look = |scheme| PlatformLook {
                scheme: PlatformScheme::Prefers(scheme),
                ..PlatformLook::default()
            };
            let _flow = report(look(ColourScheme::Dark));
            let _flow = report(look(ColourScheme::Dark));
            asks.wait(Duration::from_secs(60));
            let _flow = report(look(ColourScheme::Light));
        }
    }

    #[test]
    fn the_window_learns_of_each_change_once() {
        static WAS_NOTIFIED: AtomicBool = AtomicBool::new(false);
        let mut follower = LookFollower::start(&Evening).unwrap();
        follower.wait_for_first();
        let scheme = |look: Option<PlatformLook>| look.and_then(|look| look.scheme.preferred());
        assert_eq!(scheme(follower.latest()), Some(ColourScheme::Dark));

        follower.on_change(Box::new(|| WAS_NOTIFIED.store(true, Ordering::SeqCst)));
        follower.ask();
        let next = follower.reports.recv_timeout(Duration::from_secs(60));
        assert_eq!(scheme(next.ok()), Some(ColourScheme::Light));
        // The thread ends after its last report and closes the channel.
        assert!(follower.reports.recv().is_err());
        assert!(WAS_NOTIFIED.load(Ordering::SeqCst));
    }
}
