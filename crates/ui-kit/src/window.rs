// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window itself, as assistive technology reads it (design system 12 §1).

use eframe::egui::Context;

/// Gives the window's node the title of the window, in every pass.
pub fn name_window(context: &Context, title: &str) {
    let window = eframe::egui::accesskit_root_id();
    context.accesskit_node_builder(window, |node| node.set_label(title));
}

/// Whether a screen reader or another assistive technology reads the window in this pass.
#[must_use]
pub fn has_assistive_technology(context: &Context) -> bool {
    let window = eframe::egui::accesskit_root_id();
    context.accesskit_node_builder(window, |_| ()).is_some()
}

#[cfg(test)]
mod tests {
    use eframe::egui::accesskit::Role;
    use egui_kittest::kittest::NodeT;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    #[test]
    fn the_window_has_its_title_as_its_name() {
        let harness = harness(Platform::Windows, (), |ui, _, ()| {
            name_window(ui, "Spurwerk");
        });
        let window = harness.root();
        let window = window.accesskit_node();
        assert_eq!(window.role(), Role::Window);
        assert_eq!(window.label().as_deref(), Some("Spurwerk"));
    }

    #[test]
    fn a_window_that_is_read_has_assistive_technology() {
        let harness = harness(Platform::Windows, false, |ui, _, is_read| {
            *is_read = has_assistive_technology(ui);
        });
        assert!(harness.state());
    }
}
