// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Typed bindings, one module per interface version, and the conversions between each version and
//! the app's own types with the declared fallbacks and defaults.

use crate::model;

pub mod v1_0 {
    wasmtime::component::bindgen!({
        path: "../wit/ext-1.0",
        world: "extension",
        imports: { default: trappable },
    });
}

pub mod v1_1 {
    wasmtime::component::bindgen!({
        path: "../wit/ext-1.1",
        world: "extension",
        imports: { default: trappable },
    });
}

pub mod script {
    wasmtime::component::bindgen!({
        path: "../wit/script",
        world: "script",
        imports: { default: trappable },
    });
}

/// Conversions that are the same in every version.
macro_rules! shared_conversions {
    ($version:ident) => {
        use $version::spwk::ext::types as wit;

        impl From<model::Severity> for wit::Severity {
            fn from(severity: model::Severity) -> Self {
                match severity {
                    model::Severity::Hint => Self::Hint,
                    model::Severity::Warning => Self::Warning,
                    model::Severity::Error => Self::Error,
                }
            }
        }

        impl From<wit::Severity> for model::Severity {
            fn from(severity: wit::Severity) -> Self {
                match severity {
                    wit::Severity::Hint => Self::Hint,
                    wit::Severity::Warning => Self::Warning,
                    wit::Severity::Error => Self::Error,
                }
            }
        }

        impl From<wit::Drive> for model::Drive {
            fn from(drive: wit::Drive) -> Self {
                Self { vehicle: drive.vehicle, speed_step: drive.speed_step }
            }
        }

        impl From<model::Vehicle> for wit::Vehicle {
            fn from(v: model::Vehicle) -> Self {
                Self {
                    id: v.id,
                    speed_mm_s: v.speed_mm_s,
                    target_mm_s: v.target_mm_s,
                    mass_kg: v.mass_kg,
                    force_n: v.force_n,
                    position_mm: v.position_mm,
                }
            }
        }

        impl From<wit::Vehicle> for model::Vehicle {
            fn from(v: wit::Vehicle) -> Self {
                Self {
                    id: v.id,
                    speed_mm_s: v.speed_mm_s,
                    target_mm_s: v.target_mm_s,
                    mass_kg: v.mass_kg,
                    force_n: v.force_n,
                    position_mm: v.position_mm,
                }
            }
        }
    };
}

mod convert_1_0 {
    use super::{model, v1_0};
    shared_conversions!(v1_0);

    impl From<model::Piece> for wit::Piece {
        fn from(piece: model::Piece) -> Self {
            Self {
                id: piece.id,
                kind: match piece.kind {
                    model::PieceKind::Curve => wit::PieceKind::Curve,
                    model::PieceKind::Turnout => wit::PieceKind::Turnout,
                    // The declared fallback of `crossing` is `straight`.
                    model::PieceKind::Straight | model::PieceKind::Crossing => wit::PieceKind::Straight,
                },
                length_mm: piece.length_mm,
                radius_mm: piece.radius_mm,
                angle_deg: piece.angle_deg,
                x_mm: piece.x_mm,
                y_mm: piece.y_mm,
                heading_deg: piece.heading_deg,
            }
        }
    }

    impl From<wit::Finding> for model::Finding {
        fn from(finding: wit::Finding) -> Self {
            // The declared default of `position-mm` is 0.
            Self { piece: finding.piece, severity: finding.severity.into(), code: finding.code, position_mm: 0.0 }
        }
    }

    impl From<model::Refusal> for wit::Refusal {
        fn from(refusal: model::Refusal) -> Self {
            match refusal {
                model::Refusal::NotGranted => Self::NotGranted,
                model::Refusal::RateLimited => Self::RateLimited,
                // The declared fallback of `locked` is `occupied`.
                model::Refusal::Occupied | model::Refusal::Locked => Self::Occupied,
            }
        }
    }
}

mod convert_1_1 {
    use super::{model, v1_1};
    shared_conversions!(v1_1);

    impl From<model::Piece> for wit::Piece {
        fn from(piece: model::Piece) -> Self {
            Self {
                id: piece.id,
                kind: match piece.kind {
                    model::PieceKind::Straight => wit::PieceKind::Straight,
                    model::PieceKind::Curve => wit::PieceKind::Curve,
                    model::PieceKind::Turnout => wit::PieceKind::Turnout,
                    model::PieceKind::Crossing => wit::PieceKind::Crossing,
                },
                length_mm: piece.length_mm,
                radius_mm: piece.radius_mm,
                angle_deg: piece.angle_deg,
                x_mm: piece.x_mm,
                y_mm: piece.y_mm,
                heading_deg: piece.heading_deg,
                height_mm: piece.height_mm,
            }
        }
    }

    impl From<wit::Finding> for model::Finding {
        fn from(finding: wit::Finding) -> Self {
            Self {
                piece: finding.piece,
                severity: finding.severity.into(),
                code: finding.code,
                position_mm: finding.position_mm,
            }
        }
    }

    impl From<model::Refusal> for wit::Refusal {
        fn from(refusal: model::Refusal) -> Self {
            match refusal {
                model::Refusal::NotGranted => Self::NotGranted,
                model::Refusal::RateLimited => Self::RateLimited,
                model::Refusal::Occupied => Self::Occupied,
                model::Refusal::Locked => Self::Locked,
            }
        }
    }
}
