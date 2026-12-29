// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Radials, distances and places that the crew enters.

use super::*;

/// Also when the flight plan makes it, on either display, and whatever north the crew has set.
///
/// [2: WPT-087] [2: WPT-118] [2: WPT-125]
#[test]
fn a_new_waypoint_is_told_from_the_nearest_vor() {
    for north in [North::Magnetic, North::True] {
        let mut crew = Crew::new(&[]);
        crew.flight.deck.counted.setup.units.north = north;
        crew.open_own();
        crew.work(&[Act::PushFms]);
        crew.make("A");
        for on in [Display::Flight, Display::MultiFunction] {
            // To C and to D, with which no name of the database begins.
            let letter = if on == Display::Flight { 4 } else { 5 };
            let acts = [
                Act::FlightPlan,
                Act::PushFms,
                Act::SmallFms(letter),
                Act::Enter,
                Act::Enter,
            ];
            // The plan of the flight display has its cursor from the beginning.
            let is_meant = |act: &Act| on == Display::MultiFunction || *act != Act::PushFms;
            for act in acts.into_iter().filter(is_meant) {
                crew.give(&[Hand { on, act }]);
            }
        }
        let all = crew.flight.deck.user_points().all();
        assert_eq!(all.len(), 3);
        for point in all {
            let Reference::Distance(Some((from, far))) = point.reference else {
                panic!("{point:?}");
            };
            assert_eq!(
                (from.ident, from.kind),
                (Ident::new("TOP").unwrap(), PointKind::Vor)
            );
            // To the south of it, where magnetic north lies twenty degrees to the east.
            assert_eq!((from.tenths, far), (1_600, 600), "{north:?}");
            assert_eq!(point.at, LatLon::new(0.0, 0.0));
        }
    }
}

/// [2: WPT-118 invalid]
#[test]
fn without_a_vor_a_new_waypoint_has_an_empty_reference() {
    let nowhere = |crew: &mut Crew| crew.set_east(|_| None);
    let alone = |crew: &mut Crew| crew.world.navaids.clear();
    let unread = |crew: &mut Crew| {
        crew.broken = Some(Failing(few(), 0, NavDbError::Unreadable));
    };
    for lose in [nowhere, alone, unread] {
        let mut crew = Crew::new(&[]);
        crew.open_own();
        crew.work(&[Act::PushFms]);
        lose(&mut crew);
        crew.make("A");
        assert_eq!(crew.point().reference, Reference::Distance(None));
        // There is no radial to be turned, and no distance from nowhere.
        for field in [Field::Radial(0), Field::Distance] {
            crew.go_to(field);
            crew.work(&[Act::SmallFms(1)]);
            assert_eq!(crew.own_cursor().number, None);
        }
        crew.work(&[Act::Enter]);
        assert_eq!(crew.point().at, LatLon::new(0.0, 0.0));
    }
}

/// [2: WPT-087 normal] [2: WPT-097] [2: WPT-119]
#[test]
fn another_radial_and_another_distance_move_it() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Radial(0));
    crew.work(&[Act::SmallFms(1)]);
    // Nothing is moved before it is confirmed.
    assert_eq!(crew.told().0.tenths, 1_600);
    crew.work(&[Act::Clear]);
    assert_eq!(crew.own_cursor().number, None);
    crew.figures("0705");
    assert_eq!(crew.told().0.tenths, 705);
    assert!(is_at(&crew.point(), from_top(90.5, 60.0)));
    assert_eq!(crew.own_cursor().field, Field::Distance);
    crew.figures("0123");
    assert_eq!(crew.told().1, 123);
    assert!(is_at(&crew.point(), from_top(90.5, 12.3)));
    assert_eq!(crew.own_cursor().field, Field::Distance);
}

/// The VOR may go with the next database.
///
/// [2: WPT-120]
#[test]
fn a_waypoint_keeps_its_place_and_its_reference_without_the_database() {
    let mut crew = Crew::with_own("A");
    let point = crew.point();
    crew.world.navaids.clear();
    crew.world.fields.clear();
    crew.work(&[]);
    assert_eq!(crew.point(), point);
    // Its radials can still be turned, for it is known where they lead from.
    crew.go_to(Field::Radial(0));
    crew.figures("0705");
    assert!(is_at(&crew.point(), from_top(90.5, 60.0)));
    assert_eq!(crew.told().0.ident, *"TOP");
}

