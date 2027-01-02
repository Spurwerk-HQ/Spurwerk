// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The safety controls in every window (design system 16).

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportId;
use spwk_emergency_stop::api::LaneState;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::Stop;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;
use spwk_hal::api::TrackPower;
use spwk_l10n::api::Translator;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
use spwk_runtime::api::Snapshot;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::PowerLabel;
use spwk_ui_kit::api::PowerState;
use spwk_ui_kit::api::SafetyPlaces;
use spwk_ui_kit::api::StatusBar;
use spwk_ui_kit::api::StopBandFocus;
use spwk_ui_kit::api::TrackPowerControl;
use spwk_ui_kit::api::Urgency;

use crate::connection_status;
use crate::file_request::PlatformDialogs;
use crate::operation_desk::OperationBusy;
use crate::operation_desk::OperationDesk;
use crate::stop_desk::StopDesk;
use crate::stop_desk::StopTrigger;
use crate::stop_keys::StopKeys;
use crate::stop_view;

/// How often the windows look for a new state while a command station is connected.
///
/// The runtime never wakes the windows itself, so that it shares no lock with them.
const POLL: Duration = Duration::from_millis(50);

/// Follows the operation and keeps what the safety controls show.
#[derive(Debug)]
pub(crate) struct Safety {
    desk: Box<dyn OperationDesk>,
    stop: Box<dyn StopDesk>,
    trigger: Arc<WindowTrigger>,
    view: SafetyView,
    /// The window whose band takes the focus in the next frame.
    awaited: Option<ViewportId>,
}

/// Triggers the emergency stop and remembers that the windows have not seen it yet.
#[derive(Debug)]
struct WindowTrigger {
    stop: Arc<dyn StopTrigger>,
    is_unseen: AtomicBool,
}

/// What the safety controls show in this frame.
#[derive(Clone, Debug)]
pub(crate) struct SafetyView {
    power: LayoutPower,
    layout: Layout,
    switching: Switching,
    urgency: Urgency,
    stop: LatchState,
    trigger: Arc<WindowTrigger>,
    awaited: Option<ViewportId>,
    stop_change: StopChange,
    /// Whether a trigger of a window has not come back as a stop yet.
    has_waiting_trigger: bool,
    /// The released stop whose warning the user has closed.
    closed_warning: Option<StopNumber>,
}

/// Whether the emergency stop ended since the last frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum StopChange {
    #[default]
    None,
    /// The user has released it, and nothing proves that the track power is off.
    Released,
    /// The user has released it, and every command station says that its track power is off.
    ReleasedWithoutPower,
}

/// What the emergency stop needs before the program may end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StopNeed {
    None,
    /// A layout may run, and nothing has stopped it.
    Trigger,
    /// Some command station has neither confirmed the stop nor counts as lost.
    Await,
}

/// Whether trains can go on without the program.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Layout {
    #[default]
    AtRest,
    MayRunOn,
}

/// Whether the user can switch the track power.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Switching {
    #[default]
    Impossible,
    Possible,
}

/// What the user did with a safety control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SafetyAction {
    /// Wants the track power switched.
    SwitchTrackPower(TrackPower),
    /// Wants the band about the emergency stop, whose release has to come first, in this window.
    GoToStop(ViewportId),
    /// Releases this emergency stop.
    ReleaseStop(StopNumber),
    /// Closes the warning that a command station has not confirmed this released stop.
    CloseWarning(StopNumber),
}

impl StopTrigger for WindowTrigger {
    fn trigger(&self, input: StopInput) {
        self.stop.trigger(input);
        self.is_unseen.store(true, Ordering::SeqCst);
    }
}

impl Safety {
    pub(crate) fn new(
        desk: Box<dyn OperationDesk>,
        stop: Box<dyn StopDesk>,
        trigger: Arc<dyn StopTrigger>,
    ) -> Self {
        let trigger = Arc::new(WindowTrigger {
            stop: trigger,
            is_unseen: AtomicBool::new(false),
        });
        let view = SafetyView {
            power: LayoutPower::default(),
            layout: Layout::default(),
            switching: Switching::default(),
            urgency: Urgency::default(),
            stop: LatchState::default(),
            trigger: Arc::clone(&trigger),
            awaited: None,
            stop_change: StopChange::None,
            has_waiting_trigger: false,
            closed_warning: None,
        };
        Self {
            desk,
            stop,
            trigger,
            view,
            awaited: None,
        }
    }

