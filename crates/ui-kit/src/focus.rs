// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the keyboard focus is and when it shows (design system 05 §4, 13 §4).

use std::collections::HashMap;
use std::mem;

use eframe::egui::Context;
use eframe::egui::CornerRadius;
use eframe::egui::Event;
use eframe::egui::EventFilter;
use eframe::egui::FocusDirection;
use eframe::egui::Id;
use eframe::egui::Memory;
use eframe::egui::Plugin;
use eframe::egui::RawInput;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::ViewportId;
use eframe::egui::accesskit::Action;
use flieder_egui::ViewTheme;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

/// The keys that an open list or menu keeps for itself.
pub(crate) const ALL_KEYS: EventFilter = EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};

/// Follows whether the user moves the focus with the keyboard or with the pointer, and gives the
/// focus back once a dialog is gone.
#[derive(Debug, Default)]
struct FocusKeeper {
    visible: bool,
    windows: HashMap<ViewportId, WindowFocus>,
}

/// What each window has to know about its focus.
#[derive(Debug, Default)]
struct WindowFocus {
    return_to: Option<Return>,
    /// The focused element that was brought into view.
    revealed: Option<Id>,
}

/// An element that gets the focus back.
#[derive(Clone, Copy, Debug)]
struct Return {
    id: Id,
    /// The passes left in which it can take the focus.
    passes: u8,
}

impl Return {
    /// The passes that egui needs to let go of a modal layer, and one to spare. An element that
    /// has not taken the focus by then is gone or unavailable.
    const PASSES: u8 = 3;

    const fn new(id: Id) -> Self {
        Self {
            id,
            passes: Self::PASSES,
        }
    }
}

impl Plugin for FocusKeeper {
    fn debug_name(&self) -> &'static str {
        "focus-keeper"
    }

    fn input_hook(&mut self, _context: &Context, input: &mut RawInput) {
        for event in &input.events {
            if let Event::PointerButton { pressed: true, .. } = event {
                self.visible = false;
            } else if moves_focus(event) {
                self.visible = true;
            }
        }
    }

    /// egui takes the focus from everything below a modal layer until the pass after the layer
    /// was last shown, so the request is made again until the element keeps the focus.
    fn on_end_pass(&mut self, ui: &mut Ui) {
        let window = self.windows.entry(ui.viewport_id()).or_default();
        if focused(ui).is_none() {
            window.revealed = None;
        }
        let Some(wanted) = window.return_to.take() else {
            return;
        };
        if focused(ui).is_none()
            && let Some(passes) = wanted.passes.checked_sub(1)
        {
            window.return_to = Some(Return { passes, ..wanted });
            ui.memory_mut(|memory| memory.request_focus(wanted.id));
            ui.request_repaint();
        }
    }
}

/// Whether `event` comes from the keyboard or from assistive technology.
fn moves_focus(event: &Event) -> bool {
    if let Event::AccessKitActionRequest(request) = event {
        return request.action == Action::Focus;
    }
    matches!(event, Event::Key { pressed: true, .. })
}

/// Starts to follow how the user moves the focus in `context`.
pub(crate) fn install(context: &Context) {
    if context.plugin_opt::<FocusKeeper>().is_none() {
        flieder_egui::appearance::install(context);
        context.add_plugin(FocusKeeper::default());
    }
}

/// The element that has the focus.
pub(crate) fn focused(ui: &Ui) -> Option<Id> {
    ui.memory(Memory::focused)
}

/// Whether the focused element shows the focus indicator.
#[must_use]
pub fn is_visible(context: &Context) -> bool {
    context
        .plugin_opt::<FocusKeeper>()
        .is_some_and(|plugin| plugin.lock().visible)
}

/// Gives the focus back to the element that had it before a dialog or a menu opened.
pub(crate) fn return_to(context: &Context, id: Option<Id>) {
    if let Some(plugin) = context.plugin_opt::<FocusKeeper>() {
        let mut keeper = plugin.lock();
        keeper
            .windows
            .entry(context.viewport_id())
            .or_default()
            .return_to = id.map(Return::new);
    }
}

/// Leaves an element that is about to go, for the one that had the focus before.
pub(crate) fn return_to_or_drop(ui: &Ui, origin: Option<Id>) {
    let focused = focused(ui);
    if let Some(focused) = focused {
        ui.memory_mut(|memory| memory.surrender_focus(focused));
    }
    return_to(ui, origin);
}

/// Moves the focus to a part of a component that handles the arrow keys itself.
pub(crate) fn move_to(ui: &Ui, id: Id) {
    ui.memory_mut(|memory| {
        memory.request_focus(id);
        memory.move_focus(FocusDirection::None);
    });
}

