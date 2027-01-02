// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Integrals along a curve.

use glam::DVec2;

/// Half the nodes of the Gauss-Legendre rule with eight points on -1 to 1, each with its weight.
/// The other half are their mirror images.
const NODES: [(f64, f64); 4] = [
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];

/// The integral of `integrand` from `start` to `end`, summed over `parts` equal intervals.
pub(crate) fn integral(
    start: f64,
    end: f64,
    parts: u32,
    integrand: impl Fn(f64) -> DVec2,
) -> DVec2 {
    let half = (end - start) / (2.0 * f64::from(parts));
    (0..parts)
        .map(|part| {
            let middle = half.mul_add(2.0_f64.mul_add(f64::from(part), 1.0), start);
            NODES
                .iter()
                .map(|(node, weight)| {
                    let distance = half * node;
                    (integrand(middle - distance) + integrand(middle + distance)) * *weight
                })
                .sum::<DVec2>()
                * half
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrates_powers_and_waves() {
        let result = integral(0.0, 2.0, 4, |x| DVec2::new(x.powi(7), x.cos()));
        assert!((result.x - 32.0).abs() < 1e-12);
        assert!((result.y - 2.0_f64.sin()).abs() < 1e-14);
    }
}
