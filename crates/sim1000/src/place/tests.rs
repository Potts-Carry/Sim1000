// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

#[test]
fn a_place_has_degrees_and_hundredths_of_minutes() {
    for (lat_deg, lon_deg, expected) in [
        (37.822, -97.413_333, ["N37\u{b0}49.32'", "W097\u{b0}24.80'"]),
        (-5.5, 7.0, ["S05\u{b0}30.00'", "E007\u{b0}00.00'"]),
        // Never sixty minutes.
        (
            38.999_99,
            -179.999_99,
            ["N39\u{b0}00.00'", "W180\u{b0}00.00'"],
        ),
        (0.0, 0.0, ["N00\u{b0}00.00'", "E000\u{b0}00.00'"]),
    ] {
        let written = written(LatLon::new(lat_deg, lon_deg));
        assert_eq!(written.map(|line| line.concat()), expected);
    }
}
