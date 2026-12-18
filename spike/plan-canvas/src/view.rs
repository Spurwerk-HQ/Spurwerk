// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Per-frame work on the CPU: culling, level of detail, labels and hit-testing through R*-trees.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke};
use eframe::egui_wgpu;
use rstar::primitives::{GeomWithData, Rectangle};
use rstar::{AABB, RTree};

use crate::geom::{Aabb, distance_to_polyline};
use crate::gpu::{CanvasCallback, FrameDraw, Lod, Slot};
use crate::layout::{GAUGE, Layout, ObjectKind, PieceKind};
use crate::tess::{SLEEPER_PITCH, TileMesh, piece_bounds};

/// Rails closer than this on screen draw as one centre line (design system 14 §5), in dip.
const RAIL_GAP_MIN_DIP: f64 = 3.0;
/// Sleepers appear from this zoom on, in dip per millimetre.
const SLEEPER_SCALE: f64 = 0.75;
/// Object and turnout labels appear from this zoom on, in dip per millimetre.
const LABEL_SCALE: f64 = 0.8;
/// Every piece is labelled from this zoom on, in dip per millimetre.
const PIECE_LABEL_SCALE: f64 = 2.0;
const GRID_MINOR_MM: f64 = 50.0;
/// Grid dots closer than this are left out (design system 14 §2), in dip.
const GRID_MIN_DIP: f64 = 8.0;
/// Half length and half width of a sleeper.
const SLEEPER_HALF: [f32; 2] = [1.3, 15.0];
/// Hit-test radius around the pointer, in dip.
const HIT_DIP: f64 = 6.0;

/// The view onto the plan; `scale` is in dip per millimetre.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub centre: [f64; 2],
    pub scale: f64,
}

type Entry = GeomWithData<Rectangle<[f64; 2]>, usize>;

struct TileInfo {
    origin: [f64; 2],
    bounds: Aabb,
    centre_indices: u64,
    rail_indices: u64,
    symbol_indices: u64,
    sleepers: u64,
}

/// What one frame drew.
#[derive(Default, Clone, Copy)]
pub struct FrameStats {
    pub tiles: u32,
    pub indices: u64,
    pub sleepers: u64,
    pub labels: u32,
    pub shapes: u32,
    pub hovered: bool,
}

/// CPU-side view data: tile summaries, R*-trees and flattened lines for hit-testing.
pub struct PlanView {
    tiles: Vec<TileInfo>,
    pieces: RTree<Entry>,
    objects: RTree<Entry>,
    /// Per piece, per segment: centre line, left rail, right rail.
    lines: Vec<Vec<[Vec<[f64; 2]>; 3]>>,
    piece_names: Vec<(String, PieceKind, [f64; 2])>,
    object_labels: Vec<(String, ObjectKind, [f64; 2])>,
    levels: Vec<usize>,
}

fn rect_entry(b: &Aabb, data: usize) -> Entry {
    GeomWithData::new(Rectangle::from_corners(b.min, b.max), data)
}

impl PlanView {
    pub fn new(layout: &Layout, tiles: &[TileMesh]) -> Self {
        let tiles = tiles
            .iter()
            .map(|t| TileInfo {
                origin: t.origin,
                bounds: t.bounds,
                centre_indices: t.centre.indices.len() as u64,
                rail_indices: t.rails.indices.len() as u64,
                symbol_indices: t.symbols.indices.len() as u64,
                sleepers: t.sleepers.len() as u64,
            })
            .collect();
        let pieces = RTree::bulk_load(
            layout
                .pieces
                .iter()
                .enumerate()
                .map(|(i, p)| rect_entry(&piece_bounds(p).grown(GAUGE), i))
                .collect(),
        );
        let lines = layout
            .pieces
            .iter()
            .map(|p| {
                p.segments
                    .iter()
                    .map(|s| {
                        [
                            s.flatten(0.2),
                            s.offset(GAUGE / 2.0).flatten(0.05),
                            s.offset(-GAUGE / 2.0).flatten(0.05),
                        ]
                    })
                    .collect()
            })
            .collect();
        let piece_names = layout
            .pieces
            .iter()
            .map(|p| {
                let s = p.segments[0];
                let at = s.pose_at(s.length() * 0.5).shifted(14.0).point();
                (p.name.clone(), p.kind, at)
            })
            .collect();
        let object_labels: Vec<(String, ObjectKind, [f64; 2])> = layout
            .objects
            .iter()
            .map(|o| {
                let s = layout.pieces[o.piece].segments[0];
                let lateral = match o.kind {
                    ObjectKind::Signal | ObjectKind::Feeder => -48.0,
                    ObjectKind::FeedbackSection => -34.0,
                    ObjectKind::Block => 40.0,
                };
                let at = s.pose_at(s.length() * 0.5).shifted(lateral).point();
                (o.name.clone(), o.kind, at)
            })
            .collect();
        let objects = RTree::bulk_load(
            object_labels
                .iter()
                .enumerate()
                .map(|(i, (_, _, at))| {
                    let b = Aabb { min: *at, max: *at };
                    rect_entry(&b.grown(20.0), i)
                })
                .collect(),
        );
        Self {
            tiles,
            pieces,
            objects,
            lines,
            piece_names,
            object_labels,
            levels: layout.pieces.iter().map(|p| p.level).collect(),
        }
    }

