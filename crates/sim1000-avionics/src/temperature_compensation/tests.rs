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
