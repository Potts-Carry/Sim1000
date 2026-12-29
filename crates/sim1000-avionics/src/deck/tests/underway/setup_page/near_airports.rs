// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box that says which airports are among the nearest.

use avionics_base::navdata::WantedSurface;

use super::*;
use crate::setup::NearAirports;

/// [2: WPT-050, WPT-051, WPT-117]
#[test]
fn the_surface_is_chosen_from_four_and_the_length_entered_behind_it() {
    let mut flight = opened();
    let set = |flight: &Flight| flight.deck.setup().near_airports;
    flight.go_to(Field::Surface);
    for (clicks, surface) in [
        (-1, WantedSurface::Any),
        (-1, WantedSurface::Any),
        (3, WantedSurface::WaterOnly),
        (1, WantedSurface::WaterOnly),
        (-1, WantedSurface::HardOrSoft),
    ] {
        let before = set(&flight);
        flight.set_up(&[Act::SmallFms(clicks)]);
        assert_eq!(flight.setup_page().setup.near_airports.surface, surface);
        // It counts once it is confirmed, and the cursor goes on to the length.
        assert_eq!(set(&flight), before);
        flight.set_up(&[Act::Enter]);
        assert_eq!(set(&flight).surface, surface);
        assert_eq!(flight.field(), Some(Field::RunwayLength));
        flight.set_up(&[Act::LargeFms(-1)]);
    }
    // From 3,000 to 25,000 feet, and not to 26,000.
    flight.set_up(&[Act::LargeFms(1), Act::SmallFms(2), Act::LargeFms(1)]);
    flight.set_up(&[Act::SmallFms(3), Act::Enter]);
    assert_eq!(set(&flight).runway_ft, 3_000);
    let entry = flight.setup_page().cursor.unwrap().entry.unwrap();
    assert_eq!(entry.number(), 26_000);
    flight.set_up(&[Act::SmallFms(-1), Act::Enter]);
    let wanted = NearAirports {
        surface: WantedSurface::HardOrSoft,
        runway_ft: 25_000,
    };
    assert_eq!(set(&flight), wanted);
}
