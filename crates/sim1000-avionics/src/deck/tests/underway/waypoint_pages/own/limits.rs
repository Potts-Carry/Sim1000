// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields at their limits, and a waypoint or a display that goes while one of them is entered.

use super::edited::PRESENT;
use super::*;
use crate::user_page::Form;

/// [2: WPT-119 limit]
#[test]
fn the_fields_take_what_there_is_and_nothing_beyond() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Radial(0));
    // North is 360 as it is written, and nought is the same.
    for figures in ["3600", "0000"] {
        crew.go_to(Field::Radial(0));
        crew.figures(figures);
        assert_eq!(crew.told().0.tenths, 0);
        assert_eq!(crew.told().0.written_tenths(), 3_600);
        assert!(is_at(&crew.point(), from_top(20.0, 60.0)));
    }
    let point = crew.point();
    crew.go_to(Field::Radial(0));
    crew.figures("3601");
    // It stays there to be corrected.
    assert_eq!(crew.own_cursor().field, Field::Radial(0));
    assert!(crew.own_cursor().number.is_some());
    assert_eq!(crew.point(), point);
    crew.work(&[Act::Clear]);
    crew.go_to(Field::Distance);
    crew.figures("9999");
    assert_eq!(crew.told().1, 9_999);
    assert!(is_at(&crew.point(), from_top(20.0, 999.9)));
    crew.figures("0000");
    assert_eq!(crew.told().1, 0);
    assert!(is_at(&crew.point(), TOP));
}

/// [2: WPT-122 limit]
#[test]
fn a_latitude_ends_at_the_pole_and_a_longitude_at_the_date_line() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    crew.figures("+900000");
    assert!((crew.point().at.lat_deg - 90.0).abs() < 1e-9);
    crew.figures("-1800000");
    assert!((crew.point().at.lon_deg + 180.0).abs() < 1e-9);
    let point = crew.point();
    for (field, beyond) in [(Field::Latitude, "+900001"), (Field::Longitude, "+1800001")] {
        crew.go_to(field);
        crew.figures(beyond);
        assert_eq!(crew.own_cursor().field, field);
        assert_eq!(crew.point(), point);
        crew.work(&[Act::Clear]);
    }
}

/// A place that is confirmed without a change stays exactly where it is, and not where its figures would have it.
///
/// [2: WPT-119]
#[test]
fn what_is_confirmed_without_a_change_moves_nothing() {
    let mut crew = Crew::new(&[]);
    let at = LatLon::new(0.123_456, -0.345_678);
    crew.flight.at = Some(at);
    crew.open_own();
    crew.work(&[Act::PushFms]);
    crew.make("A");
    for field in [
        Field::Kind,
        Field::Station(0),
        Field::Radial(0),
        Field::Distance,
    ] {
        crew.go_to(field);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.point().at, at);
    }
    // Nor does an entry that says the same, or another kind of the reference.
    let (from, _) = crew.told();
    crew.go_to(Field::Radial(0));
    crew.figures(&std::format!("{:04}", from.tenths));
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    for _ in 0..2 {
        crew.work(&[Act::Enter]);
    }
    assert_eq!(crew.point().reference, Reference::Place);
    assert_eq!(crew.point().at, at);
}

/// The kinds do not go round.
///
/// [2: WPT-087 limit]
#[test]
fn a_kind_that_is_not_confirmed_changes_nothing() {
    let mut crew = Crew::with_own("A");
    let point = crew.point();
    let kind = |crew: &Crew| crew.own().form.unwrap().kind;
    crew.go_to(Field::Kind);
    for (clicks, to) in [
        (-3, ReferenceKind::Radials),
        (1, ReferenceKind::Distance),
        (3, ReferenceKind::Place),
    ] {
        crew.work(&[Act::SmallFms(clicks)]);
        assert_eq!(kind(&crew), to);
        assert_eq!(crew.point(), point);
    }
    for leave in [&[Act::Clear][..], &[Act::PushFms, Act::PushFms]] {
        crew.work(leave);
        assert_eq!(kind(&crew), ReferenceKind::Distance);
        crew.go_to(Field::Kind);
        crew.work(&[Act::SmallFms(1)]);
    }
    crew.work(&[Act::LargeFms(-1)]);
    assert_eq!(kind(&crew), ReferenceKind::Distance);
}

