// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Test extension: a check rule, a rule action, a simulation model and faults on request.

#[cfg(not(feature = "v1_1"))]
wit_bindgen::generate!({ path: "../../wit/ext-1.0", world: "extension" });
#[cfg(feature = "v1_1")]
wit_bindgen::generate!({ path: "../../wit/ext-1.1", world: "extension" });

use spwk::ext::app;
use spwk::ext::types::{PieceKind, Severity};

struct Extension;

/// Smallest radius the check rule accepts.
const MIN_RADIUS_MM: f64 = 425.0;
/// Farthest gap between two consecutive pieces that still counts as joined.
const JOINT_TOLERANCE_MM: f64 = 1.0;

fn finding(piece: u32, severity: Severity, code: &str) -> Finding {
    Finding {
        piece,
        severity,
        code: code.to_owned(),
        #[cfg(feature = "v1_1")]
        position_mm: 0.0,
    }
}

fn end_of(piece: &Piece) -> (f64, f64) {
    let heading = piece.heading_deg.to_radians();
    if piece.kind == PieceKind::Curve {
        let turn = piece.angle_deg.to_radians();
        let chord = 2.0 * piece.radius_mm * (turn / 2.0).sin();
        let direction = heading + turn / 2.0;
        (piece.x_mm + chord * direction.cos(), piece.y_mm + chord * direction.sin())
    } else {
        (
            piece.x_mm + piece.length_mm * heading.cos(),
            piece.y_mm + piece.length_mm * heading.sin(),
        )
    }
}

fn check(pieces: &[Piece], findings: &mut Vec<Finding>) {
    for piece in pieces {
        if piece.kind == PieceKind::Curve && piece.radius_mm < MIN_RADIUS_MM {
            findings.push(finding(piece.id, Severity::Warning, "radius-too-small"));
        }
        #[cfg(feature = "v1_1")]
        if piece.kind == PieceKind::Crossing {
            findings.push(finding(piece.id, Severity::Hint, "crossing"));
        }
    }
    for pair in pieces.windows(2) {
        let (x, y) = end_of(&pair[0]);
        if (x - pair[1].x_mm).hypot(y - pair[1].y_mm) > JOINT_TOLERANCE_MM {
            findings.push(finding(pair[1].id, Severity::Error, "gap"));
        }
    }
}

fn recurse(depth: u32) -> u32 {
    let filler = std::hint::black_box([depth; 16]);
    recurse(depth.wrapping_add(1)).wrapping_add(filler[3])
}

impl Guest for Extension {
    fn check_layout(pieces: Vec<Piece>) -> Vec<Finding> {
        let mut findings = Vec::new();
        check(&pieces, &mut findings);
        findings
    }

    fn check_by_query(total: u32, page: u32) -> Vec<Finding> {
        let mut findings = Vec::new();
        let mut first = 0;
        while first < total {
            check(&app::list_pieces(first, page), &mut findings);
            first += page;
        }
        findings
    }

    fn on_occupancy(section: u32, occupied: bool) -> Vec<Drive> {
        let speed_step = if occupied { 0 } else { 40 };
        vec![Drive { vehicle: section % 50, speed_step }]
    }

    fn simulate(dt_ms: f64, vehicles: Vec<Vehicle>) -> Vec<Vehicle> {
        let dt = dt_ms / 1000.0;
        vehicles
            .into_iter()
            .map(|mut vehicle| {
                let rolling = 0.004 * vehicle.mass_kg * 9.81;
                let drag = 1.0e-6 * vehicle.speed_mm_s * vehicle.speed_mm_s;
                let wanted = (vehicle.target_mm_s - vehicle.speed_mm_s) * vehicle.mass_kg / 500.0;
                let force = wanted.clamp(-vehicle.force_n, vehicle.force_n) - rolling - drag;
                vehicle.speed_mm_s = (vehicle.speed_mm_s + force / vehicle.mass_kg * 1000.0 * dt).max(0.0);
                vehicle.position_mm += vehicle.speed_mm_s * dt;
                vehicle
            })
            .collect()
    }

    fn misbehave(kind: String, amount: u32) -> u32 {
        match kind.as_str() {
            "nothing" => amount,
            "spin" => {
                let mut value = amount;
                loop {
                    value = std::hint::black_box(value.wrapping_mul(31).wrapping_add(7));
                }
            }
            "work" => {
                let mut value = 1_u32;
                for step in 0..amount {
                    value = std::hint::black_box(value.wrapping_mul(31).wrapping_add(step));
                }
                value
            }
            "memory" => {
                let mut blocks = Vec::new();
                loop {
                    blocks.push(vec![1_u8; 1 << 20]);
                    std::hint::black_box(&blocks);
                }
            }
            "recursion" => recurse(0),
            "panic" => panic!("requested"),
            "log-flood" => {
                for _ in 0..amount {
                    app::log("flood flood flood flood flood flood flood flood");
                }
                amount
            }
            "big-log" => {
                app::log(&"x".repeat(amount as usize));
                amount
            }
            "drive-flood" => (0..amount)
                .filter(|step| {
                    let speed_step = u8::try_from(step % 100).unwrap_or(0);
                    app::send_drive(Drive { vehicle: step % 50, speed_step }).is_err()
                })
                .count() as u32,
            "stop" => {
                app::stop_vehicle(amount);
                amount
            }
            "log-flood-then-stop" => {
                for _ in 0..amount {
                    app::log("flood flood flood flood flood flood flood flood");
                }
                app::stop_vehicle(amount);
                amount
            }
            "drive-flood-then-stop" => {
                for step in 0..amount {
                    let _ = app::send_drive(Drive { vehicle: step % 50, speed_step: 1 });
                }
                app::stop_vehicle(amount);
                amount
            }
            "refusal" => app::send_drive(Drive { vehicle: 1, speed_step: 1 }).map_or_else(|refusal| refusal as u32, |()| 99),
            "query" => app::find_piece(amount).map_or(0, |piece| piece.id),
            _ => 0,
        }
    }
}

export!(Extension);
