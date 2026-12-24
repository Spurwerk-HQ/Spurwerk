// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Paper.

use glam::DVec2;
use spwk_shared_kernel::api::Length;

/// The free edge on every side, which every common printer can leave.
const MARGIN: Length = Length::from_millimetres(15.0);

/// What the title block takes at the lower margin.
const TITLE_BLOCK: Length = Length::from_millimetres(12.0);
/// What a title on one line and the spaces between the blocks take.
const TITLE: Length = Length::from_millimetres(14.0);

/// The least share of the height that a figure gets above a long legend.
const LEAST_FIGURE: f64 = 0.5;

/// The width of a column of a legend.
pub const LEGEND_COLUMN: Length = Length::from_millimetres(60.0);
/// The height of a row of a legend.
pub const LEGEND_ROW: Length = Length::from_millimetres(5.0);
/// Width and height in millimetres of the sample in an entry of a legend.
pub const LEGEND_SAMPLE: DVec2 = DVec2::from_array([8.0, 3.0]);

/// A size of paper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Paper {
    /// 210 mm × 297 mm.
    #[default]
    A4,
    /// 297 mm × 420 mm.
    A3,
    /// 420 mm × 594 mm.
    A2,
    /// 594 mm × 841 mm.
    A1,
    /// 8.5 in × 11 in.
    Letter,
}

impl Paper {
    /// Every size, the usual one first.
    pub const ALL: [Self; 5] = [Self::A4, Self::A3, Self::A2, Self::A1, Self::Letter];

    /// The name, which is the same in every language.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::A2 => "A2",
            Self::A1 => "A1",
            Self::Letter => "Letter",
        }
    }

    /// The shorter and the longer side.
    fn sides(self) -> [Length; 2] {
        let millimetres = |short, long| {
            [
                Length::from_millimetres(short),
                Length::from_millimetres(long),
            ]
        };
        match self {
            Self::A4 => millimetres(210.0, 297.0),
            Self::A3 => millimetres(297.0, 420.0),
            Self::A2 => millimetres(420.0, 594.0),
            Self::A1 => millimetres(594.0, 841.0),
            Self::Letter => [Length::from_inches(8.5), Length::from_inches(11.0)],
        }
    }
}

/// How the paper is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// The longer side is upright.
    #[default]
    Portrait,
    /// The longer side is level.
    Landscape,
}

/// The paper of a document.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PageFormat {
    /// Its size.
    pub paper: Paper,
    /// How it is held.
    pub orientation: Orientation,
}

impl PageFormat {
    /// Width and height in millimetres.
    #[must_use]
    pub fn size(self) -> DVec2 {
        let [short, long] = self.paper.sides().map(Length::millimetres);
        match self.orientation {
            Orientation::Portrait => DVec2::from((short, long)),
            Orientation::Landscape => DVec2::from((long, short)),
        }
    }

    /// The free edge on every side.
    #[must_use]
    pub const fn margin(self) -> Length {
        MARGIN
    }

    /// Width and height in millimetres between the margins and above the title block.
    #[must_use]
    pub fn content_size(self) -> DVec2 {
        let margins = 2.0 * DVec2::splat(MARGIN.millimetres());
        self.size() - margins - DVec2::Y * TITLE_BLOCK.millimetres()
    }

    /// How many entries of a legend stand side by side.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Every paper has room for a small number of columns."
    )]
    pub fn legend_columns(self) -> usize {
        (self.content_size().x / LEGEND_COLUMN.millimetres()) as usize
    }

    /// Width and height in millimetres of a figure that shares its page with a title on one line
    /// and a legend with this many entries, unless the legend is very long.
    #[must_use]
    pub fn figure_size(self, legend_entries: usize) -> DVec2 {
        let content = self.content_size();
        let rows = legend_entries.div_ceil(self.legend_columns());
        let rows = u32::try_from(rows).map_or(f64::INFINITY, f64::from);
        let legend = rows * LEGEND_ROW.millimetres();
        let height = content.y - TITLE.millimetres() - legend;
        content.with_y(height.max(content.y * LEAST_FIGURE))
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2Swizzles as _;

    use super::*;

    #[test]
    fn a_legend_takes_room_from_the_figure_but_not_too_much() {
        let page = PageFormat::default();
        assert_eq!(page.legend_columns(), 3);
        let height = |entries| page.figure_size(entries).y;
        assert!(height(0) > height(1));
        assert_eq!(height(1).total_cmp(&height(3)), std::cmp::Ordering::Equal);
        assert!(height(3) > height(4));
        assert!(height(5_000) >= page.content_size().y / 2.0);
    }

    #[test]
    fn landscape_turns_the_paper() {
        for paper in Paper::ALL {
            let size = |orientation| PageFormat { paper, orientation }.size();
            let upright = size(Orientation::Portrait);
            assert!(upright.x < upright.y, "{paper:?}");
            assert_eq!(size(Orientation::Landscape), upright.yx(), "{paper:?}");
        }
    }
}
