// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::wrap_180;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Bearing;

use super::*;
use crate::plan_work::PlanWindow;
use crate::setup::North;
use crate::user_points::UserPoints;

/// Half a degree north of the aircraft, where the compass has its north ten degrees to the west.
///
/// [2: SYS-448]
#[test]
fn the_window_of_a_waypoint_has_the_way_there_from_the_aircraft() {
    let mut points = UserPoints::default();
    assert!(points.make(Ident::new("B").unwrap(), LatLon::new(0.5, 0.0)));
    let mut flight = Flight::new(&[]);
    flight.deck.take_user_points(&points);
    flight.says.east_deg = Some(-10.0);
    let way = |flight: &Flight| {
        let shown = flight.deck.multi_function_display().unwrap().unit.shown();
        match shown.plan.unwrap().window {
            Some(PlanWindow::Entry { found, way, .. }) => (
                found.map(|found| found.waypoint.at),
                way.measured().unwrap(),
            ),
            other => panic!("{other:?}"),
        }
    };
    let on = Display::MultiFunction;
    let hands = [Act::FlightPlan, Act::PushFms, Act::SmallFms(3)].map(|act| Hand { on, act });
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(Events::new().last(), readings);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    });
    let (at, there) = way(&flight);
    assert_eq!(at, Some(LatLon::new(0.5, 0.0)));
    assert!((there.distance_nm.unwrap() - 30.0).abs() < 0.1);
    let Bearing(deg) = there.bearing.unwrap();
    assert!((deg - 10.0).abs() < 0.01, "{deg}");
    let mut setup = *flight.deck.setup();
    setup.units.north = North::True;
    flight.deck.take_setup(setup);
    flight.step();
    let Bearing(deg) = way(&flight).1.bearing.unwrap();
    assert!(wrap_180(deg).abs() < 0.01, "{deg}");
    // Without a place neither is known.
    flight.at = None;
    flight.step();
    let (at, there) = way(&flight);
    assert!(at.is_some());
    assert_eq!((there.distance_nm, there.bearing), (None, None));
}
