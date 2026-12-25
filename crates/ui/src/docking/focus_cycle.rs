// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The round that F6 makes through the parts of a window (design system 13 §4).

use eframe::egui::Ui;
use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Modifiers;
use spwk_ports_platform::api::Shortcut;
use spwk_ui_kit::api::Kit;

use crate::docking::panel::Panel;

/// A part of a window that F6 goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    Panel(Panel),
    /// The band about the emergency stop.
    Emergency,
    NoticeBand,
    Toast,
}

impl Stop {
    pub(crate) const fn panel(self) -> Option<Panel> {
        match self {
            Self::Panel(panel) => Some(panel),
            Self::Emergency | Self::NoticeBand | Self::Toast => None,
        }
    }
}

/// Which way F6 goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cycle {
    Forwards,
    Backwards,
}

impl Cycle {
    /// Takes the keys that go through the parts of the window.
    pub(crate) fn take(ui: &Ui, kit: &Kit) -> Option<Self> {
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let forwards = Shortcut::new(Modifiers::default(), Key::F6).ok();
        let backwards = Shortcut::new(shift, Key::F6).ok();
        spwk_ui_kit::api::take_shortcut(ui, kit, |keys| {
            if Some(keys) == forwards {
                Some(Self::Forwards)
            } else {
                (Some(keys) == backwards).then_some(Self::Backwards)
            }
        })
    }

    /// The stop after `current` on this way round `stops`, or the first one on it when `current`
    /// is none of them.
    pub(crate) fn next(self, stops: &[Stop], current: Option<Stop>) -> Option<Stop> {
        let place = stops.iter().position(|stop| Some(*stop) == current);
        let next = match self {
            Self::Forwards => place.and_then(|place| stops.get(place + 1)),
            Self::Backwards => place
                .and_then(|place| place.checked_sub(1))
                .and_then(|place| stops.get(place)),
        };
        let first = match self {
            Self::Forwards => stops.first(),
            Self::Backwards => stops.last(),
        };
        next.or(first).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: Stop = Stop::Panel(Panel::TrackPlan);
    const OBJECTS: Stop = Stop::Panel(Panel::Objects);
    const STOPS: [Stop; 3] = [PLAN, OBJECTS, Stop::NoticeBand];

    #[test]
    fn goes_round_in_both_directions() {
        for (cycle, current, expected) in [
            (Cycle::Forwards, Some(PLAN), OBJECTS),
            (Cycle::Forwards, Some(Stop::NoticeBand), PLAN),
            (Cycle::Backwards, Some(PLAN), Stop::NoticeBand),
            (Cycle::Backwards, Some(Stop::NoticeBand), OBJECTS),
            (Cycle::Forwards, None, PLAN),
            (Cycle::Backwards, None, Stop::NoticeBand),
        ] {
            let next = cycle.next(&STOPS, current);
            assert_eq!(next, Some(expected), "{cycle:?} from {current:?}");
        }
        assert_eq!(Cycle::Forwards.next(&[], Some(PLAN)), None);
    }
}
