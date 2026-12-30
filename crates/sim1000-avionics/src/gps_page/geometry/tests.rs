// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn of(satellites: &[[f64; 2]], height_held: bool) -> Option<f64> {
    let toward = satellites
        .iter()
        .map(|[azimuth, elevation]| (Bearing(*azimuth), Degrees(*elevation)));
    dilution(toward, height_held)
}

fn near(is: Option<f64>, wanted: f64) {
    assert!(
        is.is_some_and(|is| (is - wanted).abs() < 1e-3),
        "{is:?}, not {wanted}"
    );
}

/// What it has to be is worked out by hand: over the ground each of three at the horizon, a third of the circle apart,
/// gives 3/2 to the north and to the east, and so both variances are 2/3.
///
/// [2: SYS-124]
#[test]
fn three_around_the_horizon_and_one_overhead_tell_the_place() {
    let around = [[0.0, 0.0], [120.0, 0.0], [240.0, 0.0]];
    let wanted = f64::sqrt(4.0 / 3.0);
    near(of(&around, true), wanted);
    near(of(&[&around[..], &[[0.0, 90.0]]].concat(), false), wanted);
    // Turned around the vertical it is the same, and with each of them twice it is less by the root of two.
    let turned = around.map(|[azimuth, elevation]| [azimuth + 37.0, elevation]);
    near(of(&turned, true), wanted);
    near(
        of(&[around, turned].concat(), true),
        wanted / f64::sqrt(2.0),
    );
    // Higher in the sky they tell less of the place over the ground.
    let high = around.map(|[azimuth, _]| [azimuth, 60.0]);
    near(of(&high, true), wanted / 0.5);
}

/// [2: SYS-124 limit] [2: SYS-124 invalid]
#[test]
fn too_few_or_too_close_together_they_tell_none() {
    assert_eq!(of(&[], false), None);
    assert_eq!(of(&[[0.0, 20.0], [90.0, 20.0]], true), None);
    assert_eq!(of(&[[10.0, 45.0]; 9], false), None);
    // A height that is known takes the place of a satellite.
    let three = [[0.0, 20.0], [90.0, 40.0], [200.0, 60.0]];
    assert_eq!(of(&three, false), None);
    assert!(of(&three, true).is_some_and(|dilution| dilution < 9.95));
}

/// What the page has no room for is none. With the height known, three at the horizon in a narrow part of it tell hardly
/// anything of the way toward them: by hand 3/2 / (1 - cos)² + 1/2 / sin² for the angle between them.
///
/// [2: SYS-124 limit]
#[test]
fn a_dilution_of_ten_is_too_many() {
    let within = |angle: f64| of(&[[0.0, 0.0], [angle, 0.0], [-angle, 0.0]], true);
    // It begins with next to nothing known instead of nothing, which takes a thousandth away here.
    assert!(within(29.0).is_some_and(|is| (is - 9.8765).abs() < 2e-3));
    assert_eq!(within(28.0), None);
}
