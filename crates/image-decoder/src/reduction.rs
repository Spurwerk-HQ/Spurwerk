// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Making an image smaller while its pixels come in.

/// Red, green, blue and opacity.
pub(crate) const CHANNELS: usize = 4;

/// The averages of square boxes of pixels, which are added in any order.
pub(crate) struct Reduction {
    /// The number of columns and rows of the whole image.
    size: [usize; 2],
    /// The number of columns and of rows in a box.
    step: usize,
    /// The number of boxes beside each other and below each other.
    boxes: [usize; 2],
    sums: Vec<[u64; CHANNELS]>,
}

impl Reduction {
    /// A reduction of an image of this size to at most `side` columns and rows.
    pub(crate) fn new(width: usize, height: usize, side: usize) -> Self {
        let step = width.max(height).div_ceil(side.max(1)).max(1);
        let boxes = [width.div_ceil(step), height.div_ceil(step)];
        Self {
            size: [width, height],
            step,
            boxes,
            sums: vec![[0; CHANNELS]; boxes[0] * boxes[1]],
        }
    }

    /// Adds the pixel in this column and row.
    pub(crate) fn add(&mut self, x: usize, y: usize, pixel: [u8; CHANNELS]) {
        let place = y / self.step * self.boxes[0] + x / self.step;
        if let Some(sums) = self.sums.get_mut(place) {
            for (sum, value) in sums.iter_mut().zip(pixel) {
                *sum += u64::from(value);
            }
        }
    }

    /// The number of columns and rows and the average of each box, by rows.
    pub(crate) fn finish(self) -> ([usize; 2], Vec<[u8; CHANNELS]>) {
        let Self {
            size,
            step,
            boxes: [width, height],
            sums,
        } = self;
        // The last boxes may reach over the edge.
        let extent = |place: usize, whole: usize| step.min(whole - place * step);
        let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let averages = places.zip(sums).map(|((x, y), sums)| {
            let count = extent(x, size[0]) * extent(y, size[1]);
            let count = u64::try_from(count).unwrap_or(u64::MAX);
            sums.map(|sum| u8::try_from(sum / count).unwrap_or(u8::MAX))
        });
        ([width, height], averages.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_at_the_edge_averages_what_it_holds() {
        let mut reduction = Reduction::new(5, 3, 3);
        for (x, y) in (0..5).flat_map(|x| (0..3).map(move |y| (x, y))) {
            let value = u8::try_from(10 * x + y).unwrap();
            reduction.add(x, y, [value, 0, 0, u8::MAX]);
        }
        let (size, pixels) = reduction.finish();
        assert_eq!(size, [3, 2]);
        let red: Vec<_> = pixels.iter().map(|[red, ..]| *red).collect();
        assert_eq!(red, [5, 25, 40, 7, 27, 42]);
        assert!(pixels.iter().all(|pixel| pixel[3] == u8::MAX));
    }
}
