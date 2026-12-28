// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// That of a beacon, and one of the military above all others, fit into none.
///
/// [2: CNS-066 invalid]
#[test]
fn only_what_a_radio_can_be_tuned_to_can_be_loaded() {
    let kind = |khz| LoadWindow::of(khz).map(|window| window.kind);
    for (khz, is) in [
        (521, None),
        (107_975, None),
        (108_000, Some(Kind::Nav)),
        (117_950, Some(Kind::Nav)),
        (118_000, Some(Kind::Com)),
        (136_990, Some(Kind::Com)),
        (137_000, None),
        (257_800, None),
    ] {
        assert_eq!(kind(khz), is, "{khz}");
    }
}

/// [2: CNS-066 limit]
#[test]
fn the_knob_ends_with_the_first_and_the_last_line() {
    let mut window = LoadWindow::of(119_350).unwrap();
    let mut chosen = |clicks| {
        window.turn(clicks);
        let place = window.chosen().unwrap();
        (place.radio, place.is_active)
    };
    assert_eq!(chosen(0), (Which::First, false));
    assert_eq!(chosen(-3), (Which::First, true));
    assert_eq!(chosen(2), (Which::Second, true));
    assert_eq!(chosen(i8::MAX), (Which::Second, false));
    assert_eq!(chosen(i8::MIN), (Which::First, true));
}
