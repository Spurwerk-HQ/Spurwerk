// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The heights and the grades over the track (design system 14 §5).

use std::sync::Arc;

use eframe::egui::Galley;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Vec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;
use spwk_track::api::EndpointRef;
use spwk_track::api::Heights;
use spwk_track::api::Rise;
use spwk_track::api::TrackPlan;

use crate::drawn_plan::DrawnPlan;
use crate::drawn_plan::Placed;
use crate::grade_text::signed_grade;
use crate::marks::Marks;

/// What the labels tell and in which words.
#[derive(Clone, Copy)]
pub(crate) struct HeightTexts<'a> {
    pub(crate) track: &'a TrackPlan,
    pub(crate) heights: &'a Heights,
    pub(crate) translator: &'a Translator,
    pub(crate) lengths: LengthUnit,
}

/// Labels that do not cover each other.
struct Labels<'a, 'b> {
    marks: &'a Marks<'b>,
    taken: Vec<Rect>,
}

/// A label before it has its place.
struct Label {
    text: Arc<Galley>,
    /// The way in which the grade is read.
    arrow: Option<Vec2>,
}

impl Marks<'_> {
    /// Writes heights and grades beside the track in `seen`. Where there is no room for all, set
    /// heights go before grades and grades before heights that follow from others.
    pub(crate) fn heights(&self, plan: &DrawnPlan, texts: HeightTexts<'_>, seen: Bounds) {
        if texts.heights.is_empty() {
            return;
        }
        let mut pieces: Vec<_> = plan.near(seen).collect();
        pieces.sort_unstable_by_key(|placed| placed.drawn.piece.id);
        let (set, others): (Vec<_>, Vec<_>) = pieces
            .iter()
            .flat_map(|placed| ends(placed, texts.track))
            .partition(|end| end.is_set);
        let mut labels = Labels {
            marks: self,
            taken: Vec::new(),
        };
        for end in set {
            labels.height(end, texts);
        }
        for placed in &pieces {
            for rise in texts.heights.rises(&placed.drawn.piece) {
                labels.grade(placed, rise, texts);
            }
        }
        for end in others {
            labels.height(end, texts);
        }
    }
}

/// An end of a piece that gets a label.
#[derive(Clone, Copy)]
struct LabelledEnd {
    end: EndpointRef,
    pose: Pose,
    /// Half the width of the track in millimetres.
    half_width: f64,
    is_set: bool,
}

/// The ends of a piece, of two joined ones at the same height only the first.
fn ends(placed: &Placed, track: &TrackPlan) -> Vec<LabelledEnd> {
    let piece = &placed.drawn.piece;
    let set = |end: EndpointRef| track.piece(end.piece)?.heights.get(&end.index).copied();
    let ends = piece.endpoints().filter_map(|(index, pose)| {
        let end = EndpointRef {
            piece: piece.id,
            index,
        };
        let own = set(end);
        let partner = track.connected(end).filter(|partner| *partner < end);
        let is_told = partner.is_some_and(|partner| own.is_none() || set(partner) == own);
        (!is_told).then_some(LabelledEnd {
            end,
            pose,
            half_width: placed.half_width(),
            is_set: own.is_some(),
        })
    });
    ends.collect()
}

impl Labels<'_, '_> {
    fn height(&mut self, end: LabelledEnd, texts: HeightTexts<'_>) {
        let Some(height) = texts.heights.at(end.end) else {
            return;
        };
        let colour = if end.is_set {
            ColourToken::TextPrimary
        } else {
            ColourToken::TextSecondary
        };
        let text = texts.translator.length_with_unit(height, texts.lengths);
        let label = self.label(text, colour, None);
        self.place(label, end.pose, end.half_width);
    }

