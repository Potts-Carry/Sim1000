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
        let at = LatLon::new(lat_deg, lon_deg);
        let written = written(at, PositionFormat::Minutes);
        assert_eq!(written.map(|line| line.concat()), expected);
    }
}

#[test]
fn it_has_tenths_of_seconds_in_the_other_format() {
    for (lat_deg, lon_deg, expected) in [
        (
            37.822,
            -97.413_333,
            ["N37\u{b0}49'19.2\"", "W097\u{b0}24'48.0\""],
        ),
        // Never sixty seconds and never sixty minutes.
        (
            -38.999_99,
            0.016_666,
            ["S39\u{b0}00'00.0\"", "E000\u{b0}01'00.0\""],
        ),
    ] {
        let at = LatLon::new(lat_deg, lon_deg);
        let written = written(at, PositionFormat::Seconds);
        assert_eq!(written.map(|line| line.concat()), expected);
    }
}
