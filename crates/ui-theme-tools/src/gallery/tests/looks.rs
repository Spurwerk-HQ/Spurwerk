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

use super::*;

/// The page in `theme`, as wide as a window and as high as it needs.
fn compare(page: Page, theme: &str) {
    draw_alone(|| draw(page, theme));
}

fn dimensions(page: Page) -> (&'static str, f32) {
    match page {
        Page::Controls => ("controls", 3520.0),
        Page::Fields => ("fields", 2260.0),
        Page::Containers => ("containers", 3320.0),
        Page::Plan => ("plan", 1020.0),
        Page::Throttle => ("throttle", 1880.0),
        Page::Safety => ("safety", 1700.0),
        Page::ControlPanel => ("control-panel", 860.0),
        Page::Tokens => ("tokens", 5350.0),
    }
}

fn assert_page_fits(harness: &Harness<'_, Bench>) {
    let bottom = harness
        .query_all_by_role(Role::TabPanel)
        .map(|node| node.accesskit_node().bounding_box().unwrap().y1)
        .reduce(f64::max)
        .unwrap();
    let close = harness.get_by_role_and_label(Role::Button, "Close");
    let limit = close.accesskit_node().bounding_box().unwrap().y0;
    assert!(
        bottom < limit,
        "Page ends at {bottom}, Close starts at {limit}"
    );
}

fn draw(page: Page, theme: &str) {
    let (name, height) = dimensions(page);
    let state = create_render_state(default_wgpu_setup(), RendererOptions::PREDICTABLE);
    spwk_ui_canvas::api::install(&state);
    let builder = Harness::builder()
        .with_size(Vec2::new(900.0, height))
        .renderer(WgpuTestRenderer::from_render_state(state));
    let mut harness = open_with(builder, page, &bundled(theme), "en-GB");
    assert_page_fits(&harness);
    harness.snapshot(format!("{name}-{theme}"));
}

/// The bundled theme with this ID.
fn bundled(id: &str) -> InstalledTheme {
    let default = spwk_theme::api::default_theme().unwrap();
    let others = spwk_theme::api::bundled_themes(&default).unwrap();
    let mut all = std::iter::once(default).chain(others);
    all.find(|theme| theme.id() == id).unwrap()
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