/// The other display works on the same waypoints.
#[test]
fn a_waypoint_that_goes_while_it_is_changed_does_not_come_back() {
    let begin = [Act::SmallFms(1), Act::LargeFms(1)];
    for (field, acts) in [
        (Field::Radial(0), &begin[..]),
        (Field::Station(0), &begin[..]),
        (Field::Kind, &begin[..1]),
    ] {
        for ends in [Act::Enter, Act::Clear, Act::SmallFms(1), Act::LargeFms(1)] {
            let mut crew = Crew::with_own("A");
            crew.go_to(field);
            crew.work(acts);
            crew.flight.deck.counted.points.delete_all();
            crew.work(&[ends]);
            assert_eq!(
                (crew.own().point, crew.own().form),
                (None, None),
                "{ends:?}"
            );
            crew.work(&[Act::Enter]);
            assert!(crew.flight.deck.user_points().all().is_empty());
        }
    }
}

/// Whether it is temporary is no part of what is entered there.
#[test]
fn what_is_entered_of_a_place_leaves_the_rest() {
    let mut crew = Crew::with_own("A");
    let name = Ident::new("A").unwrap();
    crew.go_to(Field::Radial(0));
    crew.work(&[Act::SmallFms(1)]);
    crew.flight.deck.counted.points.turn_temporary(name);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.told().0.tenths, 2_600);
    assert!(crew.point().is_temporary);
}

#[test]
fn what_is_entered_goes_with_the_supply_of_the_display() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Radial(0));
    crew.work(&[Act::SmallFms(1)]);
    crew.volts = 0.0;
    crew.work(&[]);
    crew.has_power_again();
    crew.open_own();
    assert_eq!(crew.own().cursor, None);
    let form = crew.own().form;
    assert!(form.is_none_or(|form| form.radials[0].unwrap().tenths == 1_600));
}

/// Another waypoint of that name does not get what was entered for the one that has gone.
///
/// [2: WPT-119 failure]
#[test]
fn what_was_entered_goes_with_the_waypoint() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Radial(0));
    crew.work(&[Act::SmallFms(1)]);
    crew.flight.deck.counted.points.delete_all();
    crew.work(&[Act::SmallFms(1)]);
    assert!(
        crew.flight
            .deck
            .counted
            .points
            .make(Ident::new("A").unwrap(), TOP)
    );
    crew.work(&[]);
    assert_eq!(crew.own_cursor().number, None);
    assert_eq!(crew.own().form, Some(Form::of(&crew.point())));
}

/// Without a field for the cursor that stands on the kind of the reference.
///
/// [2: WPT-138]
#[test]
fn the_cursor_stands_only_on_a_field_that_is_there() {
    let on_the_second = |crew: &mut Crew| {
        crew.go_to(Field::Kind);
        crew.work(&[Act::SmallFms(-1)]);
        crew.go(4, Field::Station(1));
    };
    // What was chosen is taken back.
    let mut crew = Crew::with_own("A");
    on_the_second(&mut crew);
    crew.work(&[Act::Clear]);
    assert_eq!(crew.own_cursor().field, Field::Kind);
    assert_eq!(crew.own().form.unwrap().kind, ReferenceKind::Distance);
    // The waypoint is put where the aircraft is, and is told from the nearest station then.
    on_the_second(&mut crew);
    crew.look_for("HORRO");
    crew.go_to(Field::Radial(1));
    crew.choose_option(PRESENT);
    assert_eq!(crew.own_cursor().field, Field::Kind);
    // A field that both have keeps the cursor.
    crew.go_to(Field::Radial(0));
    crew.choose_option(PRESENT);
    assert_eq!(crew.own_cursor().field, Field::Radial(0));
}