    pub fn lod(scale: f64) -> Lod {
        if GAUGE * scale < RAIL_GAP_MIN_DIP {
            Lod::CentreLines
        } else if scale < SLEEPER_SCALE {
            Lod::Rails
        } else {
            Lod::RailsAndSleepers
        }
    }

    /// Paints the canvas into `rect`; `retained` chooses retained buffers over egui shapes.
    pub fn show(
        &self,
        ui: &egui::Ui,
        rect: Rect,
        cam: &Camera,
        pointer: Option<Pos2>,
        retained: bool,
        srgb: bool,
    ) -> (FrameStats, Lod) {
        let ppp = ui.ctx().pixels_per_point();
        let s = cam.scale;
        let s_px = s * ppp as f64;
        let [cx, cy] = cam.centre;
        let half = [
            rect.width() as f64 / (2.0 * s),
            rect.height() as f64 / (2.0 * s),
        ];
        let view = Aabb {
            min: [cx - half[0], cy - half[1]],
            max: [cx + half[0], cy + half[1]],
        };
        let lod = Self::lod(s);
        let mut stats = FrameStats::default();

        let half_viewport = [rect.width() * ppp / 2.0, rect.height() * ppp / 2.0];
        let major = GRID_MINOR_MM * 5.0;
        let mut slots = vec![Slot {
            scale: s_px as f32,
            srgb_target: f32::from(u8::from(srgb)),
            half_viewport,
            grid_phase_mm: [cx.rem_euclid(major) as f32, cy.rem_euclid(major) as f32],
            canvas_centre_px: [rect.center().x * ppp, rect.center().y * ppp],
            grid_minor_mm: GRID_MINOR_MM as f32,
            grid_minor_on: f32::from(u8::from(GRID_MINOR_MM * s >= GRID_MIN_DIP)),
            grid_major_on: f32::from(u8::from(major * s >= GRID_MIN_DIP)),
            ..Slot::default()
        }];
        let mut drawn = Vec::new();
        let margin = 4.0 / s + f64::from(SLEEPER_HALF[1]);
        for (i, t) in self.tiles.iter().enumerate() {
            if !t.bounds.grown(margin).intersects(&view) {
                continue;
            }
            drawn.push((i as u32, slots.len() as u32));
            slots.push(Slot {
                offset_px: [
                    ((t.origin[0] - cx) * s_px) as f32,
                    ((t.origin[1] - cy) * s_px) as f32,
                ],
                scale: s_px as f32,
                srgb_target: f32::from(u8::from(srgb)),
                half_viewport,
                sleeper_half: SLEEPER_HALF,
                ..Slot::default()
            });
            stats.tiles += 1;
            stats.indices += t.symbol_indices;
            if retained {
                stats.indices += match lod {
                    Lod::CentreLines => t.centre_indices,
                    _ => t.rail_indices,
                };
                if lod == Lod::RailsAndSleepers {
                    stats.sleepers += t.sleepers;
                }
            }
        }
        let painter = ui.painter_at(rect);
        painter.add(egui_wgpu::Callback::new_paint_callback(
            rect,
            CanvasCallback(FrameDraw {
                slots,
                tiles: drawn,
                lod,
                retained_tracks: retained,
            }),
        ));

        let to_screen = |p: [f64; 2]| {
            Pos2::new(
                (rect.center().x as f64 + (p[0] - cx) * s) as f32,
                (rect.center().y as f64 - (p[1] - cy) * s) as f32,
            )
        };
        let env = AABB::from_corners(view.min, view.max);
        if !retained {
            stats.shapes = self.egui_tracks(&painter, env, lod, s, &to_screen);
        }
        if s >= LABEL_SCALE {
            let font = FontId::proportional(11.0);
            for e in self.objects.locate_in_envelope_intersecting(env) {
                let (name, kind, at) = &self.object_labels[e.data];
                let colour = match kind {
                    ObjectKind::Signal => Color32::from_rgb(0xf4, 0x5b, 0x5b),
                    ObjectKind::Feeder => Color32::from_rgb(0xf2, 0x8c, 0x28),
                    ObjectKind::FeedbackSection => Color32::from_rgb(0x9a, 0xa0, 0xa6),
                    ObjectKind::Block => Color32::from_rgb(0x7f, 0xb2, 0xff),
                };
                painter.text(
                    to_screen(*at),
                    Align2::CENTER_CENTER,
                    name,
                    font.clone(),
                    colour,
                );
                stats.labels += 1;
            }
            for e in self.pieces.locate_in_envelope_intersecting(env) {
                let (name, kind, at) = &self.piece_names[e.data];
                if *kind == PieceKind::Turnout || s >= PIECE_LABEL_SCALE {
                    let colour = Color32::from_rgb(0xe6, 0xe6, 0xe6);
                    painter.text(
                        to_screen(*at),
                        Align2::CENTER_CENTER,
                        name,
                        font.clone(),
                        colour,
                    );
                    stats.labels += 1;
                }
            }
        }
        if let Some(p) = pointer.filter(|p| rect.contains(*p)) {
            let m = [
                cx + (p.x - rect.center().x) as f64 / s,
                cy - (p.y - rect.center().y) as f64 / s,
            ];
            stats.hovered = self.highlight(&painter, m, HIT_DIP / s, &to_screen);
        }
        (stats, lod)
    }

