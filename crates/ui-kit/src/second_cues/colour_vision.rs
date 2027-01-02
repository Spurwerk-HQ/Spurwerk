// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How colours look with a colour vision deficiency.

use std::array;

use eframe::egui::Color32;
use eframe::egui::Rgba;
use spwk_theme::api::Colour;

/// Red, green and blue of what is seen, each as shares of the red, green and blue of what is there.
type Matrix = [[f32; 3]; 3];

/// A kind of vision that lacks one of the three cones, by the matrices for severity 1.0 of Machado,
/// Oliveira and Fernandes, "A Physiologically-based Model for Simulation of Color Vision
/// Deficiency", IEEE TVCG 15(6), 2009 (source S36 of the design research).
#[derive(Clone, Copy, Debug)]
pub(super) enum Vision {
    Protan,
    Deutan,
    Tritan,
}

/// The values that the matrices are applied to, because their source does not say which it means.
#[derive(Clone, Copy, Debug)]
pub(super) enum Channels {
    Linear,
    Encoded,
}

impl Vision {
    pub(super) const ALL: [Self; 3] = [Self::Protan, Self::Deutan, Self::Tritan];

    const fn matrix(self) -> Matrix {
        match self {
            Self::Protan => [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
            Self::Deutan => [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_820, 0.042_940, 0.968_881],
            ],
            Self::Tritan => [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_900],
            ],
        }
    }

    /// The opaque `colour` as somebody with this vision sees it.
    pub(super) fn of(self, colour: Color32, channels: Channels) -> Colour {
        let there = match channels {
            Channels::Linear => {
                let linear = Rgba::from(colour);
                [linear.r(), linear.g(), linear.b()]
            }
            Channels::Encoded => {
                [colour.r(), colour.g(), colour.b()].map(|value| f32::from(value) / 255.0)
            }
        };
        let matrix = self.matrix();
        let [red, green, blue]: [f32; 3] = array::from_fn(|row| {
            let shares = matrix[row].iter().zip(there);
            let sum: f32 = shares.map(|(share, value)| share * value).sum();
            sum.clamp(0.0, 1.0)
        });
        let seen = match channels {
            Channels::Linear => Color32::from(Rgba::from_rgb(red, green, blue)),
            Channels::Encoded => {
                let [red, green, blue] = [red, green, blue].map(byte_of);
                Color32::from_rgb(red, green, blue)
            }
        };
        Colour::opaque(seen.r(), seen.g(), seen.b())
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is between 0 and 1"
)]
fn byte_of(value: f32) -> u8 {
    (value * 255.0).round() as u8
}

#[test]
fn greys_look_the_same_in_every_vision() {
    for vision in Vision::ALL {
        for channels in [Channels::Linear, Channels::Encoded] {
            let seen = vision.of(Color32::from_gray(128), channels);
            for value in [seen.red, seen.green, seen.blue] {
                assert!(value.abs_diff(128) <= 1, "{vision:?} {seen}");
            }
        }
    }
}

#[test]
fn red_and_green_come_closer_without_the_red_cones() {
    let [red, green] = [
        Color32::from_rgb(200, 60, 60),
        Color32::from_rgb(110, 110, 50),
    ];
    let [red, green] = [red, green].map(|colour| Vision::Protan.of(colour, Channels::Linear));
    assert!(red.red.abs_diff(green.red) < 30, "{red} {green}");
}
