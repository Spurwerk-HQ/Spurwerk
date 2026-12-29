// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A per-context mask for shared actions, drawn in the host's semantic colour.

use eframe::egui::emath::Rot2;
use eframe::egui::{
    Color32, Id, Mesh, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2, pos2,
};
use flieder_egui::icons::{Icon, IconSize};

use crate::mark::Mark;

fn shared(mark: Mark) -> Option<Icon> {
    match mark {
        Mark::Check => Some(Icon::Confirm),
        Mark::Expand => Some(Icon::Expand),
        Mark::Search => Some(Icon::Search),
        Mark::Close => Some(Icon::Close),
        Mark::More => Some(Icon::MoreActions),
        Mark::Radio
        | Mark::EmergencyStop
        | Mark::Power
        | Mark::Unknown
        | Mark::Error
        | Mark::Warning
        | Mark::Information => None,
    }
}

/// Keeps one mask at the current display scale for each logical artwork size.
fn mask(painter: &Painter, icon: Icon, side: f32) -> Result<TextureHandle, String> {
    let context = painter.ctx();
    let key = Id::unique(("spwk.outline", icon, side.to_bits()));
    let pixels = side * painter.pixels_per_point();
    if let Some(texture) = context.data(|data| data.get_temp::<TextureHandle>(key))
        && (texture.resolution_vec2().x - pixels.round()).abs() < f32::EPSILON
    {
        return Ok(texture);
    }
    let mask = icon.rasterize(IconSize::Large, pixels / crate::mark::GRID)?;
    let texture = context.load_texture(format!("spwk.{icon:?}"), mask, TextureOptions::LINEAR);
    context.data_mut(|data| data.insert_temp(key, texture.clone()));
    Ok(texture)
}

/// Returns false for local symbols or unavailable masks so the caller paints its vector path.
pub(crate) fn paint(
    painter: &Painter,
    mark: Mark,
    centre: Pos2,
    side: f32,
    turn: Rot2,
    ink: Color32,
) -> bool {
    let Some(icon) = shared(mark) else {
        return false;
    };
    let Ok(texture) = mask(painter, icon, side) else {
        return false;
    };
    let mut mesh = Mesh::with_texture(texture.id());
    let bounds = Rect::from_center_size(centre, Vec2::splat(side));
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    mesh.add_rect_with_uv(bounds, uv, ink);
    mesh.rotate(turn, centre);
    painter.add(mesh);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Shape;
    use spwk_theme::api::ColourToken;
    use spwk_theme::api::LengthToken;

    use crate::mark;
    use crate::platform::Platform;
    use crate::test_kit;

    #[test]
    fn shared_actions_use_nonempty_masks_at_each_display_scale() {
        for mark in [
            Mark::Check,
            Mark::Expand,
            Mark::More,
            Mark::Search,
            Mark::Close,
        ] {
            let icon = shared(mark).expect("shared outline");
            for (scale, pixels) in [(1.0, 16), (1.5, 24), (2.0, 32)] {
                let image = icon
                    .rasterize(IconSize::Small, scale)
                    .expect("rasterised outline");
                assert_eq!(image.resolution(), [pixels, pixels], "{mark:?} {scale}");
                assert!(image.pixels().iter().any(|pixel| pixel.a() > 0));
            }
        }
        assert!(shared(Mark::EmergencyStop).is_none());
        assert!(shared(Mark::Power).is_none());
        assert!(shared(Mark::Error).is_none());
        assert!(shared(Mark::Unknown).is_none());
        assert!(shared(Mark::Radio).is_none());
    }

    #[test]
    fn the_host_keeps_the_ink_turn_and_bounds_of_the_outline() {
        let kit = test_kit::kit(Platform::Windows);
        let side = kit.length(LengthToken::SizeIconSmall);
        let ink = kit.colour(ColourToken::TextLink);
        let mut harness = test_kit::harness_with(kit, (), move |ui, kit, ()| {
            let (_, rect) = ui.allocate_space(Vec2::splat(side));
            mark::paint_turned(
                ui.painter(),
                kit,
                rect,
                Mark::Expand,
                ink,
                std::f32::consts::FRAC_PI_2,
            );
        });
        harness.run();
        assert!(harness.output().shapes.iter().any(|shape| {
            let Shape::Mesh(mesh) = &shape.shape else {
                return false;
            };
            let bounds = mesh.calc_bounds();
            mesh.vertices.iter().all(|v| v.color == ink)
                && mesh
                    .vertices
                    .first()
                    .is_some_and(|v| v.pos.x > bounds.center().x)
                && (bounds.width() - side).abs() < 0.001
        }));
    }
}
