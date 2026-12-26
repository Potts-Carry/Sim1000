// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Failure, Feet, State};

use super::*;

fn of(pressure_altitude: Reading<Feet>, outside_temperature: Reading<Celsius>) -> Temperatures {
    Temperatures::of(&AirData {
        pressure_altitude,
        outside_temperature,
        ..AirData::default()
    })
}

fn feet(value: f64) -> Reading<Feet> {
    Reading::measured(value, Range::new(-2_000.0, 60_000.0).unwrap())
}

fn celsius(value: f64) -> Reading<Celsius> {
    Reading::measured(value, Range::new(-90.0, 70.0).unwrap())
}

/// [2: PFD-229 normal]
#[test]
fn the_difference_is_that_from_the_standard_at_the_pressure_altitude() {
    // The standard atmosphere has 15 degrees at sea level and 6.5 fewer for each kilometre.
    for (altitude, outside, above) in [
        (0.0, 15.0, 0.0),
        (0.0, 5.0, -10.0),
        (3_280.84, 8.5, 0.0),
        (9_842.52, 5.5, 10.0),
    ] {
        let seen = of(feet(altitude), celsius(outside));
        assert_eq!(seen.outside, celsius(outside));
        let is = seen.above_standard.valid().unwrap().0;
        assert!((is - above).abs() < 0.01, "{altitude} {outside}: {is}");
    }
}

/// [2: PFD-229 invalid] [2: PFD-229 failure] [2: PFD-260]
#[test]
fn without_the_altitude_only_the_difference_is_missing() {
    let seen = of(Reading::no_data(), celsius(5.0));
    assert_eq!(seen.outside, celsius(5.0));
    assert_eq!(seen.above_standard.state(), State::NoData);
    let failed = State::Failed(Failure::Told);
    let seen = of(Reading::failed(Failure::Told), celsius(5.0));
    assert_eq!(seen.above_standard.state(), failed);
    let seen = of(feet(0.0), Reading::failed(Failure::Told));
    assert_eq!(seen.outside.state(), failed);
    assert_eq!(seen.above_standard.state(), failed);
}
