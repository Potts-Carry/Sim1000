// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::navigation_map::{MapPoint, NavigationMap, RANGES, Reach};

/// Takes a step in which this is done on the multi-function display, and gives its map.
fn after(flight: &mut Flight, acts: &[Act]) -> Option<NavigationMap> {
    let on = Display::MultiFunction;
    let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(Events::new().last(), readings);
        deck.step(now, handed, &hands).unwrap();
    });
    let shown = flight.deck.multi_function_display().unwrap().unit.shown();
    shown.map
}

fn reach(flight: &mut Flight, clicks: i8) -> Reach {
    after(flight, &[Act::Range(clicks)]).unwrap().reach
}

fn points(map: &NavigationMap) -> Vec<&MapPoint> {
    map.points.iter().flatten().collect()
}

/// [2: MAP-012 normal] [2: MAP-012 limit] [2: MAP-014]
#[test]
fn the_stick_goes_through_the_ranges_and_stops_at_both_ends() {
    let mut flight = Flight::new(&[]);
    assert_eq!(after(&mut flight, &[]).unwrap().reach, Reach::Miles(25.0));
    assert_eq!(reach(&mut flight, 1), Reach::Miles(40.0));
    assert_eq!(reach(&mut flight, -2), Reach::Miles(15.0));
    assert_eq!(reach(&mut flight, 127), Reach::Miles(1_000.0));
    assert_eq!(reach(&mut flight, -1), Reach::Miles(750.0));
    assert_eq!(reach(&mut flight, -128), Reach::Feet(250.0));
    assert_eq!(reach(&mut flight, 1), Reach::Feet(400.0));
    // Each is larger than the one before it.
    assert_eq!(RANGES.len(), 28);
    assert!(RANGES.is_sorted_by(|one, next| one.nm() < next.nm()));
    let mile = Reach::Feet(6_076.115).nm();
    assert!((mile - 1.0).abs() < 1e-6, "{mile}");
}

/// On another page there is no map, and the stick leaves its range as it is.
#[test]
fn only_the_page_of_the_map_has_it() {
    let mut flight = Flight::new(&[]);
    assert!(after(&mut flight, &[]).is_some());
    assert_eq!(after(&mut flight, &[Act::FlightPlan, Act::Range(3)]), None);
    let back = after(&mut flight, &[Act::FlightPlan]).unwrap();
    assert_eq!(back.reach, Reach::Miles(25.0));
}

/// The nose is told from magnetic north, and north on the map is true north.
///
/// [2: MAP-010]
#[test]
fn the_aircraft_is_where_the_receiver_says_and_points_where_its_nose_does() {
    let mut flight = Flight::new(&[]);
    flight.says.nose_deg = Some(355.0);
    flight.says.east_deg = Some(12.0);
    let map = after(&mut flight, &[]).unwrap();
    assert_eq!(map.at, Some(LatLon::new(0.0, 0.0)));
    assert!((map.nose_deg.unwrap() - 7.0).abs() < 1e-9);
    flight.says.east_deg = None;
    assert_eq!(after(&mut flight, &[]).unwrap().nose_deg, None);
    flight.at = None;
    assert_eq!(after(&mut flight, &[]).unwrap().at, None);
}

/// [2: MAP-011]
#[test]
fn the_plan_has_its_points_and_the_active_leg() {
    let mut flight = Flight::new(&[&corner]);
    let map = after(&mut flight, &[]).unwrap();
    assert_eq!(map.flown_from, None);
    assert!(points(&map).iter().all(|point| !point.is_active));
    flight.activate(2);
    let map = after(&mut flight, &[]).unwrap();
    let told = |point: &MapPoint| {
        let name = point.ident.unwrap().as_str().to_owned();
        (name, point.is_joined, point.is_active)
    };
    let want = [
        ("AAAA", false, false),
        ("ONE", true, false),
        ("TWO", true, true),
        ("BBBB", true, false),
    ];
    let want = want.map(|(name, joined, active)| (name.to_owned(), joined, active));
    let shown: Vec<_> = points(&map).into_iter().map(told).collect();
    assert_eq!(shown, want);
    assert_eq!(map.flown_from, Some(LatLon::new(0.1, 0.0)));
    assert_eq!(points(&map)[1].at, LatLon::new(0.1, 0.0));
}

/// [2: MAP-126]
#[test]
fn a_waypoint_of_the_crew_is_known_as_one() {
    let two = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        for (name, kind) in [("ONE", PointKind::Fix), ("CREEK", PointKind::User)] {
            let at = LatLon::new(0.2, 0.0);
            plan.add(NavPoint::new(Ident::new(name).unwrap(), kind, at), numbers)?;
        }
        Ok(())
    };
    let mut flight = Flight::new(&[&two]);
    let map = after(&mut flight, &[]).unwrap();
    let own = |point: &MapPoint| (point.ident.unwrap().as_str() == "CREEK", point.is_of_crew);
    let own: Vec<_> = points(&map).into_iter().map(own).collect();
    assert_eq!(own, [(false, false), (true, true)]);
}

/// Nobody knows where a climb ends, so no line leads from there.
#[test]
fn behind_a_leg_with_an_unknown_end_no_line_is_drawn() {
    let mut flight = departs(Code::Fa);
    let map = after(&mut flight, &[]).unwrap();
    let points = points(&map);
    let legs = flight.deck.navigation().plan().legs();
    assert_eq!(points.len() + 1, legs.len());
    let joined = |name: &str| {
        let its = |point: &&&MapPoint| point.ident.is_some_and(|ident| ident.as_str() == name);
        points.iter().find(its).unwrap().is_joined
    };
    assert!(joined("DEPA"));
    assert!(!joined("DEPB"));
}
