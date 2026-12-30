// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From which north the directions are told that go into the legs.

use avionics_base::legs::{Moving, Pace};

use super::*;
use crate::flight_plan::reckoned::Whereabouts;
use crate::flight_plan::underway::moving;

/// The nose is told from magnetic north, and the legs lie from true north.
#[test]
fn the_wind_and_the_nose_are_told_from_true_north() {
    let at = Some(LatLon::new(0.0, 0.0));
    let moves = |says: Says| -> Moving {
        says.hand(at, Time::START, |readings| {
            let ground = Whereabouts::measured(Time::START, readings);
            moving(Time::START, readings, None, &Turns::USUAL, &ground).unwrap()
        })
    };
    let calm = moves(FLIES);
    assert_eq!((calm.heading_deg, calm.pace.airspeed_kt), (None, 120.0));
    assert_eq!(calm.pace.wind.kt, 0.0);
    // To the east at 100 knots, with the nose there too: the rest is wind from ahead.
    let windy = Says {
        ground_kt: Some(100.0),
        track_deg: Some(90.0),
        nose_deg: Some(80.0),
        east_deg: Some(10.0),
        mach: Some(0.2),
        ..FLIES
    };
    let told = moves(windy);
    assert!((told.heading_deg.unwrap() - 90.0).abs() < 1e-9);
    let Pace {
        airspeed_kt, wind, ..
    } = told.pace;
    assert!((airspeed_kt - 132.0).abs() < 1.0, "{airspeed_kt}");
    assert!((wind.kt - (airspeed_kt - 100.0)).abs() < 1e-6);
    assert!((wind.from_deg - 90.0).abs() < 1e-6);
    // One that stands has no track, and its nose says where it will go.
    let stands = Says {
        ground_kt: Some(0.0),
        track_deg: None,
        ..windy
    };
    assert!((moves(stands).track_deg - 90.0).abs() < 1e-9);
}
