// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window that plays the script on the plan.

use std::error::Error;
use std::io;
use std::io::Write;
use std::sync::Arc;
use std::time::Instant;

use eframe::App;
use eframe::CreationContext;
use eframe::Frame;
use eframe::egui::Context;
use eframe::egui::RawInput;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::ViewportCommand;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_ui_canvas::api::GridView;
use spwk_ui_canvas::api::PlanAccess;
use spwk_ui_canvas::api::PlanCanvas;
use spwk_ui_canvas::api::PlanView;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::Wheel;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

use crate::layout;
use crate::report::Report;
use crate::script;

/// The window of the reference profile in pixels.
const WINDOW: Vec2 = Vec2::new(1_920.0, 1_080.0);

/// The plan and what was measured so far.
pub(crate) struct Player {
    kit: Kit,
    translator: Translator,
    project: Arc<Project>,
    canvas: PlanCanvas,
    selection: Selection,
    frame: u32,
    last: Option<Instant>,
    adapter: String,
    report: Report,
}

impl Player {
    pub(crate) fn new(
        creation: &CreationContext<'_>,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let state = creation.wgpu_render_state.as_ref();
        let state = state.ok_or("the benchmark needs a graphics device")?;
        spwk_ui_canvas::api::install(state);
        let info = state.adapter.get_info();
        let kit = Kit::new(spwk_theme::api::dark()?, Platform::Windows);
        kit.install(&creation.egui_ctx, &[]);
        let project = layout::large().map_err(|error| error.to_string())?;
        Ok(Self {
            kit,
            translator: Translator::new(&Languages::bundled()?, "en-GB")?,
            project: Arc::new(project),
            canvas: PlanCanvas::default(),
            selection: Selection::default(),
            frame: 0,
            last: None,
            adapter: format!("{} ({:?}, {:?})", info.name, info.device_type, info.backend),
            report: Report::default(),
        })
    }

    /// Notes how long the last frame took and ends the run after the script.
    fn measure(&mut self, context: &Context) {
        let now = Instant::now();
        let last = self.last.replace(now);
        let Some(played) = self.frame.checked_sub(script::WARM_UP) else {
            return;
        };
        let Some((part, _)) = script::part_at(played) else {
            self.finish(context);
            return;
        };
        if let Some(last) = last {
            let interval = now.duration_since(last);
            self.report.add(part.name, interval.as_secs_f64() * 1_000.0);
        }
    }

    fn finish(&mut self, context: &Context) {
        let scale = context.pixels_per_point();
        let size = context.content_rect().size() * scale;
        self.report.conditions = format!(
            "{} pieces, {} × {} pixels at {scale} pixels per point, {}",
            layout::PIECES,
            size.x,
            size.y,
            self.adapter
        );
        let written = writeln!(io::stdout().lock(), "{}", self.report);
        debug_assert!(written.is_ok(), "{written:?}");
        context.send_viewport_cmd(ViewportCommand::Close);
    }
}

impl App for Player {
    fn raw_input_hook(&mut self, context: &Context, input: &mut RawInput) {
        let played = self.frame.checked_sub(script::WARM_UP);
        let part = played.and_then(script::part_at);
        // What the user does to the window must not change the run.
        input.events.clear();
        if let Some((part, place)) = part {
            let middle = context.content_rect().center();
            input.events = part.input(place, middle);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let context = ui.ctx().clone();
        if self.frame == 0 {
            let native = context.native_pixels_per_point().unwrap_or(1.0);
            context.set_zoom_factor(native.recip());
        } else if self.frame == 1 {
            // The size is in points, which are pixels from this frame on.
            context.send_viewport_cmd(ViewportCommand::InnerSize(WINDOW));
        }
        self.measure(&context);
        let view = PlanView {
            kit: &self.kit,
            translator: &self.translator,
            project: &self.project,
            wheel: Wheel::Scrolls,
            access: PlanAccess::Editable,
            lengths: LengthUnit::Millimetres,
            layer: None,
            grid: GridView::default(),
            heights: None,
            findings: &[],
            preview: &[],
        };
        let request = self.canvas.show(ui, view, &mut self.selection);
        debug_assert!(request.is_none(), "{request:?}");
        self.frame = self.frame.saturating_add(1);
        context.request_repaint();
    }
}
