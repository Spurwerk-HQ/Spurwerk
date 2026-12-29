// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Elements that open a menu or a list, as assistive technology sees and uses them.

use eframe::egui::Response;
use eframe::egui::Ui;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::HasPopup;

/// Tells what `element` opens and whether that is open.
pub(crate) fn expose(ui: &Ui, element: &Response, popup: HasPopup, is_open: bool) {
    let action = toggling(is_open);
    ui.accesskit_node_builder(element.id, |node| {
        node.set_has_popup(popup);
        node.set_expanded(is_open);
        node.add_action(action);
    });
}

/// Whether the user opens or closes what belongs to `element`.
///
/// UI Automation offers such an element no click, only to expand and to collapse it.
pub(crate) fn is_toggled(ui: &Ui, element: &Response, is_open: bool) -> bool {
    let is_asked = || {
        let action = toggling(is_open);
        ui.input(|input| input.has_accesskit_action_request(element.id, action))
    };
    element.clicked() || is_asked()
}

/// What assistive technology asks for to change the state.
const fn toggling(is_open: bool) -> Action {
    if is_open {
        Action::Collapse
    } else {
        Action::Expand
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Event;
    use eframe::egui::Id;
    use eframe::egui::Role;
    use eframe::egui::accesskit::ActionRequest;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;
    use spwk_ports_platform::api::Menu;

    use super::*;
    use crate::drop_down::DropDown;
    use crate::menu_bar::MenuBar;
    use crate::menu_button::MenuButton;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    fn window() -> Harness<'static, ()> {
        let menus = [crate::menu_bar::tests::file_menu()];
        let more = Menu {
            title: "More".to_owned(),
            entries: Vec::new(),
        };
        harness(Platform::Windows, (), move |ui, kit, ()| {
            MenuBar::new("bar", "Menu bar", &menus, "Explain", "Close").show(ui, kit);
            let id = Id::unique("more");
            MenuButton { id, menu: &more }.show(ui, kit);
            DropDown::new("choice", "Choice", &["One", "Two"]).show(ui, kit, 0);
        })
    }

    fn is_open(harness: &Harness<'_, ()>, role: Role, label: &str) -> Option<bool> {
        let element = harness.get_by_role_and_label(role, label);
        element.accesskit_node().data().is_expanded()
    }

    fn ask(harness: &mut Harness<'_, ()>, role: Role, label: &str, action: Action) {
        let element = harness.get_by_role_and_label(role, label);
        let (target_node, target_tree) = element.accesskit_node().locate();
        let request = ActionRequest {
            action,
            target_tree,
            target_node,
            data: None,
        };
        let events = &mut harness.input_mut().events;
        events.push(Event::AccessKitActionRequest(request));
        harness.run();
    }

    #[test]
    fn assistive_activation_toggles_the_menu_title() {
        let mut window = window();
        let role = Role::MenuItem;
        assert_eq!(is_open(&window, role, "File"), Some(false));
        for expanded in [true, false] {
            ask(&mut window, role, "File", Action::Click);
            assert_eq!(is_open(&window, role, "File"), Some(expanded));
            assert_eq!(window.query_by_role(Role::Menu).is_some(), expanded);
        }
    }

    #[test]
    fn assistive_technology_expands_and_collapses() {
        for (role, label) in [(Role::Button, "More"), (Role::ComboBox, "Choice")] {
            let mut window = window();
            assert_eq!(is_open(&window, role, label), Some(false), "{label}");
            ask(&mut window, role, label, Action::Collapse);
            assert_eq!(is_open(&window, role, label), Some(false), "{label}");
            ask(&mut window, role, label, Action::Expand);
            assert_eq!(is_open(&window, role, label), Some(true), "{label}");
            ask(&mut window, role, label, Action::Expand);
            assert_eq!(is_open(&window, role, label), Some(true), "{label}");
            ask(&mut window, role, label, Action::Collapse);
            assert_eq!(is_open(&window, role, label), Some(false), "{label}");
        }
    }
}
