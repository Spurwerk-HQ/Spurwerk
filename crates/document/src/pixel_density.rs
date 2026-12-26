// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How many pixels a page has as a picture.

use glam::DVec2;

use crate::page::PageFormat;

/// The most pixels of a picture, which every common viewer opens.
const MAX_PIXELS: f64 = 40_000_000.0;
const MILLIMETRES_PER_METRE: f64 = 1_000.0;

/// How sharp a page is as a picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PixelDensity {
    /// 300 pixels per inch, at which print looks sharp.
    #[default]
    Print,
    /// 150 pixels per inch, for a small file that can still be printed.
    Draft,
    /// 96 pixels per inch, the size of the paper on a common screen.
    Screen,
}

impl PixelDensity {
    /// Every density, the sharpest first.
    pub const ALL: [Self; 3] = [Self::Print, Self::Draft, Self::Screen];

    /// The pixels per metre of `page`; fewer than the density says on paper so large that the
    /// picture would pass 40 million pixels.
    #[must_use]
    pub fn per_metre(self, page: PageFormat) -> u32 {
        let wanted = match self {
            Self::Print => 11_811,
            Self::Draft => 5_906,
            Self::Screen => 3_780,
        };
        let metres = page.size() / MILLIMETRES_PER_METRE;
        let most = (MAX_PIXELS / metres.element_product()).sqrt();
        whole(most.floor()).min(wanted)
    }

    /// The width and the height of `page` in pixels.
    #[must_use]
    pub fn size(self, page: PageFormat) -> [u32; 2] {
        let per_millimetre = f64::from(self.per_metre(page)) / MILLIMETRES_PER_METRE;
        DVec2::to_array(&(page.size() * per_millimetre)).map(whole)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast ends at the limits of the type"
)]
fn whole(count: f64) -> u32 {
    count.round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::Orientation;
    use crate::page::Paper;

    #[test]
    fn a_page_has_the_pixels_of_its_paper() {
        let page = PageFormat {
            paper: Paper::A4,
            orientation: Orientation::Landscape,
        };
        let sizes = PixelDensity::ALL.map(|density| density.size(page));
        assert_eq!(sizes, [[3_508, 2_480], [1_754, 1_240], [1_123, 794]]);
    }

    #[test]
    fn no_picture_passes_the_limit() {
        for paper in Paper::ALL {
            let page = PageFormat {
                paper,
                orientation: Orientation::Portrait,
            };
            let sizes = PixelDensity::ALL.map(|density| density.size(page));
            for [width, height] in sizes {
                // Rounding to whole pixels may add half a row and half a column.
                let pixels = f64::from(width - 1) * f64::from(height - 1);
                assert!(pixels <= MAX_PIXELS, "{paper:?}: {width} × {height}");
            }
            let [print, draft, screen] = sizes.map(|[width, _]| width);
            assert!(print > draft && draft > screen, "{paper:?}");
        }
    }
}
