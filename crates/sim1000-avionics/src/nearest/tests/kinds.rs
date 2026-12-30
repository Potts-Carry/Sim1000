// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lists of other waypoints than airports, and the signs in a list.

use super::*;

/// Each list has its own kind, and another list begins at its top.
#[test]
fn a_list_has_the_waypoints_of_its_kind() {
    let points = vec![
        point("BVO", PointKind::Vor, 30.0),
        point("AWAY", PointKind::Vor, 201.0),
        point("TOP", PointKind::Vor, 10.0),
        point("HORRO", PointKind::Fix, 5.0),
    ];
    let mut crew = Crew::new(Wanted::Points(PointKind::Vor), around(many(3), points));
    assert_eq!(crew.at(0.0), ["TOP", "BVO"]);
    assert!(crew.nearest.turn(1));
    crew.wanted = Wanted::Points(PointKind::Fix);
    assert_eq!(crew.at(0.0), ["HORRO"]);
    crew.wanted = AIRPORTS;
    assert_eq!(crew.at(0.0), ["K01", "K02", "K03"]);
    assert_eq!(crew.selected(), "K01");
    assert!(crew.nearest.turn(1));
    // Other airports are still airports, and the selected one stays.
    let longer = AirportCriteria {
        runway_ft: 5_001.0,
        ..WANTED
    };
    crew.database.fields[2].runways[0].0 = 6_000.0;
    crew.wanted = Wanted::Airports(longer);
    assert_eq!(crew.at(0.0), ["K02", "K03"]);
    assert_eq!(crew.selected(), "K02");
}

/// The waypoints of the crew change without a database.
#[test]
fn the_nearest_of_the_crew_are_those_that_it_has_now() {
    let own = |ident: &str, north_nm: f64| UserPoint {
        ident: Ident::new(ident).unwrap(),
        at: place(north_nm),
        reference: Reference::Place,
        comment: Comment::new("").unwrap(),
        is_temporary: false,
    };
    let mut crew = Crew::new(
        Wanted::Points(PointKind::User),
        around(Vec::new(), Vec::new()),
    );
    assert_eq!(crew.nobody(there(0.0)), Nobody::NoneNear);
    for (ident, north) in [("A", 30.0), ("B", 10.0), ("C", 201.0), ("D", 20.0)] {
        assert!(crew.points.add(own(ident, north)));
    }
    assert_eq!(crew.at(0.0), ["B", "D", "A"]);
    crew.nearest.hold();
    assert_eq!(crew.selected(), "B");
    // More of them than the list has room for.
    for number in 0..MOST {
        let ident = format!("N{number:02}");
        assert!(crew.points.add(own(&ident, 40.0 + number as f64)));
    }
    assert_eq!(crew.at(0.0), ["B", "D", "A"]);
    assert_eq!(crew.list().all, MOST);
    assert_eq!(crew.database.asked.get(), 0);
}

#[test]
fn a_list_around_a_reckoned_place_says_so() {
    let mut crew = Crew::new(AIRPORTS, around(many(3), Vec::new()));
    crew.go(Placed::Reckoned(there(0.0)));
    assert!(crew.list().is_reckoned);
    assert_eq!(crew.seen(), ["K01", "K02", "K03"]);
    crew.at(0.0);
    assert!(!crew.list().is_reckoned);
}

/// The sign in the list is the one that the airport has on the map.
///
/// [2: MAP-144]
#[test]
fn a_listed_airport_without_a_paved_runway_has_its_sign() {
    for (surface, is_soft) in [
        (RunwaySurface::Hard, false),
        (RunwaySurface::Turf, true),
        (RunwaySurface::Water, true),
        (RunwaySurface::Unknown, false),
    ] {
        let mut field = field("GRASS", 2.0, 4_000.0);
        field.runways[0].1 = surface;
        let around = around(vec![field], Vec::new());
        let mut sign = None;
        let is_there = around.airport("GRASS", &mut |airport| {
            sign = Some(Near::airport(airport, &around).sign);
        });
        assert_eq!(is_there, Ok(true));
        assert_eq!(sign.unwrap().is_soft, is_soft, "{surface:?}");
    }
}
