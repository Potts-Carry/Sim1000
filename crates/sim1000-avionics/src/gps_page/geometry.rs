// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How well the satellites stand to find a place by them.

use avionics_base::readings::{Bearing, Degrees};

/// What is not known at first has a variance like this one, beside that of a range, which is 1.
const NOTHING_KNOWN: f64 = 1e6;
/// The page has no more room: requirement SYS-124.
const MOST: f64 = 9.95;

/// The dilution of the place over the ground by satellites in these directions: the root of the two variances of the
/// place when each range has one of 1. With `height_held` the height is known without them. None: there are too few, or
/// they stand too close together.
///
/// Each satellite makes what is known of north, east, down and the clock of the receiver better, one after the other.
pub(super) fn dilution(
    satellites: impl Iterator<Item = (Bearing, Degrees)>,
    height_held: bool,
) -> Option<f64> {
    let of_height = if height_held { 0.0 } else { NOTHING_KNOWN };
    let mut known = [
        [NOTHING_KNOWN, 0.0, 0.0, 0.0],
        [0.0, NOTHING_KNOWN, 0.0, 0.0],
        [0.0, 0.0, of_height, 0.0],
        [0.0, 0.0, 0.0, NOTHING_KNOWN],
    ];
    for (Bearing(azimuth), Degrees(elevation)) in satellites {
        let (up, level) = libm::sincos(elevation.to_radians());
        let (east, north) = libm::sincos(azimuth.to_radians());
        let toward = [level * north, level * east, -up, 1.0];
        let gain = known.map(|row| along(row, toward));
        let spread = 1.0 + along(gain, toward);
        for (row, by) in known.iter_mut().zip(gain) {
            for (one, other) in row.iter_mut().zip(gain) {
                *one -= by * other / spread;
            }
        }
    }
    let [[north, ..], [_, east, ..], ..] = known;
    let dilution = libm::sqrt(north + east);
    (dilution < MOST).then_some(dilution)
}

fn along(one: [f64; 4], other: [f64; 4]) -> f64 {
    one.iter().zip(other).map(|(one, other)| one * other).sum()
}

#[cfg(test)]
mod tests;