    /// Outlines the piece nearest to `m` within `tolerance`; returns whether one was found.
    fn highlight(
        &self,
        painter: &egui::Painter,
        m: [f64; 2],
        tolerance: f64,
        to_screen: &dyn Fn([f64; 2]) -> Pos2,
    ) -> bool {
        let env = AABB::from_corners(
            [m[0] - tolerance, m[1] - tolerance],
            [m[0] + tolerance, m[1] + tolerance],
        );
        let best = self
            .pieces
            .locate_in_envelope_intersecting(env)
            .map(|e| {
                let d = self.lines[e.data]
                    .iter()
                    .map(|l| distance_to_polyline(m, &l[0]))
                    .fold(f64::INFINITY, f64::min);
                (e.data, d)
            })
            .filter(|(_, d)| *d <= tolerance + GAUGE / 2.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((piece, _)) = best else {
            return false;
        };
        for l in &self.lines[piece] {
            let points = l[0].iter().map(|p| to_screen(*p)).collect();
            painter.add(Shape::line(
                points,
                Stroke::new(3.0, Color32::from_rgb(0x4e, 0xa1, 0xff)),
            ));
        }
        true
    }

    /// Draws the visible tracks as egui shapes, tessellated by egui in every frame.
    fn egui_tracks(
        &self,
        painter: &egui::Painter,
        env: AABB<[f64; 2]>,
        lod: Lod,
        s: f64,
        to_screen: &dyn Fn([f64; 2]) -> Pos2,
    ) -> u32 {
        let mut shapes = 0;
        let rail_width = (1.0 * s).max(1.0) as f32;
        for e in self.pieces.locate_in_envelope_intersecting(env) {
            let colour = level_colour(self.levels[e.data]);
            for l in &self.lines[e.data] {
                let line = |pts: &Vec<[f64; 2]>| pts.iter().map(|p| to_screen(*p)).collect();
                if lod == Lod::CentreLines {
                    painter.add(Shape::line(line(&l[0]), Stroke::new(1.5, colour)));
                    shapes += 1;
                    continue;
                }
                if lod == Lod::RailsAndSleepers {
                    shapes += sleepers(painter, &l[0], s, to_screen);
                }
                let a = Color32::from_rgb(0xf2, 0x8c, 0x28);
                let b = Color32::from_rgb(0x2e, 0xc4, 0xc4);
                painter.add(Shape::line(line(&l[1]), Stroke::new(rail_width, a)));
                painter.add(Shape::line(line(&l[2]), Stroke::new(rail_width, b)));
                shapes += 2;
            }
        }
        shapes
    }
}

/// Sleepers along a flattened centre line, one egui line segment each.
fn sleepers(
    painter: &egui::Painter,
    centre: &[[f64; 2]],
    s: f64,
    to_screen: &dyn Fn([f64; 2]) -> Pos2,
) -> u32 {
    let mut count = 0;
    let mut carry = SLEEPER_PITCH / 2.0;
    let width = (2.0 * f64::from(SLEEPER_HALF[0]) * s) as f32;
    let half = f64::from(SLEEPER_HALF[1]);
    for w in centre.windows(2) {
        let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let (ux, uy) = (d[0] / len, d[1] / len);
        let mut t = carry;
        while t < len {
            let c = [w[0][0] + ux * t, w[0][1] + uy * t];
            let a = to_screen([c[0] - uy * half, c[1] + ux * half]);
            let b = to_screen([c[0] + uy * half, c[1] - ux * half]);
            painter.line_segment(
                [a, b],
                Stroke::new(width, Color32::from_rgb(0x5a, 0x4b, 0x3c)),
            );
            count += 1;
            t += SLEEPER_PITCH;
        }
        carry = t - len;
    }
    count
}

fn level_colour(level: usize) -> Color32 {
    const COLOURS: [Color32; 4] = [
        Color32::from_rgb(0xe6, 0xe6, 0xe6),
        Color32::from_rgb(0xc8, 0xb4, 0xff),
        Color32::from_rgb(0x9f, 0xd3, 0xa8),
        Color32::from_rgb(0xf0, 0xc6, 0x74),
    ];
    COLOURS[level % COLOURS.len()]
}
