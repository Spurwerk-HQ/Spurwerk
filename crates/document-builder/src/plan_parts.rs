// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A plan on several sheets of paper: an overview, then a part on each sheet.

use glam::DVec2;
use spwk_document::api::Alternative;
use spwk_document::api::Anchor;
use spwk_document::api::Argument;
use spwk_document::api::Block;
use spwk_document::api::Cutout;
use spwk_document::api::Drawing;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::Ink;
use spwk_document::api::Label;
use spwk_document::api::LineWeight;
use spwk_document::api::PageFormat;
use spwk_document::api::Shape;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

use crate::plan_document::PlanOptions;
use crate::plan_document::alternative;
use crate::plan_drawing;
use crate::plan_drawing::plan_area;
use crate::plan_scale::RATIOS;
use crate::room::NoRoom;
use crate::room::Room;
use crate::sheet::EDGE;
use crate::sheet::SCALE_BAR_ROW;
use crate::sheet::Sheet;
use crate::sheet::TEXT_GAP;
use crate::sheet::frame;
use crate::sheet::grid_step;
use crate::sheet::straight;
use crate::shown_plan::ShownPlan;
use crate::tiling::CAPTION;
use crate::tiling::OVERLAP;
use crate::tiling::Tile;
use crate::tiling::part_size;

/// Half the length of the strokes of an alignment mark, in millimetres on paper.
const ALIGNMENT_MARK: f64 = 3.0;
/// Where the marks lie along the side that two parts share.
const MARK_SHARES: [f64; 2] = [0.25, 0.75];

/// The parts `tiles` of a plan on `page`, after an overview of them.
pub(crate) fn blocks(
    project: &Project,
    shown: &ShownPlan<'_>,
    page: PageFormat,
    options: PlanOptions,
    tiles: &[Tile],
) -> Result<Vec<Block>, NoRoom> {
    let mut room = Room::for_plan();
    let mut blocks = overview(project, shown, (page, options), tiles, &mut room)?;
    let legend = shown.part_legend(project, options);
    let size = part_size(page, page.legend_rows(&legend).len());
    for tile in tiles {
        let part = shown.within(tile.area, options.scale);
        let sheet = Sheet {
            origin: DVec2::splat(EDGE),
            plan: size,
            corner: tile.area.least().with_y(tile.area.greatest().y),
            ratio: options.scale.ratio(),
        };
        let mut drawing = Drawing::new(size + 2.0 * DVec2::splat(EDGE) + DVec2::Y * SCALE_BAR_ROW);
        let mut seen = Vec::new();
        sheet.plan(project, &part, options, (&mut seen, &mut room))?;
        drawing.shapes.push(Shape::Cutout(Cutout {
            corner: sheet.origin,
            size,
            shapes: seen,
        }));
        let opposite = sheet.origin + size;
        drawing
            .shapes
            .push(frame(sheet.origin, opposite, Ink::Secondary));
        for (across, neighbour) in neighbours(tile, tiles) {
            drawing
                .shapes
                .extend(alignment_marks(size, across, neighbour));
        }
        let step = grid_step(project, options.scale);
        sheet.scale_bar(step, 0.0, &mut drawing.shapes);
        blocks.push(Block::Figure(Figure {
            content: FigureContent::Drawing(drawing),
            caption: Some(caption(tile, tiles.len())),
            alternative: Alternative::Text(part_alternative(&part, tile, tiles.len())),
        }));
        blocks.push(Block::Legend(legend.clone()));
    }
    Ok(blocks)
}

/// The whole plan on one page, with the edges and the numbers of the parts.
fn overview(
    project: &Project,
    shown: &ShownPlan<'_>,
    (page, options): (PageFormat, PlanOptions),
    tiles: &[Tile],
    room: &mut Room,
) -> Result<Vec<Block>, NoRoom> {
    let options = PlanOptions {
        scale: overview_scale(project, shown, page, options),
        ..options
    };
    let (mut drawing, sheet) = plan_drawing::draw(project, shown, page, options, room)?;
    let whole = shown.bounds(options.scale);
    for tile in tiles {
        let least = tile.cell.least().max(whole.least());
        let greatest = tile.cell.greatest().min(whole.greatest());
        let corner = sheet.place(least.with_y(greatest.y));
        let opposite = sheet.place(greatest.with_y(least.y));
        drawing.shapes.push(frame(corner, opposite, Ink::Secondary));
        let below = corner + DVec2::new(TEXT_GAP, TEXT_GAP + ALIGNMENT_MARK);
        let number = Text::Plain(tile.number.to_string());
        let label = Label::new(below, Anchor::Left, number, Ink::Primary);
        drawing.shapes.push(Shape::Label(label));
    }
    let ratio = vec![("ratio", Argument::Scale(options.scale))];
    let figure = Figure {
        content: FigureContent::Drawing(drawing),
        caption: Some(Text::Message(MessageId::new("print-plan-overview"), ratio)),
        alternative: Alternative::Text(alternative(shown, options.scale)),
    };
    Ok(vec![
        Block::Figure(figure),
        Block::Legend(shown.legend(project, options)),
    ])
}

