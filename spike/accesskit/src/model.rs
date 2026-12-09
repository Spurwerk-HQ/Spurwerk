// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The objects on the spike's plan canvas.

use eframe::egui::{Pos2, pos2};

/// What a plan object is; decides its role and how it is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Track,
    Turnout,
    FreeEnd,
    Finding,
}

impl Kind {
    /// The kind as the object table shows it.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Track => "Track",
            Kind::Turnout => "Turnout",
            Kind::FreeEnd => "Free end",
            Kind::Finding => "Finding",
        }
    }
}

/// One object on the plan, with its accessible name.
pub struct PlanObject {
    pub kind: Kind,
    pub name: String,
    pub state: &'static str,
    /// Centre in points from the canvas's top-left corner.
    pub centre: Pos2,
    pub selected: bool,
}

/// The five objects of design system 14 §6's examples.
pub fn sample_plan() -> Vec<PlanObject> {
    let object = |kind, name: &str, state, x, y| PlanObject {
        kind,
        name: name.to_owned(),
        state,
        centre: pos2(x, y),
        selected: false,
    };
    vec![
        object(Kind::Track, "Straight G1, 24188", "free", 140.0, 200.0),
        object(
            Kind::Turnout,
            "Turnout W3, 24611 left",
            "set straight",
            320.0,
            200.0,
        ),
        object(
            Kind::Turnout,
            "Turnout W4, 24612 right",
            "set diverging",
            500.0,
            280.0,
        ),
        object(
            Kind::FreeEnd,
            "Free end of W3, 15°",
            "unconnected",
            420.0,
            120.0,
        ),
        object(
            Kind::Finding,
            "Error: polarity conflict at W3",
            "open",
            320.0,
            290.0,
        ),
    ]
}
