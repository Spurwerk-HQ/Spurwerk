// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Comparisons of the pages with reference images.
//!
//! They run on Windows, whose software renderer is part of the system. `UPDATE_SNAPSHOTS=1` writes
//! new references, each of which a person looks at.

use eframe::egui_wgpu::RendererOptions;
use egui_kittest::wgpu::WgpuTestRenderer;
use egui_kittest::wgpu::create_render_state;
use egui_kittest::wgpu::default_wgpu_setup;
use spwk_testkit::api::draw_alone;
use spwk_theme::api::HIGH_CONTRAST_DARK;
use spwk_theme::api::HIGH_CONTRAST_LIGHT;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Theme;

use super::*;

/// The page in `theme`, as wide as a window and as high as it needs.
fn compare(page: Page, theme: &str) {
    draw_alone(|| draw(page, theme));
}

fn draw(page: Page, theme: &str) {
    let (name, height) = match page {
        Page::Controls => ("controls", 2100.0),
        Page::Fields => ("fields", 1900.0),
        Page::Containers => ("containers", 2600.0),
        Page::Plan => ("plan", 720.0),
        Page::Throttle => ("throttle", 1240.0),
        Page::Safety => ("safety", 1700.0),
        Page::ControlPanel => ("control-panel", 700.0),
        Page::Tokens => ("tokens", 4000.0),
    };
    let state = create_render_state(default_wgpu_setup(), RendererOptions::PREDICTABLE);
    spwk_ui_canvas::api::install(&state);
    let kit = Kit::new(bundled(theme), Platform::Windows);
    let builder = builder(Vec2::new(900.0, height), &kit)
        .renderer(WgpuTestRenderer::from_render_state(state));
    let mut harness = open_with(builder, page, kit, "en-GB");
    harness.snapshot(format!("{name}-{theme}"));
}

/// The bundled theme with this ID.
fn bundled(id: &str) -> Theme {
    let default = spwk_theme::api::default_theme().unwrap();
    let others = spwk_theme::api::bundled_themes(&default).unwrap();
    let mut all = std::iter::once(default).chain(others);
    let theme: InstalledTheme = all.find(|theme| theme.id() == id).unwrap();
    theme.theme().clone()
}

/// A test for each page in each theme whose look is compared.
macro_rules! looks {
    ($($module:ident: $page:expr;)*) => {
        $(mod $module {
            use super::*;

            #[test]
            fn dark() {
                compare($page, spwk_theme::api::default_theme().unwrap().id());
            }

            #[test]
            fn high_contrast_dark() {
                compare($page, HIGH_CONTRAST_DARK);
            }

            #[test]
            fn high_contrast_light() {
                compare($page, HIGH_CONTRAST_LIGHT);
            }
        })*
    };
}

looks! {
    controls: Page::Controls;
    fields: Page::Fields;
    containers: Page::Containers;
    plan: Page::Plan;
    throttle: Page::Throttle;
    safety: Page::Safety;
    control_panel: Page::ControlPanel;
    tokens: Page::Tokens;
}