/// The largest usual scale in which the whole plan fits below its caption, or else the exact one.
fn overview_scale(
    project: &Project,
    shown: &ShownPlan<'_>,
    page: PageFormat,
    options: PlanOptions,
) -> Scale {
    let legend = shown.legend(project, options);
    let area = plan_area(page, page.legend_rows(&legend).len()) - DVec2::Y * CAPTION;
    let needed = |scale: Scale| (shown.bounds(scale).size() / area).max_element();
    let usual = RATIOS.iter().filter_map(|ratio| Scale::new(*ratio));
    let mut fitting = usual.filter(|scale| needed(*scale) <= scale.ratio());
    fitting
        .next()
        .or_else(|| Scale::new(needed(options.scale)))
        .unwrap_or(options.scale)
}

/// The directions on paper in which another part lies beside `tile`, with its number.
fn neighbours(tile: &Tile, tiles: &[Tile]) -> impl Iterator<Item = (DVec2, usize)> {
    let ways = [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y];
    ways.into_iter().filter_map(|way| {
        let place = tile.place.steps() + way;
        let mut others = tiles.iter();
        let other = others.find(|other| other.place.steps() == place)?;
        Some((way, other.number))
    })
}

/// Crosses in the middle of the overlap towards `way`, which lie on those of the neighbour, whose
/// number stands beside the first.
fn alignment_marks(size: DVec2, way: DVec2, neighbour: usize) -> Vec<Shape> {
    let corner = DVec2::splat(EDGE);
    let middle = corner + size / 2.0 + way * (size - OVERLAP) / 2.0;
    let along = way.perp().abs();
    let places = MARK_SHARES.map(|share| middle + along * size * (share - 0.5));
    let mut shapes = Vec::new();
    for at in places {
        shapes.extend(alignment_cross(at, ALIGNMENT_MARK));
    }
    let [first, _] = places;
    let number = Text::Plain(neighbour.to_string());
    let beside = first + DVec2::new(TEXT_GAP, -TEXT_GAP);
    let label = Label::new(beside, Anchor::Left, number, Ink::Primary);
    shapes.push(Shape::Label(label));
    shapes
}

/// A cross whose strokes reach this far from its middle.
pub(crate) fn alignment_cross(at: DVec2, reach: f64) -> [Shape; 2] {
    [DVec2::X, DVec2::Y].map(|stroke| {
        let half = stroke * reach;
        straight(at - half, at + half, Ink::Primary, LineWeight::Fine)
    })
}

fn caption(tile: &Tile, count: usize) -> Text {
    let place = |place: u32| usize::try_from(place).map_or(tile.number, |place| place + 1);
    let arguments = vec![
        ("number", Argument::Count(tile.number)),
        ("parts", Argument::Count(count)),
        ("row", Argument::Count(place(tile.place.row))),
        ("column", Argument::Count(place(tile.place.column))),
    ];
    Text::Message(MessageId::new("print-plan-part"), arguments)
}

/// What stands for a part, with the words that are written on it.
fn part_alternative(part: &ShownPlan<'_>, tile: &Tile, count: usize) -> Text {
    let mut arguments = vec![
        ("number", Argument::Count(tile.number)),
        ("parts", Argument::Count(count)),
        ("count", Argument::Count(part.piece_count())),
    ];
    let words = part.words();
    if words.is_empty() {
        let id = MessageId::new("print-plan-part-alternative");
        return Text::Message(id, arguments);
    }
    arguments.push(("texts", Argument::Text(words.join("; "))));
    let id = MessageId::new("print-plan-part-alternative-with-texts");
    Text::Message(id, arguments)
}

#[cfg(test)]
mod tests;
