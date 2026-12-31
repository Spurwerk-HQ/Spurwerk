// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The states that must not look like one another (design system 03 §7).

use crate::colour::Colour;
use crate::theme::Theme;
use crate::token::ColourToken;
use crate::token::ColourToken as C;

/// The least distance in Oklab between two states of which one is safe and the other is not.
const LEAST_BETWEEN_OPPOSITES: f64 = 0.18;

/// The least distance in Oklab between two states that ask for different actions.
const LEAST_BETWEEN_OTHERS: f64 = 0.1;

/// Two states that are drawn on the same ground.
pub(crate) struct Pair {
    pub(crate) states: [ColourToken; 2],
    ground: ColourToken,
    /// The least distance in Oklab that they may have.
    pub(crate) least: f64,
}

impl Pair {
    /// The distance in Oklab that the two states have in `theme`.
    #[cfg(test)]
    pub(crate) fn distance_in(&self, theme: &Theme) -> f64 {
        let [first, second] = self.states.map(|state| theme.colour(state));
        first.distance_on(second, theme.colour(self.ground))
    }
}

const fn opposites(first: C, second: C, ground: C) -> Pair {
    Pair {
        states: [first, second],
        ground,
        least: LEAST_BETWEEN_OPPOSITES,
    }
}

const fn others(first: C, second: C, ground: C) -> Pair {
    Pair {
        states: [first, second],
        ground,
        least: LEAST_BETWEEN_OTHERS,
    }
}

pub(crate) const PAIRS: [Pair; 9] = [
    opposites(
        C::ControlPanelOccupied,
        C::ControlPanelTrackFree,
        C::CanvasBackground,
    ),
    others(
        C::ControlPanelUnknown,
        C::ControlPanelTrackFree,
        C::CanvasBackground,
    ),
    others(
        C::ControlPanelShortCircuit,
        C::ControlPanelTrackFree,
        C::CanvasBackground,
    ),
    opposites(
        C::ControlPanelSignalStop,
        C::ControlPanelSignalProceed,
        C::CanvasBackground,
    ),
    others(
        C::ControlPanelSignalStop,
        C::ControlPanelSignalCaution,
        C::CanvasBackground,
    ),
    others(
        C::ControlPanelSignalCaution,
        C::ControlPanelSignalProceed,
        C::CanvasBackground,
    ),
    opposites(C::StatusError, C::StatusSuccess, C::SurfacePanel),
    others(C::StatusWarning, C::StatusSuccess, C::SurfacePanel),
    opposites(C::StatusErrorText, C::StatusSuccessText, C::SurfacePanel),
];

/// Whether `colour` for `token` would differ enough in `theme` from every state that it must not
/// be taken for.
pub(crate) fn is_distinct(theme: &Theme, token: ColourToken, colour: Colour) -> bool {
    let mut pairs = PAIRS.iter().filter(|pair| pair.states.contains(&token));
    pairs.all(|pair| {
        let mut others = pair.states.iter().filter(|state| **state != token);
        let ground = theme.colour(pair.ground);
        others.all(|other| colour.distance_on(theme.colour(*other), ground) >= pair.least)
    })
}

/// The states of the pairs that are no safety colours themselves.
pub(crate) const COUNTERPARTS: [ColourToken; 6] = [
    C::ControlPanelTrackFree,
    C::ControlPanelUnknown,
    C::ControlPanelSignalProceed,
    C::ControlPanelSignalCaution,
    C::StatusSuccess,
    C::StatusSuccessText,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::SAFETY_TOKENS;

    #[test]
    fn every_state_of_a_pair_can_get_the_value_of_a_base_theme() {
        for state in PAIRS.iter().flat_map(|pair| pair.states) {
            let is_safety = SAFETY_TOKENS.contains(&state);
            assert_ne!(is_safety, COUNTERPARTS.contains(&state), "{}", state.name());
        }
    }
}
