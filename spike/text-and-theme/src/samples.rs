// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sample texts for O-28: right-to-left text, complex-script shaping and font fallback.

use eframe::egui::{self, RichText};

/// One sample line: what it tests and the text in logical order.
pub struct Sample {
    /// What the line tests.
    pub label: &'static str,
    /// The text, stored in logical (typing) order.
    pub text: &'static str,
}

/// The samples, also rendered by the browser reference page.
pub const SAMPLES: &[Sample] = &[
    Sample { label: "Latin (reference)", text: "Turnout 12 switched to diverging" },
    Sample { label: "Hebrew", text: "שלום עולם" },
    Sample { label: "Hebrew with Latin and digits", text: "גרסה 2.5 של Spurwerk" },
    Sample { label: "Arabic (joining forms)", text: "مرحبا بالعالم" },
    Sample { label: "Arabic with digits", text: "القطار 42 يصل في 10:15" },
    Sample { label: "Devanagari (conjuncts, reordering)", text: "हिन्दी क्षत्रिय नमस्ते" },
    Sample { label: "Tamil", text: "தமிழ் மொழி" },
    Sample { label: "Thai", text: "ภาษาไทย" },
    Sample { label: "Japanese (fallback)", text: "日本語のテキスト" },
];

/// Text size of the samples in points.
const SAMPLE_SIZE: f32 = 22.0;

/// Draws the text view: every sample, a right-to-left text field and a mirrored row.
pub fn show(ui: &mut egui::Ui, edit_rtl: &mut String) {
    egui::Grid::new("samples").num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
        for s in SAMPLES {
            ui.label(s.label);
            ui.label(RichText::new(s.text).size(SAMPLE_SIZE));
            ui.end_row();
        }
        ui.label("Text field, Arabic prefilled");
        ui.add(egui::TextEdit::singleline(edit_rtl).font(egui::FontId::proportional(SAMPLE_SIZE)));
        ui.end_row();
        ui.label("Layout::right_to_left row");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.button("إلغاء");
            let _ = ui.button("موافق");
            ui.label(RichText::new("هل تريد الحفظ؟").size(SAMPLE_SIZE));
        });
        ui.end_row();
    });
}
