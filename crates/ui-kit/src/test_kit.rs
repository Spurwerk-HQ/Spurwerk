// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the tests of the components share.

use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::os::OperatingSystem;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use spwk_theme::api::ColourToken;

use crate::kit::Kit;
use crate::platform::Platform;

const SIZE: Vec2 = Vec2::new(480.0, 360.0);

/// Every platform whose conventions the components follow.
pub(crate) const PLATFORMS: [Platform; 3] = [Platform::Windows, Platform::MacOs, Platform::Linux];

/// A kit with the default theme.
pub(crate) fn kit(platform: Platform) -> Kit {
    Kit::new(spwk_theme::api::dark().unwrap(), platform)
}

/// Shows `content` in a window of its own, with the state that it may change.
pub(crate) fn harness<'a, State: 'a>(
    platform: Platform,
    state: State,
    content: impl FnMut(&mut Ui, &Kit, &mut State) + 'a,
) -> Harness<'a, State> {
    harness_with(kit(platform), state, content)
}

/// Like [`harness`], drawn with `kit`.
pub(crate) fn harness_with<'a, State: 'a>(
    kit: Kit,
    state: State,
    mut content: impl FnMut(&mut Ui, &Kit, &mut State) + 'a,
) -> Harness<'a, State> {
    let installed = kit.clone();
    let os = match kit.platform() {
        Platform::Windows => OperatingSystem::Windows,
        Platform::MacOs => OperatingSystem::Mac,
        Platform::Linux => OperatingSystem::Nix,
    };
    Harness::builder()
        .with_size(SIZE)
        .with_os(os)
        .with_context_setup(move |context| installed.install(context, &[]))
        .build_ui_state(
            move |ui, state| {
                let ground = kit.colour(ColourToken::SurfacePanel);
                ui.painter().rect_filled(ui.content_rect(), 0.0, ground);
                content(ui, &kit, state);
            },
            state,
        )
}

/// The name of the element that has the focus.
pub(crate) fn focused<State>(harness: &Harness<'_, State>) -> Option<String> {
    let tree = harness.root();
    let mut nodes = tree.children_recursive();
    let focused = nodes.find(|node| node.accesskit_node().is_focused())?;
    focused.accesskit_node().label()
}
