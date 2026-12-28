// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the pages have of the waypoints that are no airports.

use super::*;

/// The radial is counted from the magnetic north at the VOR, and not at the intersection.
///
/// [2: WPT-053]
#[test]
fn an_intersection_has_the_nearest_vor_with_its_radial() {
    let mut crew = Crew::on(1, &[]);
    assert_eq!(crew.page().facts, None);
    crew.enter("HORRO");
    let Some(Facts::Intersection(Some(nearest))) = crew.page().facts else {
        panic!("{:?}", crew.page().facts);
    };
    assert_eq!(nearest.waypoint.ident, *"TOP");
    let [there, _] = EAST_DEG;
    let radial = nearest.way.bearing.unwrap().0;
    // Half a degree along a parallel: the great circle begins less than half a minute of arc aside.
    assert!((radial - (90.0 - there)).abs() < 0.01, "{radial}");
    let far = nearest.way.distance_nm.unwrap();
    assert!((far - 30.0).abs() < 0.1, "{far}");

    // One that is farther than any list goes is none.
    let is_far = |navaid: &world::Navaid| navaid.0.at.lat_deg == 3.0;
    crew.world.navaids.retain(is_far);
    let at_the_edge = |north| NavPoint {
        khz: None,
        ..at("EDGE", PointKind::Vor, [north, 0.2])
    };
    crew.world
        .others
        .push(at("ALONE", PointKind::Fix, [0.0, 0.2]));
    crew.work(&[Act::PushFms]);
    // The VOR that is left is more than 200 nautical miles away, or just not.
    for (north, is_there) in [(3.4, false), (3.3, true)] {
        crew.world.navaids[0].0 = at_the_edge(north);
        crew.enter("ALONE");
        let Some(Facts::Intersection(nearest)) = crew.page().facts else {
            panic!("{:?}", crew.page().facts);
        };
        assert_eq!(nearest.is_some(), is_there);
        // What the page has stays until it is opened anew.
        crew.work(&[Act::PushFms, Act::FlightPlan]);
        crew.work(&[Act::FlightPlan]);
    }
}

/// [2: WPT-054] [2: WPT-057] [2: WPT-058]
#[test]
fn a_navaid_has_its_class_what_it_sends_and_the_nearest_airport() {
    let mut crew = Crew::on(3, &[]);
    for (ident, khz, sent, of) in [
        ("TOP", 117_800, NavaidKind::Vortac, Some(StationClass::Low)),
        ("BVO", 117_900, NavaidKind::VorDme, None),
    ] {
        crew.enter(ident);
        crew.work(&[Act::PushFms]);
        let waypoint = crew.page().waypoint.unwrap();
        assert_eq!((waypoint.khz(), waypoint.sends), (Some(khz), Some(sent)));
        let Some(Facts::Navaid {
            class,
            variation_deg,
            airport,
        }) = crew.page().facts
        else {
            panic!("{:?}", crew.page().facts);
        };
        assert_eq!(class, of);
        let [there, elsewhere] = EAST_DEG;
        let east = if ident == "TOP" { there } else { elsewhere };
        assert_eq!(variation_deg, Some(east));
        let nearest = airport.unwrap();
        assert_eq!(nearest.waypoint.ident, *"KLSD");
        // It lies to the south.
        let bearing = nearest.way.bearing.unwrap().0;
        assert!((bearing - (180.0 - east)).abs() < 1e-6, "{bearing}");
    }
}

/// Another navaid at the same place has another name, or another kind.
///
/// [2: WPT-064]
#[test]
fn a_navaid_sends_what_it_sends_itself_and_not_what_another_does_there() {
    for (ident, kind) in [("ILS", PointKind::Vor), ("TOP", PointKind::Ndb)] {
        let mut crew = Crew::on(3, &[]);
        let beside = world::Navaid(at(ident, kind, [1.0, 0.0]), NavaidKind::Dme, "", None);
        crew.world.navaids.insert(0, beside);
        crew.enter("TOP");
        let sends = crew.page().waypoint.unwrap().sends;
        assert_eq!(sends, Some(NavaidKind::Vortac), "{ident}");
    }
}

/// The way to a visual reporting point is that from the aircraft.
#[test]
fn a_visual_point_has_the_way_to_it() {
    let mut crew = Crew::on(4, &[]);
    crew.enter("AADIV");
    let page = crew.page();
    assert_eq!(page.facts, Some(Facts::VisualPoint));
    assert_eq!(&*page.waypoint.unwrap().name, "Old Mill");
    let far = page.way.either().distance_nm.unwrap();
    assert!((far - 30.0).abs() < 0.1, "{far}");
    assert!((page.way.either().bearing.unwrap().0 - 80.0).abs() < 1e-6);
}