/// Moves the focus to the element `id` and shows it there, as if the keyboard had led to it.
pub(crate) fn go_to(context: &Context, id: Id) {
    return_to(context, Some(id));
    if let Some(plugin) = context.plugin_opt::<FocusKeeper>() {
        plugin.lock().visible = true;
    }
    context.memory_mut(|memory| memory.request_focus(id));
}

/// Keeps `keys` for the focused element `id` instead of letting egui move the focus with them.
pub fn hold(ui: &Ui, id: Id, keys: EventFilter) {
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, keys));
}

/// Commits a focused editor when an assistive click toggles another field.
pub(crate) fn leave_other_field(ui: &Ui, field: &Response) {
    if let Some(active) = focused(ui).and_then(|key| ui.ctx().read_response(key))
        && field.layer_id == active.layer_id
        && !field.rect.contains_rect(active.rect)
    {
        active.surrender_focus();
        ui.ctx().request_repaint();
    }
}

/// Reveals the shared control and its outer keyboard focus ring.
pub(crate) fn reveal_input(ui: &Ui, response: &Response) {
    if response.has_focus() {
        reveal(ui, ViewTheme::focus_rect(response));
    }
}

/// Reveals the focused control within an explicitly identified field.
pub(crate) fn reveal_field(ui: &Ui, id: Id) {
    if let Some(focus) = focused(ui).and_then(|key| ui.ctx().read_response(key))
        && let Some(field) = ui.ctx().read_response(id)
        && field.layer_id == focus.layer_id
        && field.rect.contains_rect(focus.rect)
    {
        reveal(ui, focus.rect);
    }
}

/// Scrolls to the focused element at `rect` once after it got the focus.
fn reveal(ui: &Ui, rect: Rect) {
    let focused = focused(ui);
    let Some(plugin) = ui.plugin_opt::<FocusKeeper>() else {
        return;
    };
    let mut keeper = plugin.lock();
    let window = keeper.windows.entry(ui.viewport_id()).or_default();
    let before = mem::replace(&mut window.revealed, focused);
    drop(keeper);
    if before != focused {
        ui.scroll_to_rect(rect, None);
    }
}

/// Whether the element that has the focus lies in `rect`.
fn holds_focus(ui: &Ui, rect: Rect) -> bool {
    let focused = focused(ui).and_then(|id| ui.read_response(id));
    focused.is_some_and(|response| rect.contains(response.rect.center()))
}

/// Draws the focus indicator around `rect`, over whatever clips the element, and brings the
/// element into view.
pub fn paint_ring(ui: &Ui, kit: &Kit, rect: Rect) {
    let ring = kit.stroke(LengthToken::StrokeFocus, ColourToken::FocusRing);
    let inner = kit.stroke(LengthToken::StrokeControl, ColourToken::FocusInner);
    let reach = inner.width + ring.width;
    if kit.pose().is_none() || holds_focus(ui, rect) {
        reveal(ui, rect.expand(reach));
    }
    let mut painter = ui.painter().clone();
    painter.set_clip_rect(ui.clip_rect().expand(reach));
    let square = CornerRadius::ZERO;
    painter.rect_stroke(rect, square, inner, StrokeKind::Outside);
    painter.rect_stroke(rect.expand(inner.width), square, ring, StrokeKind::Outside);
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use eframe::egui::Sense;
    use eframe::egui::Vec2;
    use egui_kittest::Harness;

    use super::*;

    #[test]
    fn a_focus_whose_element_is_gone_is_given_up() {
        let mut harness = Harness::builder().build_ui(|ui| {
            install(ui);
            let first = ui.allocate_response(Vec2::splat(20.0), Sense::click());
            if ui.input(|input| input.key_pressed(Key::A)) {
                return_to(ui, Some(Id::unique("gone")));
            }
            if ui.input(|input| input.key_pressed(Key::B)) {
                return_to(ui, Some(first.id));
            }
        });
        harness.key_press(Key::A);
        harness.run();
        assert_eq!(harness.ctx.memory(Memory::focused), None);
        harness.key_press(Key::B);
        harness.run();
        assert!(harness.ctx.memory(Memory::focused).is_some());
    }

    #[test]
    fn a_focus_whose_element_became_unavailable_is_given_up() {
        let mut harness = Harness::builder().build_ui(|ui| {
            install(ui);
            ui.disable();
            let button = ui.allocate_response(Vec2::splat(20.0), Sense::click());
            if ui.input(|input| input.key_pressed(Key::A)) {
                return_to(ui, Some(button.id));
            }
        });
        harness.key_press(Key::A);
        harness.run();
        assert_eq!(harness.ctx.memory(Memory::focused), None);
    }
}
