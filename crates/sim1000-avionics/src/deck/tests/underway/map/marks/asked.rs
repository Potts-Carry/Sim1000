// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the database is asked, and what comes of it when it has too much or fails.

use super::*;

/// Nothing is asked again before the map has moved by a quarter of its range, and one kind in a step.
///
/// [2: MAP-270 normal] [2: MAP-270 limit]
#[test]
fn the_database_is_asked_seldom() {
    let (mut flight, region) = (flight(), region());
    let kinds = ["airports", "navaids", "fixes"];
    for kind in kinds {
        step_in(&mut flight, &region, &[]);
        assert_eq!(region.asked(), [kind]);
    }
    for (north_nm, asks) in [
        (0.0, false),
        (6.2, false),
        (6.3, true),
        (12.0, false),
        (12.6, true),
    ] {
        flight.at = Some(LatLon::new(north_nm / 60.0, 0.0));
        settle(&mut flight, &region, &[]);
        assert_eq!(
            region.asked(),
            if asks { &kinds[..] } else { &[] },
            "{north_nm}"
        );
    }
    // At a shorter range the same way is farther.
    settle(&mut flight, &region, &[Act::Range(-3)]);
    assert_eq!(region.asked(), kinds);
    flight.at = Some(LatLon::new(14.6 / 60.0, 0.0));
    settle(&mut flight, &region, &[]);
    assert_eq!(region.asked(), kinds);
    // On another page too: the map is there when it comes back.
    settle(&mut flight, &region, &[]);
    assert_eq!(region.asked(), Vec::<&str>::new());
}

/// While both displays have a map, neither of them asks when the other one has.
///
/// [2: MAP-270 limit]
#[test]
fn both_maps_together_ask_for_one_kind_in_a_step() {
    let (mut flight, region) = airport_and_plan();
    step_on(&mut flight, &region, Display::Flight, &TO_INSET);
    let mut asked = region.asked();
    assert_eq!(asked.len(), 1);
    for _ in 0..12 {
        step_in(&mut flight, &region, &[]);
        let now = region.asked();
        assert!(now.len() <= 1, "{now:?}");
        asked.extend(now);
    }
    asked.sort_unstable();
    let kinds = ["airports", "fixes", "navaids"];
    assert_eq!(asked, kinds.map(|kind| [kind; 2]).concat());
    let there = |marks: &Marks| marks.iter().count();
    assert_eq!(there(&flight.layers.marks), there(&flight.layers.on_flight));
}

fn has(flight: &Flight, name: &str) -> bool {
    names(flight).contains(&name.to_owned())
}

/// More than have room are not there, and it is said. The nearest are there, whichever the database names first.
///
/// [2: MAP-270 limit]
#[test]
fn what_has_no_room_is_told() {
    let mut region = Region::default();
    let mut flight = flight();
    let many = |name: &str, kind, count: u16| -> Vec<_> {
        let far = |place| 80.0 - 70.0 * f64::from(place) / f64::from(count);
        let one = |place| point(&std::format!("{name}{place}"), kind, far(place));
        (0..count).map(one).collect()
    };
    region.airports = many("A", PointKind::Airport, 200)
        .into_iter()
        .map(|point| AirportMark {
            point: NavPoint {
                longest_runway_ft: Some(9_000.0),
                ..point
            },
            ..airport("X", None, false)
        })
        .collect();
    region.navaids = many("V", PointKind::Vor, 80)
        .into_iter()
        .map(NavaidMark::of)
        .collect();
    region.fixes = many("F", PointKind::Fix, 300);
    settle(&mut flight, &region, &[]);
    assert_eq!(
        (names(&flight).len(), marks(&flight).is_cut()),
        (581, false)
    );
    // Of each kind there are far more now, and the first ones are the farthest.
    region.airports.push(AirportMark {
        point: NavPoint {
            longest_runway_ft: Some(9_000.0),
            ..point("NEARA", PointKind::Airport, 1.0)
        },
        ..airport("X", None, false)
    });
    region.navaids.extend(
        many("W", PointKind::Vor, 900)
            .into_iter()
            .map(NavaidMark::of),
    );
    region
        .navaids
        .push(NavaidMark::of(point("NEARV", PointKind::Vor, 1.0)));
    region.fixes = many("F", PointKind::Fix, 5_000);
    region.fixes.push(point("NEARF", PointKind::Fix, 1.0));
    for click in [1, -1, 1, -1] {
        settle(&mut flight, &region, &[Act::Range(click)]);
        if click > 0 {
            region.airports.reverse();
            region.navaids.reverse();
            region.fixes.reverse();
            continue;
        }
        assert!(marks(&flight).is_cut());
        assert_eq!(names(&flight).len(), 581);
        for near in ["NEARA", "NEARV", "NEARF", "A199", "W899", "F4999", "F4701"] {
            assert!(has(&flight, near), "{near}");
        }
        for far in ["A0", "V0", "F0", "F4700"] {
            assert!(!has(&flight, far), "{far}");
        }
    }
}