    /// Stops the layout.
    pub(crate) fn trigger(&self, input: StopInput) {
        self.trigger.trigger(input);
    }

    /// The keys that trigger the emergency stop in every window.
    pub(crate) fn stop_keys(&self) -> StopKeys {
        let trigger = Arc::<WindowTrigger>::clone(&self.trigger);
        StopKeys::new(trigger)
    }

    /// Whether a dialog that keeps the user from the safety controls may open.
    pub(crate) fn platform_dialogs(&mut self) -> PlatformDialogs {
        if self.desk.snapshot().connections.is_empty() {
            PlatformDialogs::Allowed
        } else {
            PlatformDialogs::Barred
        }
    }

    /// The newest state of the layout.
    pub(crate) fn snapshot(&mut self) -> &Snapshot {
        self.desk.snapshot()
    }

    /// Asks the operation for something.
    pub(crate) fn ask(&mut self, request: Request) -> Result<(), OperationBusy> {
        self.desk.ask(request)
    }

    /// Lets the band of the emergency stop take the focus in `window`.
    pub(crate) const fn await_band(&mut self, window: ViewportId) {
        self.awaited = Some(window);
    }

    /// Takes in the newest state and says what the controls show.
    pub(crate) fn follow(&mut self, context: &Context) -> SafetyView {
        self.view.awaited = self.awaited.take();
        let was_stopped = self.view.stop.stop.is_some();
        let stop = self.stop.state();
        if *stop != self.view.stop {
            self.view.stop.clone_from(stop);
        }
        let is_stopped = self.view.stop.stop.is_some();
        if is_stopped {
            self.trigger.is_unseen.store(false, Ordering::SeqCst);
        }
        let is_awaited = self.trigger.is_unseen.load(Ordering::SeqCst);
        let snapshot = self.desk.snapshot();
        let power = snapshot.track_power();
        if power != self.view.power {
            self.view.urgency = urgency(self.view.power, power);
            self.view.power = power;
        }
        self.view.stop_change = if !was_stopped || is_stopped {
            StopChange::None
        } else if self.view.stop.is_confirmed() && power == LayoutPower::Off {
            StopChange::ReleasedWithoutPower
        } else {
            StopChange::Released
        };

        self.view.switching = if snapshot.can_switch_track_power() {
            Switching::Possible
        } else {
            Switching::Impossible
        };
        let is_connected = !snapshot.connections.is_empty();
        self.view.layout = if self.desk.may_run_on() {
            Layout::MayRunOn
        } else {
            Layout::AtRest
        };
        self.view.has_waiting_trigger = is_awaited;
        if is_stopped || is_awaited || is_connected {
            context.request_repaint_after(POLL);
        }
        self.view.clone()
    }

    /// Adds the bar with the state of the connected command stations to the bottom of `ui`.
    pub(crate) fn show_status(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let snapshot = self.desk.snapshot();
        let connections = snapshot.connections.iter();
        let segments: Vec<_> = connections
            .map(|one| connection_status::segment(one, translator))
            .chain(connection_status::missing_stop_key(snapshot, translator))
            .collect();
        if !segments.is_empty() {
            let name = translator.text(MessageId::new("status-bar"));
            StatusBar::new(&name, &segments).show(ui, kit);
        }
    }

    /// Does what the user asked for.
    pub(crate) fn act(&mut self, action: SafetyAction) -> Result<(), OperationBusy> {
        match action {
            SafetyAction::SwitchTrackPower(power) => {
                self.desk.ask(Request::SwitchTrackPower(power))
            }
            // The click of this frame takes the focus, so the band gets it in the next one.
            SafetyAction::GoToStop(window) => {
                self.await_band(window);
                Ok(())
            }
            SafetyAction::ReleaseStop(number) => {
                self.stop.release(number);
                Ok(())
            }
            SafetyAction::CloseWarning(number) => {
                self.view.closed_warning = Some(number);
                Ok(())
            }
        }
    }
}

