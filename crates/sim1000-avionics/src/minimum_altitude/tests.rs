// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// One at 1180 feet that has seen these altitudes in flight, and what it says of each.
fn seen(altitudes: &[(f64, Stage)]) -> Minimum {
    let mut minimum = Minimum::default();
    minimum.switch(true);
    minimum.turn(118);
    for (altitude, stage) in altitudes {
        minimum.step(Some(*altitude), false);
        let shown = minimum.shown().unwrap();
        assert_eq!((shown.feet, shown.stage), (1_180, *stage), "{altitude}");
    }
    minimum
}

/// [2: PFD-189, PFD-190, PFD-191]
#[test]
fn it_is_near_within_a_hundred_feet_and_reached_at_its_altitude() {
    seen(&[
        (2_000.0, Stage::Set),
        (1_281.0, Stage::Set),
        (1_280.0, Stage::Near),
        (1_181.0, Stage::Near),
        (1_180.0, Stage::Reached),
        (900.0, Stage::Reached),
        (1_200.0, Stage::Near),
        (1_300.0, Stage::Set),
    ]);
}

/// [2: PFD-193]
#[test]
fn it_says_nothing_before_the_aircraft_was_high_enough_and_on_the_ground() {
    let mut minimum = seen(&[
        (1_000.0, Stage::Set),
        (1_329.0, Stage::Set),
        (1_100.0, Stage::Set),
        (1_330.0, Stage::Set),
        (1_100.0, Stage::Reached),
    ]);
    // Neither below it nor high enough above it, as on a high field.
    for altitude in [1_100.0, 1_400.0] {
        minimum.step(Some(altitude), true);
        assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    }
    // After the ground it must climb again.
    minimum.step(Some(1_100.0), false);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    minimum.step(Some(1_400.0), false);
    minimum.step(Some(1_100.0), false);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Reached);
}

/// [2: PFD-193] [2: PFD-259]
#[test]
fn another_setting_begins_anew_and_a_lost_altitude_does_not() {
    let mut minimum = seen(&[(2_000.0, Stage::Set), (1_200.0, Stage::Near)]);
    minimum.step(None, false);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    minimum.step(Some(1_200.0), false);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Near);
    let before = minimum;
    minimum.turn(0);
    minimum.switch(true);
    assert_eq!(minimum, before);
    minimum.turn(1);
    minimum.step(Some(1_200.0), false);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    let mut off = before;
    off.switch(false);
    off.step(Some(1_200.0), false);
    assert_eq!(off.shown(), None);
    off.switch(true);
    off.step(Some(1_200.0), false);
    let shown = off.shown().unwrap();
    assert_eq!((shown.feet, shown.stage), (1_180, Stage::Set));
}

/// [2: PFD-195] [2: PFD-196 normal] [2: PFD-196 limit] [2: PFD-259]
#[test]
fn it_is_off_at_first_and_goes_from_zero_to_sixteen_thousand_feet() {
    let mut minimum = Minimum::default();
    assert_eq!((minimum.shown(), minimum.is_on()), (None, false));
    minimum.switch(true);
    let mut feet = |clicks| {
        minimum.turn(clicks);
        minimum.shown().unwrap().feet
    };
    assert_eq!([feet(0), feet(1), feet(12), feet(-3)], [0, 10, 130, 100]);
    assert_eq!(feet(-11), 0);
    for _ in 0..12 {
        feet(127);
    }
    assert_eq!([feet(75), feet(1), feet(1)], [15_990, 16_000, 16_000]);
}
