// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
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