/// A large airport far away is there before a small one near the aircraft, and of two alike the nearer.
///
/// [2: MAP-270 limit]
#[test]
fn the_larger_airports_have_room_before_the_smaller() {
    let of = |name: &str, feet, north_nm| AirportMark {
        point: NavPoint {
            longest_runway_ft: Some(feet),
            ..point(name, PointKind::Airport, north_nm)
        },
        ..airport("X", None, false)
    };
    let far = |place| 80.0 - f64::from(place) / 10.0;
    let large = (0..198).map(|place| of(&std::format!("L{place}"), 12_000.0, far(place)));
    let mut airports = std::vec![
        of("SMALL", 3_000.0, 1.0),
        of("FARM", 7_000.0, 40.0),
        of("NEARM", 5_000.0, 20.0),
        of("MOREM", 7_500.0, 60.0),
    ];
    airports.extend(large);
    let mut region = Region {
        airports,
        ..Region::default()
    };
    for _ in 0..2 {
        let mut flight = flight();
        settle(&mut flight, &region, &[]);
        assert_eq!(names(&flight).len(), 201);
        assert!(
            ["L0", "L197", "NEARM", "FARM"]
                .iter()
                .all(|its| has(&flight, its))
        );
        assert!(!has(&flight, "MOREM") && !has(&flight, "SMALL"));
        region.airports.reverse();
    }
}

/// A waypoint that the crew makes or deletes comes and goes within a second or so, though the map stands still.
#[test]
fn what_the_crew_makes_is_there_soon() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    let its = Ident::new("NEW").unwrap();
    let new = UserPoint {
        ident: its,
        at: LatLon::new(0.1, 0.0),
        reference: Reference::Place,
        comment: Comment::EMPTY,
        is_temporary: false,
    };
    let steps = Duration::from_secs(1).as_nanos() / STEP.as_nanos() + 1;
    assert!(flight.deck.counted.points.add(new));
    (0..steps).for_each(|_| step_in(&mut flight, &region, &[]));
    assert!(names(&flight).contains(&"NEW".to_owned()));
    flight.deck.counted.points.delete(its);
    (0..steps).for_each(|_| step_in(&mut flight, &region, &[]));
    assert!(!names(&flight).contains(&"NEW".to_owned()));
}

/// The crew switches the compass roses off and on without another question to the database.
#[test]
fn the_roses_are_there_if_the_crew_wants_them() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    region.asked();
    for is_on in [false, true] {
        flight.deck.counted.setup.map.symbols.compass_rose = is_on;
        step_in(&mut flight, &region, &[]);
        assert_eq!(marks(&flight).has_roses, is_on);
    }
    assert_eq!(region.asked(), Vec::<&str>::new());
}

/// A database that cannot be read takes nothing with it, and what it said before is not shown as if it were there. It
/// is asked again after a while.
///
/// [2: MAP-273 failure]
#[test]
fn a_database_that_fails_leaves_the_rest_of_the_map() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    region.fails.set(Some(NavDbError::Unreadable));
    settle(&mut flight, &region, &[Act::Range(-1)]);
    assert_eq!(
        (names(&flight), marks(&flight).has_failed()),
        (std::vec!["OWN".to_owned()], true)
    );
    assert!(map(&flight, ON).unwrap().at.either().is_some());
    region.asked();
    (0..5).for_each(|_| step_in(&mut flight, &region, &[]));
    assert_eq!(region.asked(), Vec::<&str>::new());
    region.fails.set(None);
    flight.now = flight.now.after(Duration::from_secs(10));
    settle(&mut flight, &region, &[]);
    assert_eq!(
        (names(&flight).len(), marks(&flight).has_failed()),
        (9, false)
    );
    // Without a database there is nothing, and nothing is wrong.
    for none in [NavDbError::Missing, NavDbError::NotCovered] {
        region.fails.set(Some(none));
        settle(&mut flight, &region, &[Act::Range(1)]);
        assert_eq!(
            (names(&flight).len(), marks(&flight).has_failed()),
            (1, false),
            "{none:?}"
        );
        settle(&mut flight, &region, &[Act::Range(-1)]);
    }
}