/// Power that goes off without anyone asking for it is read at once.
const fn urgency(before: LayoutPower, now: LayoutPower) -> Urgency {
    let was_on = matches!(before, LayoutPower::On | LayoutPower::PartlyOn);
    let is_lost = matches!(
        now,
        LayoutPower::Off | LayoutPower::PartlyOn | LayoutPower::Unknown
    );
    if was_on && is_lost {
        Urgency::Assertive
    } else {
        Urgency::Polite
    }
}

impl SafetyView {
    pub(crate) const fn stop_change(&self) -> StopChange {
        self.stop_change
    }

    /// What has to happen before the program may end (ADR-0011 rule 11).
    pub(crate) fn need_before_quitting(&self) -> StopNeed {
        let is_settled = |lane: &LaneState| lane.progress.is_settled();
        let is_stopped = self.is_stopped();
        if self.has_waiting_trigger || is_stopped && !self.stop.lanes.iter().all(is_settled) {
            StopNeed::Await
        } else if is_stopped || self.layout == Layout::AtRest {
            StopNeed::None
        } else {
            StopNeed::Trigger
        }
    }

    /// Stops the layout.
    pub(crate) fn trigger(&self, input: StopInput) {
        self.trigger.trigger(input);
    }

    /// Whether the emergency stop holds the layout.
    pub(crate) const fn is_stopped(&self) -> bool {
        self.stop.stop.is_some()
    }

    /// Whether the band is open: about the emergency stop, or with the warning after its release.
    pub(crate) fn has_band(&self) -> bool {
        self.is_stopped() || self.open_warning().is_some()
    }

    /// The released stop that a command station has not confirmed, until the user closes its warning.
    fn open_warning(&self) -> Option<Stop> {
        let is_open = |stop: &Stop| self.closed_warning != Some(stop.number);
        let released = self.stop.released.filter(is_open)?;
        self.stop.unconfirmed().next().map(|_| released)
    }

