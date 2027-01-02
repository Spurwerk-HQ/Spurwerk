// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lines with a pattern on the screen.

use eframe::egui::Pos2;
use eframe::egui::Rect;

/// The dashes along the line through `points` that can be seen in `view`, or `None` if there are
/// more than `most`.
///
/// `pattern` holds the lengths of dashes and gaps in turn in points, each above 0. A dash around a
/// corner comes as one part on each side of it. Drawn as a path and not as a line segment, whose
/// ends egui moves to whole pixels, even a dot keeps its size.
#[must_use]
pub fn dashes(points: &[Pos2], pattern: &[f32], view: Rect, most: usize) -> Option<Vec<[Pos2; 2]>> {
    let pattern: Vec<_> = pattern.iter().copied().map(f64::from).collect();
    let period: f64 = pattern.iter().sum();
    let mut dashes = Vec::new();
    // Where the part begins on the whole line.
    let mut start = 0.0;
    for part in points.windows(2) {
        let [from, to] = part else {
            continue;
        };
        let length = f64::from(from.distance(*to));
        if let Some([first, last]) = seen_share(*from, *to, view) {
            let [first, last] = [first, last].map(|share| start + f64::from(share) * length);
            let mut repeated = (first / period).floor() * period;
            while repeated < last {
                let mut at = repeated;
                for lengths in pattern.chunks(2) {
                    let end = at + lengths.first().copied().unwrap_or_default();
                    let seen = [at.max(first), end.min(last)];
                    if seen[0] < seen[1] {
                        if dashes.len() == most {
                            return None;
                        }
                        dashes.push(seen.map(|place| along(*from, *to, (place - start) / length)));
                    }
                    at += lengths.iter().sum::<f64>();
                }
                repeated += period;
            }
        }
        start += length;
    }
    Some(dashes)
}

fn along(from: Pos2, to: Pos2, share: f64) -> Pos2 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a share of a line on the screen needs no more digits"
    )]
    let share = share as f32;
    from.lerp(to, share)
}

/// The shares of the line between which it can lie in `view`, or `None` if it never does.
fn seen_share(from: Pos2, to: Pos2, view: Rect) -> Option<[f32; 2]> {
    let way = to - from;
    let sides = [
        (way.x, view.left() - from.x, view.right() - from.x),
        (way.y, view.top() - from.y, view.bottom() - from.y),
    ];
    let mut share = [0.0_f32, 1.0_f32];
    for (way, least, most) in sides {
        if way == 0.0 {
            if least > 0.0 || most < 0.0 {
                return None;
            }
            continue;
        }
        let [one, other] = [least / way, most / way];
        let [first, last] = share;
        share = [first.max(one.min(other)), last.min(one.max(other))];
    }
    let [first, last] = share;
    (first < last).then_some(share)
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;

    const VIEW: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(100.0, 100.0),
    };

    #[test]
    fn the_pattern_goes_on_around_a_corner() {
        let points = [pos2(10.0, 10.0), pos2(14.0, 10.0), pos2(14.0, 20.0)];
        let expected = [
            [pos2(10.0, 10.0), pos2(13.0, 10.0)],
            [pos2(14.0, 11.0), pos2(14.0, 14.0)],
            [pos2(14.0, 16.0), pos2(14.0, 19.0)],
        ];
        let seen = dashes(&points, &[3.0, 2.0], VIEW, expected.len());
        let seen = seen.unwrap();
        assert_eq!(seen.len(), expected.len());
        for (seen, expected) in seen
            .into_iter()
            .flatten()
            .zip(expected.into_iter().flatten())
        {
            assert!(seen.distance(expected) < 1e-4, "{seen} is not {expected}");
        }
    }

    #[test]
    fn only_what_is_seen_has_dashes() {
        let points = [pos2(-1e6, 50.0), pos2(1e6, 50.0)];
        let seen = dashes(&points, &[3.0, 2.0], VIEW, 22).unwrap();
        assert_eq!(dashes(&points, &[3.0, 2.0], VIEW, seen.len() - 1), None);
        assert!((18..=22).contains(&seen.len()), "{}", seen.len());
        let beside = [pos2(-10.0, 200.0), pos2(10.0, 200.0)];
        assert_eq!(dashes(&beside, &[3.0, 2.0], VIEW, 0), Some(Vec::new()));
    }
}
