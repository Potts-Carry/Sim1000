// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;

use super::*;

/// The middle of the year 2026, in seconds since 1970.
const THEN_S: f64 = 1_782_864_000.0;

/// [2: SYS-476] [2: SYS-476 failure]
#[test]
fn the_satellites_are_told_of_a_place_on_the_earth() {
    let asked = Asked {
        at: LatLon::new(38.0, -97.0),
        unix_s: THEN_S,
    };
    let outlook = foresee(asked).unwrap();
    assert_eq!(outlook.asked, asked);
    let protection = outlook.place.unwrap().protection.unwrap();
    assert!((1.0..1_800.0).contains(&protection.across.0));
    let nowhere = Asked {
        at: LatLon::new(98.0, -97.0),
        ..asked
    };
    assert_eq!(foresee(nowhere), None);
}