/// One airport that cannot be read takes the others with it, so that nobody takes the rest for all there is.
///
/// [2: MAP-273 failure]
#[test]
fn an_airport_that_cannot_be_read_is_told() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    let airports = |flight: &Flight| {
        let its = marks(flight).iter();
        its.filter(|mark| mark.sign.kind == PointKind::Airport)
            .count()
    };
    let all = airports(&flight);
    assert!(all > 1);
    region.is_torn.set(true);
    settle(&mut flight, &region, &[Act::Range(-1)]);
    assert_eq!((airports(&flight), marks(&flight).has_failed()), (0, true));
    assert_eq!(names(&flight).len(), 9 - all);
    region.is_torn.set(false);
    flight.now = flight.now.after(Duration::from_secs(10));
    settle(&mut flight, &region, &[]);
    assert_eq!(
        (airports(&flight), marks(&flight).has_failed()),
        (all, false)
    );
}

/// Without a place of the aircraft there is no region.
///
/// [2: MAP-266 invalid]
#[test]
fn without_a_place_there_are_no_symbols() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    assert!(!names(&flight).is_empty());
    flight.at = None;
    flight.says.ground_kt = None;
    settle(&mut flight, &region, &[]);
    assert_eq!(map(&flight, ON).unwrap().at.either(), None);
    assert_eq!(names(&flight), Vec::<String>::new());
}

/// Across the date line what is near is near, and what lies on the same latitude all round the earth takes nothing from
/// it.
///
/// [2: MAP-270 limit]
#[test]
fn the_region_goes_over_the_date_line() {
    for (at, there) in [
        (LatLon::new(10.0, 179.95), LatLon::new(10.0, -179.95)),
        (LatLon::new(-10.0, -179.95), LatLon::new(-10.0, 179.95)),
        (LatLon::new(84.8, 0.0), LatLon::new(84.8, 3.0)),
        (LatLon::new(-84.8, 0.0), LatLon::new(-84.8, -3.0)),
    ] {
        let of = |name: &str, at| {
            let mut its = airport(name, Some(9_000.0), false);
            its.point.at = at;
            its
        };
        let round = (0..900).map(|place| {
            let lon_deg = 20.0 + f64::from(place) / 10.0;
            of(&std::format!("R{place}"), LatLon::new(at.lat_deg, lon_deg))
        });
        let mut region = Region {
            airports: round.collect(),
            ..Region::default()
        };
        region.airports.push(of("NEAR", there));
        let mut flight = flight();
        flight.at = Some(at);
        settle(&mut flight, &region, &[]);
        assert_eq!(names(&flight), ["NEAR"], "{at:?}");
        assert!(!marks(&flight).is_cut());
    }
}

/// Near a pole there is no map: nothing is asked for, and what was there is gone.
///
/// [2: MAP-289 invalid]
#[test]
fn near_a_pole_there_is_no_map() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    region.asked();
    for (lat_deg, has_map) in [
        (85.01, false),
        (84.99, true),
        (90.0, false),
        (-84.99, true),
        (-85.01, false),
        (-90.0, false),
        (0.0, true),
    ] {
        flight.at = Some(LatLon::new(lat_deg, 0.0));
        settle(&mut flight, &region, &[]);
        let map = map(&flight, ON).unwrap();
        assert_eq!(map.middle().is_some(), has_map, "{lat_deg}");
        assert_eq!(map.is_off_maps(), !has_map, "{lat_deg}");
        assert_eq!(region.asked().is_empty(), !has_map, "{lat_deg}");
        assert!(has_map || names(&flight).is_empty(), "{lat_deg}");
    }
    assert_eq!(names(&flight).len(), 9);
    // Of a place that nobody knows that is not said.
    flight.at = None;
    flight.says.ground_kt = None;
    settle(&mut flight, &region, &[]);
    let map = map(&flight, ON).unwrap();
    assert!(map.middle().is_none() && !map.is_off_maps());
}
