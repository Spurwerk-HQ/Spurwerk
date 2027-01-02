// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the tests of the components share.

use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::os::OperatingSystem;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::InputCapabilities;
use spwk_theme::api::Colour;
use spwk_theme::api::ColourToken;
use spwk_theme::api::SystemColours;

use crate::kit::Kit;
use crate::platform::Platform;

const SIZE: Vec2 = Vec2::new(480.0, 360.0);

/// Every platform whose conventions the components follow.
pub(crate) const PLATFORMS: [Platform; 3] = [Platform::Windows, Platform::MacOs, Platform::Linux];

/// A kit with the default theme.
pub(crate) fn kit(platform: Platform) -> Kit {
    Kit::new(spwk_theme::api::dark().unwrap(), platform)
}

/// A window with a confirmed touch device.
pub(crate) fn touch_kit() -> Kit {
    kit(Platform::Windows).with_control_size(ControlSize::Automatic, InputCapabilities::Touch)
}

/// A platform contrast theme for a chosen background and highlight.
pub(crate) fn system_contrast(window: Colour, highlight: Colour) -> Kit {
    let [black, white] = [0x00, 0xFF].map(|tone| Colour::opaque(tone, tone, tone));
    let colours = SystemColours {
        window,
        window_text: white,
        hot_light: white,
        grey_text: white,
        highlight,
        highlight_text: black,
        button_face: black,
        button_text: white,
    };
    let default = spwk_theme::api::default_theme().unwrap();
    let bundled = spwk_theme::api::bundled_themes(&default).unwrap();
    let find = |id| bundled.iter().find(|one| one.id() == id).unwrap();
    let [dark, light] = ["high-contrast-dark", "high-contrast-light"].map(find);
    let theme = spwk_theme::api::system_contrast(&colours, dark, light)
        .unwrap()
        .theme;
    Kit::new(theme, Platform::Windows)
}

/// Shows `content` in a window of its own, with the state that it may change.
pub(crate) fn harness<'a, State: 'a>(
    platform: Platform,
    state: State,
    content: impl FnMut(&mut Ui, &Kit, &mut State) + 'a,
) -> Harness<'a, State> {
    harness_with(kit(platform), state, content)
}

/// Shows the components with the settings of `kit`.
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
        .with_context_setup(move |context| installed.install(context))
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

#[test]
fn the_stop_keeps_its_target_and_gets_a_contrast_surface_on_mid_grey() {
    use crate::kit::screen_colour;
    use eframe::egui::Shape;

    let draw = |grey| {
        let window = Colour::opaque(grey, grey, grey);
        let kit = system_contrast(window, Colour::opaque(0, 0, 0));
        let ink = kit.colour(ColourToken::SafetyStopFill);
        let plate = kit.theme().safety_surface(ColourToken::SafetyStopFill);
        let mut harness = harness_with(kit, (), |ui, kit, ()| {
            let _ =
                crate::emergency_stop_control::EmergencyStopControl::new("Stop", "Stopped", "Esc")
                    .show(ui, kit);
        });
        harness.run();
        let rectangles = harness.output().shapes.iter().filter_map(|shape| {
            let Shape::Rect(rect) = &shape.shape else {
                return None;
            };
            Some(rect)
        });
        let fill = |colour| rectangles.clone().find(|r| r.fill == colour).unwrap().rect;
        let foreground = fill(ink);
        if let Some(plate) = plate {
            let surface = fill(screen_colour(plate));
            assert!(surface.contains_rect(foreground));
            assert!(surface.width() > foreground.width());
            assert!(surface.height() > foreground.height());
            surface
        } else {
            foreground
        }
    };
    assert_eq!(draw(0), draw(127));
}
