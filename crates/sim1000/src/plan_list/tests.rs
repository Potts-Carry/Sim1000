// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::altitude_entry::CrossingAltitude;

use super::*;

#[test]
fn a_distance_has_tenths_below_a_hundred() {
    for (nm, shown) in [
        (0.0, "0.0"),
        (99.94, "99.9"),
        (99.96, "100"),
        (242.4, "242"),
    ] {
        assert_eq!(distance(nm), shown);
    }
}

/// A field a little below the sea lies at nought.
#[test]
fn an_altitude_of_nought_has_no_sign() {
    for (ft, shown) in [(-0.4, "0"), (-3.0, "-3"), (0.0, "0"), (2_999.6, "3000")] {
        let written = altitude::written(CrossingAltitude::Feet(ft));
        assert_eq!(written, (shown.to_owned(), "FT"));
    }
}
