// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Movements of what appears (design system 06 §1).

use std::time::Duration;

use eframe::egui::Context;
use spwk_theme::api::DurationToken;

use crate::kit::Kit;

/// How far something has come in that opened at `opened_at`, from 0 to 1.
pub(crate) fn entrance(context: &Context, kit: &Kit, opened_at: f64) -> f32 {
    let duration = kit.theme().duration(DurationToken::MotionNormal);
    let elapsed = context.input(|input| input.time) - opened_at;
    let elapsed = Duration::try_from_secs_f64(elapsed).unwrap_or(duration);
    if elapsed >= duration {
        return 1.0;
    }
    context.request_repaint();
    elapsed.div_duration_f32(duration)
}
