// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;

use super::*;

/// One at 1180 feet that has seen these altitudes in flight, and what it says of each.
fn seen(altitudes: &[(f64, Stage)]) -> Minimum {
    let mut minimum = Minimum::default();
    minimum.choose(1);
    minimum.turn(118);
    for (altitude, stage) in altitudes {
        minimum.step(Some(*altitude), false, None);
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
        minimum.step(Some(altitude), true, None);
        assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    }
    // After the ground it must climb again.
    minimum.step(Some(1_100.0), false, None);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    minimum.step(Some(1_400.0), false, None);
    minimum.step(Some(1_100.0), false, None);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Reached);
}

/// [2: PFD-193] [2: PFD-259]
#[test]
fn another_setting_and_a_lost_altitude_do_not_begin_anew() {
    let mut minimum = seen(&[(2_000.0, Stage::Set), (1_200.0, Stage::Near)]);
    minimum.step(None, false, None);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Set);
    minimum.step(Some(1_200.0), false, None);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Near);
    let before = minimum;
    minimum.turn(0);
    minimum.choose(0);
    assert_eq!(minimum, before);
    minimum.turn(1);
    minimum.step(Some(1_200.0), false, None);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Near);
    minimum.turn(1);
    minimum.step(Some(1_200.0), false, None);
    assert_eq!(minimum.shown().unwrap().stage, Stage::Reached);
    // The aircraft has been 150 feet above this one, and never above the other.
    for (clicks, stage) in [(65, Stage::Reached), (1, Stage::Set)] {
        minimum.turn(clicks);
        minimum.step(Some(1_200.0), false, None);
        assert_eq!(minimum.shown().unwrap().stage, stage);
    }
    let mut off = before;
    off.choose(-1);
    off.step(Some(1_200.0), false, None);
    assert_eq!(off.shown(), None);
    off.choose(1);
    off.step(Some(1_200.0), false, None);
    let shown = off.shown().unwrap();
    assert_eq!((shown.feet, shown.stage), (1_180, Stage::Near));
    // A new flight does begin anew.
    off.new_flight();
    off.step(Some(1_200.0), false, None);
    assert_eq!(off.shown().unwrap().stage, Stage::Set);
}

