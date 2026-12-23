// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The app's own types, always those of the newest interface version.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PieceKind {
    Straight,
    Curve,
    Turnout,
    /// Added in 1.1.
    Crossing,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub id: u32,
    pub kind: PieceKind,
    pub length_mm: f64,
    pub radius_mm: f64,
    pub angle_deg: f64,
    pub x_mm: f64,
    pub y_mm: f64,
    pub heading_deg: f64,
    /// Added in 1.1.
    pub height_mm: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Hint,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub piece: u32,
    pub severity: Severity,
    pub code: String,
    /// Added in 1.1.
    pub position_mm: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: u32,
    pub speed_mm_s: f64,
    pub target_mm_s: f64,
    pub mass_kg: f64,
    pub force_n: f64,
    pub position_mm: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drive {
    pub vehicle: u32,
    pub speed_step: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    NotGranted,
    RateLimited,
    Occupied,
    /// Added in 1.1.
    Locked,
}

/// A layout of `count` joined pieces, in ovals of 24 curves and 16 straights, turnouts and crossings.
pub fn layout(count: u32) -> Vec<Piece> {
    let mut pieces = Vec::with_capacity(count as usize);
    let (mut x, mut y, mut heading) = (0.0_f64, 0.0_f64, 0.0_f64);
    for id in 0..count {
        let place = id % 40;
        let kind = match place {
            0..=11 | 20..=31 => PieceKind::Curve,
            15 => PieceKind::Turnout,
            35 => PieceKind::Crossing,
            _ => PieceKind::Straight,
        };
        let (length_mm, radius_mm, angle_deg) = match kind {
            PieceKind::Curve => (0.0, 437.5, 15.0),
            _ => (200.0, 0.0, 0.0),
        };
        pieces.push(Piece {
            id,
            kind,
            length_mm,
            radius_mm,
            angle_deg,
            x_mm: x,
            y_mm: y,
            heading_deg: heading,
            height_mm: 0.0,
        });
        if kind == PieceKind::Curve {
            let turn = angle_deg.to_radians();
            let chord = 2.0 * radius_mm * (turn / 2.0).sin();
            let direction = heading.to_radians() + turn / 2.0;
            x += chord * direction.cos();
            y += chord * direction.sin();
            heading += angle_deg;
        } else {
            x += length_mm * heading.to_radians().cos();
            y += length_mm * heading.to_radians().sin();
        }
    }
    pieces
}

/// `count` trains that accelerate to different speeds.
pub fn trains(count: u32) -> Vec<Vehicle> {
    (0..count)
        .map(|id| Vehicle {
            id,
            speed_mm_s: 0.0,
            target_mm_s: 100.0 + f64::from(id) * 5.0,
            mass_kg: 1.2,
            force_n: 0.8,
            position_mm: 0.0,
        })
        .collect()
}
