// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which way is up on a map, set by hand.

use super::settings::go_to;
use super::*;

const ON: Display = Display::MultiFunction;

/// Opens the window with the settings and turns so many clicks through the list of the orientations.
fn choose(flight: &mut Flight, clicks: i8) {
    flight.work_on(ON, &[Act::Menu, Act::Enter]);
    go_to(flight, "Orientation");
    let choose = [Act::SmallFms(clicks), Act::Enter, Act::PushFms];
    flight.work_on(ON, &choose);
}

/// North is up until the crew says otherwise. Track and heading are those of now, and the label goes with them.
///
/// [2: MAP-069, MAP-070, MAP-071]
#[test]
fn the_top_of_both_maps_is_north_the_track_or_the_nose() {
    let mut flight = eastward();
    assert_eq!(up(&flight), ("NORTH UP", 0.0));
    choose(&mut flight, 1);
    assert_eq!(up(&flight), ("TRK UP", 45.0));
    flight.says.track_deg = Some(200.0);
    flight.says.nose_deg = Some(100.0);
    flight.step();
    assert_eq!(up(&flight), ("TRK UP", 200.0));
    choose(&mut flight, 1);
    assert_eq!(up(&flight), ("HDG UP", 90.0));
    flight.says.track_deg = Some(20.0);
    flight.says.nose_deg = Some(300.0);
    flight.step();
    assert_eq!(up(&flight), ("HDG UP", 290.0));
    choose(&mut flight, -2);
    assert_eq!(up(&flight), ("NORTH UP", 0.0));
}

/// The crew looks at the legs while the cursor stands on one of them in the list of the same display. What the other one
/// shows stays as it is.
///
/// [2: MAP-297]
#[test]
fn the_directions_go_while_the_crew_looks_at_the_legs() {
    let tells =
        |flight: &Flight| Display::ALL.map(|on| map(flight, on).unwrap().tells_directions());
    let mut flight = eastward();
    choose(&mut flight, 1);
    assert_eq!(tells(&flight), [true; 2]);
    flight.work_on(Display::Flight, &[Act::FlightPlan]);
    assert_eq!(tells(&flight), [false, true]);
    flight.work_on(ON, &[Act::FlightPlan]);
    assert_eq!(flight.right().page, "Active Flight Plan");
    assert_eq!(tells(&flight), [false, true]);
    flight.work_on(ON, &[Act::PushFms]);
    assert_eq!(tells(&flight), [false; 2]);
    // On the name of the plan there is no leg.
    flight.work_on(ON, &[Act::LargeFms(-127)]);
    assert_eq!(tells(&flight), [false, true]);
    flight.work_on(ON, &[Act::LargeFms(1)]);
    assert_eq!(tells(&flight), [false; 2]);
    flight.work_on(ON, &[Act::PushFms]);
    flight.work_on(Display::Flight, &[Act::FlightPlan]);
    assert_eq!(tells(&flight), [true; 2]);
}