/// [2: PFD-195] [2: PFD-196 normal] [2: PFD-196 limit] [2: PFD-259]
#[test]
fn it_is_off_at_first_and_goes_from_zero_to_sixteen_thousand_feet() {
    let mut minimum = Minimum::default();
    assert_eq!((minimum.shown(), minimum.is_on()), (None, false));
    minimum.choose(1);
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

/// The air at an airport 655.4 feet high.
fn air(celsius: Option<i8>) -> Option<DestinationAir> {
    Some(DestinationAir {
        airport: Ident::new("KLSE").unwrap(),
        elevation_ft: Some(655.4),
        celsius,
    })
}

/// The same for an altimeter that shows altitudes above the sea.
fn by(air: Option<DestinationAir>) -> Option<(DestinationAir, i16)> {
    air.map(|air| (air, 0))
}

/// One at 1200 feet that goes by the temperature, which makes 1295 feet of it at 29 degrees below zero.
fn cold() -> Minimum {
    let mut minimum = Minimum::default();
    minimum.choose(2);
    minimum.turn(120);
    minimum
}

/// [2: PFD-195] [2: PFD-190, PFD-191, PFD-193] [2: PFD-265]
#[test]
fn in_cold_air_it_is_told_where_the_temperature_puts_it() {
    let mut minimum = cold();
    let mut stage = |altitude: f64| {
        minimum.step(Some(altitude), false, by(air(Some(-29))));
        let shown = minimum.shown().unwrap();
        assert_eq!((shown.feet, shown.told_at()), (1_200, Some(1_295)));
        let compensated = shown.compensated.unwrap();
        assert_eq!(compensated.air, air(Some(-29)));
        shown.stage
    };
    let altitudes = [
        1_444.0, 1_290.0, 1_445.0, 1_396.0, 1_395.0, 1_296.0, 1_295.0,
    ];
    assert_eq!(
        altitudes.map(&mut stage),
        [
            Stage::Set,
            Stage::Set,
            Stage::Set,
            Stage::Set,
            Stage::Near,
            Stage::Near,
            Stage::Reached,
        ]
    );
}

/// [2: PFD-265 invalid]
#[test]
fn without_a_temperature_or_an_airport_it_tells_nothing() {
    for air in [None, air(None)] {
        let mut minimum = cold();
        for altitude in [5_000.0, 1_250.0, 1_100.0] {
            minimum.step(Some(altitude), false, by(air));
            let shown = minimum.shown().unwrap();
            assert_eq!((shown.stage, shown.told_at()), (Stage::Set, None));
            assert_eq!(shown.compensated, Some(Compensated { air, feet: None }));
        }
    }
}

/// The crew that enters the temperature late has gone down almost to the altitude, and is told all the same.
///
/// [2: PFD-193] [2: PFD-265]
#[test]
fn a_temperature_that_comes_late_is_told_at_once() {
    let mut minimum = cold();
    let mut stage = |altitude: f64, celsius: Option<i8>| {
        minimum.step(Some(altitude), false, by(air(celsius)));
        minimum.shown().unwrap().stage
    };
    assert_eq!(stage(3_000.0, None), Stage::Set);
    assert_eq!(stage(1_300.0, None), Stage::Set);
    assert_eq!(stage(1_300.0, Some(-29)), Stage::Near);
    assert_eq!(stage(1_290.0, None), Stage::Set);
    assert_eq!(stage(1_290.0, Some(-29)), Stage::Reached);
}

/// [2: PFD-265]
#[test]
fn another_temperature_moves_it_and_leaves_the_warning_ready() {
    let mut minimum = cold();
    let mut stage = |altitude: f64, celsius: i8| {
        minimum.step(Some(altitude), false, by(air(Some(celsius))));
        minimum.shown().unwrap().stage
    };
    assert_eq!(stage(2_000.0, -29), Stage::Set);
    // 1295 feet, 1298 and 1291.
    assert_eq!(stage(1_297.0, -29), Stage::Near);
    assert_eq!(stage(1_297.0, -30), Stage::Reached);
    assert_eq!(stage(1_297.0, -28), Stage::Near);
    assert_eq!(stage(1_200.0, -28), Stage::Reached);
    // The one as it was set does not go by it.
    minimum.choose(-1);
    let mut stage = |altitude: f64, celsius: i8| {
        minimum.step(Some(altitude), false, by(air(Some(celsius))));
        let shown = minimum.shown().unwrap();
        assert_eq!((shown.compensated, shown.told_at()), (None, Some(1_200)));
        shown.stage
    };
    assert_eq!(stage(1_350.0, -28), Stage::Set);
    assert_eq!(stage(1_201.0, 10), Stage::Near);
}

/// It speaks in one step for each time that the aircraft comes down from high enough above, and not for a
/// gust that carries it up and down again.
///
/// [2: PFD-192] [2: PFD-193] [2: PFD-268]
#[test]
fn the_voice_speaks_once_when_the_altitude_is_reached() {
    let mut minimum = seen(&[(1_100.0, Stage::Set)]);
    let mut speaks = |altitude, on_ground| {
        minimum.step(altitude, on_ground, None);
        minimum.speaks()
    };
    for (altitude, says) in [
        (1_330.0, false),
        (1_181.0, false),
        (1_180.0, true),
        (1_180.0, false),
        (1_100.0, false),
        (1_329.0, false),
        (1_100.0, false),
        (1_330.0, false),
        (1_100.0, true),
    ] {
        assert_eq!(speaks(Some(altitude), false), says, "{altitude}");
    }
    // An altitude that was lost for a while is no new one.
    assert!(!speaks(None, false));
    assert!(!speaks(Some(1_100.0), false));
    assert!(!speaks(Some(1_400.0), true));
    assert!(!speaks(Some(1_100.0), false));
}

/// [2: PFD-192] [2: PFD-265] [2: PFD-268]
#[test]
fn the_voice_goes_by_the_altitude_that_the_temperature_makes() {
    let mut minimum = cold();
    let mut speaks = |altitude| {
        minimum.step(Some(altitude), false, by(air(Some(-29))));
        minimum.speaks()
    };
    assert_eq!(
        [1_445.0, 1_296.0, 1_295.0, 1_200.0].map(&mut speaks),
        [false, false, true, false]
    );
}

/// The crew that enters the temperature or changes to the corrected altitude low down hears it at once; the one that
/// turns the setting past the altitude of the aircraft does not.
///
/// [2: PFD-192] [2: PFD-268]
#[test]
fn the_voice_speaks_when_the_temperature_lifts_the_altitude_to_the_aircraft() {
    let step = |minimum: &mut Minimum, altitude: f64, celsius| {
        minimum.step(Some(altitude), false, by(air(celsius)));
        minimum.speaks()
    };
    let mut late = cold();
    assert!(!step(&mut late, 3_000.0, None));
    assert!(!step(&mut late, 1_290.0, None));
    assert!(step(&mut late, 1_290.0, Some(-29)));
    assert!(!step(&mut late, 1_290.0, Some(-30)));

    let mut changed = cold();
    changed.choose(-1);
    assert!(!step(&mut changed, 3_000.0, Some(-29)));
    assert!(!step(&mut changed, 1_290.0, Some(-29)));
    changed.choose(1);
    assert!(step(&mut changed, 1_290.0, Some(-29)));

    let mut turned = seen(&[(3_000.0, Stage::Set), (1_300.0, Stage::Set)]);
    for clicks in [11, 1, 1, 10] {
        turned.turn(clicks);
        assert!(!step(&mut turned, 1_300.0, None));
    }
    assert_eq!(turned.shown().unwrap().stage, Stage::Reached);
    // It is said when the aircraft comes down to it from above.
    assert!(!step(&mut turned, 1_411.0, None));
    assert!(step(&mut turned, 1_410.0, None));
}

/// A setting that changes in the step in which it is reached says nothing.
#[test]
fn another_setting_and_a_new_flight_take_the_voice_back() {
    let reached = || seen(&[(2_000.0, Stage::Set), (1_180.0, Stage::Reached)]);
    assert!(reached().speaks());
    let changes: [fn(&mut Minimum); 3] = [
        |minimum| minimum.turn(1),
        |minimum| minimum.choose(-1),
        Minimum::new_flight,
    ];
    for change in changes {
        let mut minimum = reached();
        change(&mut minimum);
        assert!(!minimum.speaks());
        minimum.step(Some(1_100.0), false, None);
        assert!(!minimum.speaks());
    }
}

/// What comes of a crew that climbs away, or changes the altitude, after it was told.
///
/// [2: PFD-192] [2: PFD-268]
#[test]
fn the_voice_is_ready_again_for_a_new_descent_and_for_another_altitude() {
    let step = |minimum: &mut Minimum, altitude: f64, celsius| {
        minimum.step(Some(altitude), false, by(air(celsius)));
        minimum.speaks()
    };
    let told = || {
        let mut minimum = cold();
        assert!(!step(&mut minimum, 3_000.0, Some(-29)));
        assert!(step(&mut minimum, 1_295.0, Some(-29)));
        assert!(!step(&mut minimum, 1_290.0, Some(-29)));
        minimum
    };
    // The minimum is off during the climb, or cannot be told for want of a temperature.
    for is_off in [true, false] {
        let mut minimum = told();
        if is_off {
            minimum.choose(-2);
        }
        let celsius = if is_off { Some(-29) } else { None };
        assert!(!step(&mut minimum, 3_000.0, celsius));
        assert!(!step(&mut minimum, 1_400.0, celsius));
        if is_off {
            minimum.choose(2);
        }
        assert!(!step(&mut minimum, 1_400.0, Some(-29)));
        assert!(step(&mut minimum, 1_290.0, Some(-29)), "{is_off}");
    }
    // The altitude as it was set lies below the corrected one.
    let mut lower = told();
    lower.choose(-1);
    assert!(!step(&mut lower, 1_290.0, Some(-29)));
    assert!(step(&mut lower, 1_200.0, Some(-29)));
    // So does that of a warmer day: 1273 feet.
    let mut warmer = told();
    assert!(!step(&mut warmer, 1_290.0, Some(-20)));
    assert!(!step(&mut warmer, 1_274.0, Some(-20)));
    assert!(step(&mut warmer, 1_273.0, Some(-20)));
    // One that is taken away and set again is no other.
    let mut same = told();
    same.choose(-2);
    assert!(!step(&mut same, 1_300.0, Some(-29)));
    same.choose(2);
    assert!(!step(&mut same, 1_300.0, Some(-29)));
    assert!(!step(&mut same, 1_290.0, Some(-29)));
}

/// The aircraft has been high enough before the crew wants a minimum altitude.
///
/// [2: PFD-193]
#[test]
fn a_minimum_that_is_switched_on_low_down_is_told() {
    let mut minimum = seen(&[(3_000.0, Stage::Set)]);
    minimum.choose(-1);
    let stage = |minimum: &mut Minimum, altitude| {
        minimum.step(Some(altitude), false, None);
        minimum.shown().map(|shown| shown.stage)
    };
    assert_eq!(stage(&mut minimum, 3_000.0), None);
    assert_eq!(stage(&mut minimum, 1_250.0), None);
    minimum.choose(1);
    assert_eq!(stage(&mut minimum, 1_250.0), Some(Stage::Near));
}

/// The aircraft did not come down to it. The next time it does the voice speaks.
///
/// [2: PFD-268]
#[test]
fn the_voice_is_silent_about_a_minimum_that_is_switched_on_below_it() {
    let mut minimum = seen(&[(3_000.0, Stage::Set)]);
    let speaks = |minimum: &mut Minimum, altitude| {
        minimum.step(Some(altitude), false, None);
        minimum.speaks()
    };
    minimum.choose(-1);
    for altitude in [3_000.0, 1_000.0] {
        assert!(!speaks(&mut minimum, altitude));
    }
    minimum.choose(1);
    assert!(!speaks(&mut minimum, 1_000.0));
    assert_eq!(minimum.shown().unwrap().stage, Stage::Reached);
    assert!(!speaks(&mut minimum, 1_400.0));
    assert!(speaks(&mut minimum, 1_100.0));
}
