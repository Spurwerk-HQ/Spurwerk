// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Every token of the theme with its value.

use eframe::egui::Rect;
use eframe::egui::RichText;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::vec2;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::EasingToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::PatternToken;
use spwk_theme::api::TextToken;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::stage::Stage;

/// The points of a drawn curve.
const CURVE_POINTS: u8 = 16;

pub(crate) fn show(ui: &mut Ui, stage: Stage<'_>) {
    stage.section(ui, MessageId::new("gallery-colours"), |ui| {
        stage.cells(ui, ColourToken::ALL, |ui, token| {
            let place = stage.space(ui, 1.0);
            let kit = stage.kit;
            let border = kit.stroke(LengthToken::StrokeControl, ColourToken::BorderControl);
            ui.painter()
                .rect(place, 0.0, kit.colour(token), border, StrokeKind::Inside);
            name(ui, stage, token.name());
        });
    });
    stage.section(ui, MessageId::new("gallery-text-styles"), |ui| {
        stage.cells(ui, TextToken::ALL, |ui, token| {
            let sample = stage.text(MessageId::new("gallery-text-sample"));
            let colour = stage.kit.colour(ColourToken::TextPrimary);
            let sample = RichText::new(sample).font(stage.kit.font(token));
            ui.label(sample.color(colour));
            name(ui, stage, token.name());
        });
    });
    lengths(ui, stage);
    motion(ui, stage);
}

fn lengths(ui: &mut Ui, stage: Stage<'_>) {
    let ink = ColourToken::TextPrimary;
    stage.section(ui, MessageId::new("gallery-lengths"), |ui| {
        stage.cells(ui, LengthToken::ALL, |ui, token| {
            let length = stage.kit.length(token);
            let place = stage.space(ui, 1.0);
            let height = stage.kit.length(LengthToken::Space2);
            let bar = Rect::from_min_size(place.left_top(), vec2(length, height));
            ui.painter().rect_filled(bar, 0.0, stage.kit.colour(ink));
            name(ui, stage, token.name());
        });
    });
    stage.section(ui, MessageId::new("gallery-patterns"), |ui| {
        stage.cells(ui, PatternToken::ALL, |ui, token| {
            let place = stage.space(ui, 1.0);
            let pattern = stage.kit.theme().pattern(token);
            let stroke = stage.kit.stroke(LengthToken::StrokeFocus, ink);
            let ends = [place.left_center(), place.right_center()];
            let (dash, gap) = (pattern.dash.get(), pattern.gap.get());
            let radius = stroke.width / 2.0;
            ui.painter().extend(if dash > 0.0 {
                Shape::dashed_line(&ends, stroke, dash, gap)
            } else {
                Shape::dotted_line(&ends, stroke.color, gap, radius)
            });
            name(ui, stage, token.name());
        });
    });
}

fn motion(ui: &mut Ui, stage: Stage<'_>) {
    stage.section(ui, MessageId::new("gallery-durations"), |ui| {
        stage.cells(ui, DurationToken::ALL, |ui, token| {
            let value = stage.kit.theme().duration(token).as_secs_f64();
            let seconds = Arguments::new().number("seconds", Number { value, decimals: 2 });
            let seconds = stage
                .translator
                .text_with(MessageId::new("gallery-seconds"), &seconds);
            Paragraph::new("value", &seconds).show(ui, stage.kit);
            name(ui, stage, token.name());
        });
    });
    stage.section(ui, MessageId::new("gallery-easings"), |ui| {
        stage.cells(ui, EasingToken::ALL, |ui, token| {
            let place = stage.space(ui, 2.0);
            let place = Rect::from_min_size(place.min, Vec2::splat(place.height()));
            let easing = stage.kit.theme().easing(token);
            let points = (0..=CURVE_POINTS).map(|point| {
                let time = f32::from(point) / f32::from(CURVE_POINTS);
                let done = vec2(time, 1.0 - easing.progress_at(time));
                place.min + done * place.size()
            });
            let stroke: Stroke = stage
                .kit
                .stroke(LengthToken::StrokeFocus, ColourToken::TextPrimary);
            ui.painter().add(Shape::line(points.collect(), stroke));
            name(ui, stage, token.name());
        });
    });
}

/// The name of a token as theme files write it.
fn name(ui: &mut Ui, stage: Stage<'_>, name: &str) {
    let text = Paragraph::new("name", name).kind(ParagraphKind::Hint);
    text.show(ui, stage.kit);
}
