// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much of the track is drawn at a scale (design system 14 §2 and §5).

use spwk_shared_kernel::api::Length;

/// Rails that would lie closer than this on the screen are one line, in points.
const LEAST_RAIL_GAP: f64 = 3.0;
/// Sleepers that would lie closer than this on the screen are left out, in points.
const LEAST_SLEEPER_GAP: f64 = 5.0;
/// The distance of sleepers as a share of the gauge.
pub(crate) const SLEEPER_PITCH: f64 = 0.42;

/// What is drawn of a track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Detail {
    CentreLine,
    Rails,
    Sleepers,
}

impl Detail {
    /// The detail for track of `gauge` at `scale` points per millimetre; track of an unknown
    /// gauge is a line.
    pub(crate) fn of(gauge: Option<Length>, scale: f64) -> Self {
        let gauge = gauge.map_or(0.0, Length::millimetres) * scale;
        if gauge < LEAST_RAIL_GAP {
            Self::CentreLine
        } else if gauge * SLEEPER_PITCH < LEAST_SLEEPER_GAP {
            Self::Rails
        } else {
            Self::Sleepers
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closer_look_shows_more() {
        let gauge = Some(Length::from_millimetres(16.5));
        assert_eq!(Detail::of(gauge, 0.1), Detail::CentreLine);
        assert_eq!(Detail::of(gauge, 0.2), Detail::Rails);
        assert_eq!(Detail::of(gauge, 0.8), Detail::Sleepers);
        assert_eq!(Detail::of(None, 50.0), Detail::CentreLine);
    }
}
