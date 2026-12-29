// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A desktop that shows floating windows and obeys the windows without a real one.

use std::collections::BTreeMap;
use std::collections::HashMap;

use eframe::egui::Context;
use eframe::egui::FullOutput;
use eframe::egui::ImmediateViewport;
use eframe::egui::Plugin;
use eframe::egui::Pos2;
use eframe::egui::RawInput;
use eframe::egui::Rect;
use eframe::egui::ViewportEvent;
use eframe::egui::ViewportId;
use eframe::egui::ViewportInfo;
use eframe::egui::accesskit::TreeUpdate;
use eframe::egui::pos2;

use super::*;

/// The corner of the main window on the desktop.
const CORNER: Pos2 = pos2(100.0, 100.0);

/// A floating window as the desktop keeps it.
#[derive(Default)]
pub(super) struct Child {
    /// What assistive technology reads.
    pub(super) tree: Option<TreeUpdate>,
    pub(super) outer: Option<Rect>,
    /// What the user does in the window next.
    pub(super) events: Vec<Event>,
    pub(super) is_closing: bool,
}

/// The floating windows by their titles.
pub(super) type Children = Rc<RefCell<BTreeMap<String, Child>>>;

/// The monitors that windows fill, by the ID of the window.
#[derive(Default)]
pub(super) struct Screens(pub(super) HashMap<ViewportId, usize>);

impl Plugin for Screens {
    fn debug_name(&self) -> &'static str {
        "screens"
    }

    fn input_hook(&mut self, _context: &Context, input: &mut RawInput) {
        if let Some(window) = input.viewports.get_mut(&input.viewport_id) {
            window.fullscreen = Some(self.0.contains_key(&input.viewport_id));
        }
    }

    fn output_hook(&mut self, _context: &Context, output: &mut FullOutput) {
        for (id, window) in &output.viewport_output {
            for command in &window.commands {
                if let ViewportCommand::SetMonitor(index) = command {
                    self.0.insert(*id, *index);
                } else if *command == ViewportCommand::Fullscreen(false) {
                    self.0.remove(id);
                }
            }
        }
    }
}

/// Draws a floating window, whose place is only told when that of the main window is.
fn draw_child(children: &Children, context: &Context, mut viewport: ImmediateViewport<'_>) {
    let id = viewport.ids.this;
    let title = viewport.builder.title.clone().unwrap_or_default();
    let size = viewport.builder.inner_size.unwrap();
    let position = viewport.builder.position.unwrap_or(pos2(20.0, 20.0));
    let is_placed = context.input(|input| input.viewport().outer_rect.is_some());
    let mut input = RawInput {
        viewport_id: id,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        time: Some(context.input(|input| input.time)),
        ..RawInput::default()
    };
    {
        let mut children = children.borrow_mut();
        let child = children.entry(title.clone()).or_default();
        let outer = *child
            .outer
            .get_or_insert(Rect::from_min_size(position, size));
        input.events = std::mem::take(&mut child.events);
        let mut info = ViewportInfo {
            parent: Some(viewport.ids.parent),
            native_pixels_per_point: Some(1.0),
            inner_rect: is_placed.then_some(outer),
            outer_rect: is_placed.then_some(outer),
            focused: Some(true),
            ..ViewportInfo::default()
        };
        if child.is_closing {
            info.events.push(ViewportEvent::Close);
        }
        input.viewports = [(id, info)].into_iter().collect();
    }
    let mut output = context.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
    output.textures_delta.clear();
    let mut children = children.borrow_mut();
    if let Some(child) = children.get_mut(&title) {
        child.tree = output.platform_output.accesskit_update;
    }
}

/// The main window with a desktop for floating windows.
pub(super) fn open(preferences: Preferences) -> (Window, Children) {
    open_on(preferences, Vec::new())
}

/// The main window and floating ones on a desktop with `monitors`.
pub(super) fn open_on(preferences: Preferences, monitors: Vec<Monitor>) -> (Window, Children) {
    open_with(Start {
        preferences,
        monitors,
        ..Start::default()
    })
}

/// A desktop with the given window settings and platform reports.
pub(super) fn open_with(start: Start) -> (Window, Children) {
    let children = Children::default();
    let desktop = Rc::clone(&children);
    Context::set_immediate_viewport_renderer(move |context, viewport| {
        draw_child(&desktop, context, viewport);
    });
    let mut window = start.open();
    let size = window.harness.ctx.content_rect().size();
    let input = window.harness.input_mut();
    let main = input.viewports.get_mut(&input.viewport_id).unwrap();
    let frame = Rect::from_min_size(CORNER, size);
    main.inner_rect = Some(frame);
    main.outer_rect = Some(frame);
    children.borrow_mut().clear();
    window.harness.run();
    (window, children)
}

/// A desktop that, as Wayland does, tells no window where it is.
pub(super) fn open_without_places(preferences: Preferences) -> (Window, Children) {
    let (mut window, children) = open(preferences);
    let input = window.harness.input_mut();
    let main = input.viewports.get_mut(&input.viewport_id).unwrap();
    main.inner_rect = None;
    main.outer_rect = None;
    window.harness.run();
    (window, children)
}