    /// The grade at the middle of the way, read to the right on the screen, or upwards.
    fn grade(&mut self, placed: &Placed, rise: Rise, texts: HeightTexts<'_>) {
        let Some((middle, length)) = middle(placed, rise) else {
            return;
        };
        let marks = self.marks;
        let at = marks.camera.to_screen(middle.position, marks.view);
        if !marks.view.contains(at) {
            return;
        }
        let tangent = middle.tangent();
        let is_backwards = tangent.x < 0.0 || (tangent.x.abs() <= f64::EPSILON && tangent.y < 0.0);
        let (pose, grade) = if is_backwards {
            (middle.reversed(), rise.grade.reversed())
        } else {
            (middle, rise.grade)
        };
        let tangent = pose.tangent().as_vec2();
        let arrow = Vec2::new(tangent.x, -tangent.y);
        let text = signed_grade(grade, texts.translator);
        let label = self.label(text, ColourToken::TextPrimary, Some(arrow));
        let is_long = length.millimetres() * marks.camera.scale >= f64::from(label.size(marks).x);
        if is_long {
            // On the other side than the heights of ends that look the same way.
            self.place(label, pose.reversed(), placed.half_width());
        }
    }

    fn label(&self, text: String, colour: ColourToken, arrow: Option<Vec2>) -> Label {
        let font = self.marks.kit.font(TextToken::NumberCaption);
        let colour = self.marks.kit.colour(colour);
        Label {
            text: self.marks.painter.layout_no_wrap(text, font, colour),
            arrow,
        }
    }

    /// Draws `label` to the left of `pose`, unless another one is in the way.
    fn place(&mut self, label: Label, pose: Pose, half_width: f64) {
        let marks = self.marks;
        let left = pose.left().as_vec2();
        let aside = Vec2::new(left.x, -left.y);
        let size = label.size(marks);
        let gap = marks.kit.length(LengthToken::Space1);
        let half = aside.abs().dot(size / 2.0);
        let edge = pose.shifted(Length::from_millimetres(half_width)).position;
        let edge = marks.camera.to_screen(edge, marks.view);
        let place = Rect::from_center_size(edge + aside * (gap + half), size);
        let is_free = !self.taken.iter().any(|taken| taken.intersects(place));
        if is_free && marks.view.intersects(place) {
            label.paint(marks, place);
            self.taken.push(place);
        }
    }
}

impl Label {
    /// The side of the square for the arrow and its distance from the text.
    fn arrow_room(&self, marks: &Marks<'_>) -> f32 {
        let room = marks.kit.length(LengthToken::SizeIconSmall);
        let gap = marks.kit.length(LengthToken::Space1);
        self.arrow.map_or(0.0, |_| room + gap)
    }

    fn size(&self, marks: &Marks<'_>) -> Vec2 {
        self.text.size() + Vec2::new(self.arrow_room(marks), 0.0)
    }

    fn paint(self, marks: &Marks<'_>, place: Rect) {
        let ground = marks.kit.colour(ColourToken::CanvasBackground);
        marks.painter.rect_filled(place, 0.0, ground);
        if let Some(way) = self.arrow {
            let length = marks.kit.length(LengthToken::SizeIconSmall);
            let middle = Pos2::new(place.left() + length / 2.0, place.center().y);
            let stroke = marks
                .kit
                .stroke(LengthToken::StrokeControl, ColourToken::TextPrimary);
            let start = middle - way * (length / 2.0);
            marks.painter.arrow(start, way * length, stroke);
        }
        let corner = place.min + Vec2::new(self.arrow_room(marks), 0.0);
        marks.painter.galley(corner, self.text, ground);
    }
}

/// The middle of the way of `rise` through a piece and the length of the way.
fn middle(placed: &Placed, rise: Rise) -> Option<(Pose, Length)> {
    let piece = &placed.drawn.piece;
    let ends = rise.ends.map(Some);
    let mut routes = piece.geometry.as_deref()?.routes();
    let forth = |from, to| [from, to] == ends;
    let route =
        routes.find(|route| forth(route.from(), route.to()) || forth(route.to(), route.from()))?;
    let length = route.length();
    let mut left = length / 2.0;
    let mut curves = route.curves().iter();
    let at_middle = curves.find_map(|curve: &Curve| {
        if left <= curve.length() {
            return Some(curve.pose_at(left));
        }
        left = left - curve.length();
        None
    });
    let pose = piece.placement.pose(at_middle?);
    let is_forth = forth(route.from(), route.to());
    Some((if is_forth { pose } else { pose.reversed() }, length))
}
