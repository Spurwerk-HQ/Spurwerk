// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Paper.

use glam::DVec2;
use spwk_shared_kernel::api::Length;

/// The free edge on every side of a technical sheet.
const MARGIN: Length = Length::from_millimetres(15.0);

/// The free edge around prose and tables.
pub(crate) const PROSE_MARGIN: Length = Length::from_millimetres(20.0);

/// A fixed document edition, independent of the application appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Edition {
    /// The screen default.
    #[default]
    Dark,
    /// The paper default.
    Light,
    /// The dark edition with increased contrast.
    DarkContrast,
    /// The light edition with increased contrast.
    LightContrast,
}

impl Edition {
    /// The initial choice when preparing a document for paper.
    pub const PAPER: Self = Self::Light;

    /// All fixed editions in display order.
    pub const ALL: [Self; 4] = [
        Self::Dark,
        Self::PAPER,
        Self::DarkContrast,
        Self::LightContrast,
    ];
}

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

    /// The free edge reserved for technical drawings.
    #[must_use]
    pub const fn margin(self) -> Length {
        MARGIN
    }

    /// Width and height in millimetres between the margins and above the title block.
    #[must_use]
    pub fn content_size(self) -> DVec2 {
        self.within(MARGIN)
    }

    pub(crate) fn within(self, margin: Length) -> DVec2 {
        let margins = 2.0 * DVec2::splat(margin.millimetres());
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
    /// and a legend with this many rows, unless the legend is very long.
    #[must_use]
    pub fn figure_size(self, legend_rows: usize) -> DVec2 {
        let content = self.content_size();
        let rows = u32::try_from(legend_rows).map_or(f64::INFINITY, f64::from);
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
        let height = |rows| page.figure_size(rows).y;
        assert!(height(0) > height(1));
        assert!(height(1) > height(2));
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