    /// Adds the row of the safety controls to `ui`, and below it the band while the layout is
    /// stopped.
    pub(crate) fn show(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> Option<SafetyAction> {
        let is_power_clicked = stop_view::with_control(kit, translator, &self.stop, |control| {
            let gap = spwk_ui_kit::api::safety_gap(kit);
            let power = self.least_power_width(ui, kit, translator);
            let control = control.fit(ui, kit, power);
            let beside = ui.available_width() - gap - control.width(ui, kit);
            let places = if power <= beside {
                SafetyPlaces::Beside
            } else {
                SafetyPlaces::Below
            };
            spwk_ui_kit::api::show_safety_row(ui, kit, places, |ui| {
                let width = match places {
                    SafetyPlaces::Beside => beside,
                    SafetyPlaces::Below => ui.available_width(),
                };
                let is_clicked = self.show_power(ui, kit, translator, width);
                if control.show(ui, kit) {
                    self.trigger.trigger(StopInput::Control);
                }
                is_clicked
            })
        });
        let window = ui.viewport_id();
        let focus = if self.awaited == Some(window) {
            StopBandFocus::Taken
        } else {
            StopBandFocus::Left
        };
        let Some(stop) = self.stop.stop else {
            if let Some(released) = self.open_warning()
                && stop_view::show_warning(ui, kit, translator, &self.stop, focus)
            {
                return Some(SafetyAction::CloseWarning(released.number));
            }
            let state = power_state(self.power).filter(|_| is_power_clicked)?;
            return Some(SafetyAction::SwitchTrackPower(next(state)));
        };
        if stop_view::show_band(ui, kit, translator, (stop, &self.stop), focus) {
            return Some(SafetyAction::ReleaseStop(stop.number));
        }
        is_power_clicked.then_some(SafetyAction::GoToStop(window))
    }

    /// The width that the control for the track power needs at least.
    fn least_power_width(&self, ui: &Ui, kit: &Kit, translator: &Translator) -> f32 {
        power_state(self.power).map_or(0.0, |_| {
            TrackPowerControl::least_width(ui, kit, |state| power_label(state, translator))
        })
    }

    /// Adds the control for the track power, unless nothing connected has to do with it, and
    /// returns whether it was activated.
    fn show_power(&self, ui: &mut Ui, kit: &Kit, translator: &Translator, width: f32) -> bool {
        let Some(state) = power_state(self.power) else {
            return false;
        };
        let name = translator.text(MessageId::new("track-power"));
        let control = TrackPowerControl::new(&name, state).urgency(self.urgency);
        ui.add_enabled_ui(self.switching == Switching::Possible, |ui| {
            let label = |state| power_label(state, translator);
            control.show(ui, kit, width, label).clicked()
        })
        .inner
    }
}

const fn power_state(power: LayoutPower) -> Option<PowerState> {
    Some(match power {
        LayoutPower::None => return None,
        LayoutPower::Unknown => PowerState::Unknown,
        LayoutPower::Off => PowerState::Off,
        LayoutPower::On => PowerState::On,
        LayoutPower::PartlyOn => PowerState::PartlyOn,
        LayoutPower::SwitchingOn => PowerState::SwitchingOn,
        LayoutPower::SwitchingOff => PowerState::SwitchingOff,
    })
}

/// What activating the control asks for: power comes on only from a layout that is known to be off.
const fn next(state: PowerState) -> TrackPower {
    match state {
        PowerState::Off => TrackPower::On,
        PowerState::On
        | PowerState::SwitchingOn
        | PowerState::SwitchingOff
        | PowerState::PartlyOn
        | PowerState::Unknown => TrackPower::Off,
    }
}

fn power_label(state: PowerState, translator: &Translator) -> PowerLabel {
    let (full, short, compact) = match state {
        PowerState::Off => (
            MessageId::new("track-power-off"),
            MessageId::new("track-power-off-short"),
            MessageId::new("track-power-off-short"),
        ),
        PowerState::On => (
            MessageId::new("track-power-on"),
            MessageId::new("track-power-on-short"),
            MessageId::new("track-power-on-short"),
        ),
        PowerState::SwitchingOn => (
            MessageId::new("track-power-switching-on"),
            MessageId::new("track-power-switching-on-short"),
            MessageId::new("track-power-switching-on-compact"),
        ),
        PowerState::SwitchingOff => (
            MessageId::new("track-power-switching-off"),
            MessageId::new("track-power-switching-off-short"),
            MessageId::new("track-power-switching-off-compact"),
        ),
        PowerState::PartlyOn => (
            MessageId::new("track-power-partly-on"),
            MessageId::new("track-power-partly-on-short"),
            MessageId::new("track-power-partly-on-compact"),
        ),
        PowerState::Unknown => (
            MessageId::new("track-power-unknown"),
            MessageId::new("track-power-unknown-short"),
            MessageId::new("track-power-unknown-compact"),
        ),
    };
    PowerLabel {
        full: translator.text(full).into_owned(),
        short: translator.text(short).into_owned(),
        compact: translator.text(compact).into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_power_that_goes_off_unasked_is_read_at_once() {
        use LayoutPower as Power;
        for (before, now, expected) in [
            (Power::On, Power::Off, Urgency::Assertive),
            (Power::On, Power::PartlyOn, Urgency::Assertive),
            (Power::PartlyOn, Power::Unknown, Urgency::Assertive),
            (Power::On, Power::SwitchingOff, Urgency::Polite),
            (Power::SwitchingOff, Power::Off, Urgency::Polite),
            (Power::SwitchingOn, Power::On, Urgency::Polite),
        ] {
            assert_eq!(urgency(before, now), expected, "{before:?} {now:?}");
        }
    }

    #[test]
    fn power_comes_on_only_from_a_layout_that_is_off() {
        for state in PowerState::ALL {
            let is_on = next(state) == TrackPower::On;
            assert_eq!(is_on, state == PowerState::Off, "{state:?}");
        }
    }
}
