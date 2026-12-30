// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::navdata::PointKind;

use super::*;

fn airport(ident: &str, elevation_ft: Option<f64>) -> NavPoint {
    let ident = Ident::new(ident).unwrap();
    let mut point = NavPoint::new(ident, PointKind::Airport, LatLon::new(0.0, 0.0));
    point.elevation_ft = elevation_ft;
    point
}

fn air(elevation_ft: f64, celsius: i8) -> DestinationAir {
    DestinationAir {
        airport: Ident::EMPTY,
        elevation_ft: Some(elevation_ft),
        celsius: Some(celsius),
    }
}

/// The altitudes of the guide, and what becomes of them there.
///
/// [2: PFD-265 normal]
#[test]
fn the_altitudes_of_the_guide_come_out() {
    let high = air(6_187.2, -25);
    for (feet, to) in [
        (8_100, 8_315),
        (6_600, 6_646),
        (9_000, 9_318),
        (6_320, 6_335),
    ] {
        assert_eq!(high.compensated(feet), Some(to));
    }
    assert_eq!(air(655.4, -29).compensated(1_200), Some(1_295));
}

/// [2: PFD-265 limit]
#[test]
fn nothing_is_lowered() {
    // Fifteen degrees are those of the standard atmosphere at the sea.
    for celsius in [15, 16, 59] {
        assert_eq!(air(0.0, celsius).compensated(2_000), Some(2_000));
    }
    assert!(air(0.0, 14).compensated(2_000) > Some(2_000));
    // At and below the airport there is no air between that and the altitude.
    for feet in [0, 999, 1_000] {
        assert_eq!(air(1_000.0, -40).compensated(feet), Some(feet));
    }
}

/// [2: PFD-265 limit]
#[test]
fn it_goes_through_all_that_can_be_entered() {
    for elevation_ft in [-1_400.0, 0.0, 15_000.0] {
        for celsius in -59..=59 {
            let air = air(elevation_ft, celsius);
            let mut before = 0;
            for feet in (0..=16_000).step_by(10) {
                let to = air.compensated(feet).unwrap();
                assert!(to >= feet && to >= before && to < 24_000, "{feet} {to}");
                before = to;
            }
        }
    }
}

/// [2: PFD-265 invalid]
#[test]
fn without_the_elevation_or_the_temperature_there_is_none() {
    let known = air(655.0, -29);
    let (elevation_ft, celsius) = (None, None);
    for unknown in [
        DestinationAir {
            elevation_ft,
            ..known
        },
        DestinationAir { celsius, ..known },
        air(f64::NAN, -29),
        air(f64::INFINITY, -29),
        air(-2_001.0, -29),
        air(20_001.0, -29),
    ] {
        assert_eq!(unknown.compensated(1_200), None, "{unknown:?}");
    }
}

/// [2: PFD-197 limit] [2: PFD-265]
#[test]
fn the_temperature_is_entered_from_zero_and_up_to_its_limits() {
    let (one, two) = (airport("KAAA", Some(100.0)), airport("KBBB", None));
    let mut entered = EnteredTemperature::NONE;
    entered.turn(0, &one);
    assert_eq!(entered.at(&one).celsius, None);
    entered.turn(-29, &one);
    assert_eq!(
        entered.at(&one),
        DestinationAir {
            airport: Ident::new("KAAA").unwrap(),
            elevation_ft: Some(100.0),
            celsius: Some(-29),
        }
    );
    // It is that of the one airport.
    assert_eq!(entered.at(&two).celsius, None);
    for (clicks, to) in [(-30, -59), (-1, -59), (118, 59), (127, 59), (-128, -59)] {
        entered.turn(clicks, &one);
        assert_eq!(entered.at(&one).celsius, Some(to));
    }
    entered.turn(3, &two);
    assert_eq!(entered.at(&two).celsius, Some(3));
    assert_eq!(entered.at(&one).celsius, None);
}

/// The table of the errors of an altimeter in cold air that pilots are given: for this temperature at the airport,
/// what the altimeter shows too much at this height above it. Its own numbers are rounded to ten feet.
///
/// [2: PFD-306 normal]
#[test]
fn the_altimeter_shows_too_much_in_cold_air() {
    for (at_airport_c, height_ft, too_much_ft) in [
        (0.0, 1_000.0, 60.0),
        (-10.0, 1_000.0, 100.0),
        (-30.0, 1_000.0, 190.0),
        (-50.0, 1_000.0, 300.0),
        (-30.0, 5_000.0, 950.0),
        (-50.0, 5_000.0, 1_500.0),
    ] {
        let shown_ft = height_ft + too_much_ft;
        let there_c = at_airport_c - LAPSE_C_FT * shown_ft;
        let is_ft = true_altitude_ft(shown_ft, there_c, 0.0);
        let off = (is_ft - height_ft).abs() / height_ft;
        assert!(off < 0.011, "{at_airport_c} {height_ft}: {is_ft}");
    }
}

/// [2: PFD-306 limit]
#[test]
fn in_standard_air_and_at_the_ground_the_altimeter_is_right() {
    for (altitude_ft, ground_ft) in [(3_000.0, 0.0), (9_000.0, 6_200.0)] {
        let standard_c = SEA_C - LAPSE_C_FT * altitude_ft;
        let is_ft = true_altitude_ft(altitude_ft, standard_c, ground_ft);
        assert!((is_ft - altitude_ft).abs() < 1e-6);
        let is_ft = true_altitude_ft(ground_ft, -40.0, ground_ft);
        assert!((is_ft - ground_ft).abs() < 1e-6);
        assert!(true_altitude_ft(altitude_ft, standard_c + 20.0, ground_ft) > altitude_ft);
    }
}
