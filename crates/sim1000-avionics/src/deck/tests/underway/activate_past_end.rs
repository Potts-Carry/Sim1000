// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Activating a leg whose end is already behind the aircraft.

use super::*;

/// Activating a leg via bezel hands while already beyond its end keeps that leg active until the
/// aircraft crosses the bisector after returning before it.
///
/// [2: ADD-293] [2: ADD-308]
#[test]
fn activating_a_leg_past_its_end_stays_active_until_crossed() {
    let mut flight = Flight::new(&[&two_points]);
    // Far past ONE (1.0N 0.0E) and far abeam (2.0E).
    flight.at = Some(LatLon::new(2.5, 2.0));
    flight.says.track_deg = Some(0.0);
    // Open Active Flight Plan, move cursor past origin AAAA to ONE, open menu, confirm Activate Leg.
    flight.work(&[
        Act::FlightPlan,
        Act::LargeFms(1),
        Act::Menu,
        Act::Enter,
        Act::Enter,
    ]);
    assert_eq!(flight.deck.navigation().active_place(), Some(1));
    assert_eq!(flight.goal(), "ONE");
    for _ in 0..5 {
        flight.step();
        assert_eq!(flight.goal(), "ONE");
    }

    // Returning south of ONE clears the started-past latch without sequencing.
    flight.at = Some(LatLon::new(0.5, 0.0));
    flight.says.track_deg = Some(0.0);
    flight.step();
    assert_eq!(flight.goal(), "ONE");

    // Flying north past ONE now sequences to TWO normally.
    flight.at = Some(LatLon::new(1.05, 0.0));
    flight.step();
    assert_eq!(flight.goal(), "TWO");
}