/// The first is on the parallel of the second, and north of the aircraft.
///
/// [2: WPT-087] [2: WPT-097] [2: WPT-119]
#[test]
fn two_radials_make_a_place() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(-1)]);
    let form = crew.own().form.unwrap();
    assert_eq!(form.kind, ReferenceKind::Radials);
    // The first radial is there already, and the waypoint is what it was until the second is.
    assert!(form.radials[0].is_some() && form.radials[1].is_none());
    assert_eq!(crew.told().1, 600);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.own_cursor().field, Field::Station(0));
    crew.go(2, Field::Station(1));
    crew.look_for("HORRO");
    let both = |crew: &Crew| match crew.point().reference {
        Reference::Radials(both) => both.map(|from| from.tenths),
        other => panic!("{other:?}"),
    };
    // Through where it was: to the southwest, with ten degrees of variation there.
    let southwest = LatLon::new(1.0, 0.5).course_deg(LatLon::new(0.0, 0.0)) - 10.0;
    let [one, other] = both(&crew);
    assert_eq!(one, 1_600);
    assert!((f64::from(other) / 10.0 - southwest).abs() <= 0.05);
    assert_eq!(crew.point().at, LatLon::new(0.0, 0.0));
    assert_eq!(crew.own_cursor().field, Field::Radial(1));

    // To the southeast of the VOR, and to the true south of HORRO.
    crew.go_to(Field::Radial(0));
    crew.figures("1150");
    crew.go_to(Field::Radial(1));
    crew.figures("1700");
    assert_eq!(both(&crew), [1_150, 1_700]);
    let LatLon { lat_deg, lon_deg } = crew.point().at;
    assert!((lat_deg - 0.5).abs() < 0.001 && (lon_deg - 0.5).abs() < 1e-6);
}

/// The waypoint stays, and so does what was entered, so that another radial can be.
///
/// [2: WPT-121]
#[test]
fn the_crew_is_told_that_two_radials_do_not_cross() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(-1)]);
    crew.go(4, Field::Station(1));
    crew.look_for("HORRO");
    let point = crew.point();
    // To the north of HORRO, while the first goes south.
    crew.figures("3500");
    assert_eq!(crew.own().fault, Some(UserFault::NoCrossing));
    assert_eq!(crew.point(), point);
    for back in [Act::Enter, Act::Clear] {
        crew.work(&[back]);
        assert_eq!(crew.own().fault, None);
        let form = crew.own().form.unwrap();
        assert_eq!(form.radials[1].unwrap().tenths, 3_500);
        crew.figures("3500");
        assert_eq!(crew.own().fault, Some(UserFault::NoCrossing));
    }
    crew.work(&[Act::Enter]);
    // The cursor leaves the fields, and with it goes what made no place.
    crew.work(&[Act::LargeFms(9)]);
    crew.go_to(Field::Radial(1));
    let form = crew.own().form.unwrap();
    assert_ne!(form.radials[1].unwrap().tenths, 3_500);
    assert_eq!(crew.point(), point);
}

/// [2: WPT-087] [2: WPT-097] [2: WPT-122]
#[test]
fn a_latitude_and_a_longitude_make_a_place() {
    for (format, latitude, longitude) in [
        (PositionFormat::Minutes, "-013015", "+1793045"),
        (PositionFormat::Seconds, "-0130150", "+17930450"),
    ] {
        let mut crew = Crew::with_own("A");
        crew.flight.deck.counted.setup.units.position = format;
        crew.go_to(Field::Kind);
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        assert_eq!(crew.point().reference, Reference::Place);
        assert_eq!(crew.point().at, LatLon::new(0.0, 0.0));
        assert_eq!(crew.own_cursor().field, Field::Latitude);
        crew.figures(latitude);
        assert_eq!(crew.own_cursor().field, Field::Longitude);
        crew.figures(longitude);
        let small = match format {
            PositionFormat::Minutes => [30.15, 30.45].map(|minutes| minutes / 60.0),
            PositionFormat::Seconds => [15.0, 45.0].map(|seconds| 0.5 + seconds / 3_600.0),
        };
        let LatLon { lat_deg, lon_deg } = crew.point().at;
        assert!((lat_deg + 1.0 + small[0]).abs() < 1e-9, "{lat_deg}");
        assert!((lon_deg - 179.0 - small[1]).abs() < 1e-9, "{lon_deg}");
        assert_eq!(crew.point().reference, Reference::Place);
    }
}
