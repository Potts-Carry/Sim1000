// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{NavDb, NavDbError, PointKind};

use super::*;
use crate::user_points::UserPoints;
use crate::waypoint::tests::{Failing, Few, Lacking, few, point};

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

fn near(north: f64) -> Option<LatLon> {
    Some(LatLon::new(north, 0.0))
}

/// The crew's own waypoint of this name, so far north.
fn own(name: &str, north: f64) -> UserPoints {
    let mut points = UserPoints::default();
    assert!(points.make(ident(name), LatLon::new(north, 0.0)));
    points
}

/// What a window shows for this name.
fn shown(points: &UserPoints, database: &dyn NavDb, name: &str) -> Found {
    let index = Index::new(points, database, near(0.0));
    index.beginning(name).unwrap()
}

/// The list of the beacons, with this one highlighted.
fn beacons(points: &UserPoints, selected: usize) -> Duplicates {
    let few = few();
    let index = Index::new(points, &few, near(0.0));
    index.duplicates(ident("IA"), selected, 0).unwrap()
}

fn failing() -> Failing {
    Failing(few(), 0, NavDbError::Unreadable)
}

#[test]
fn one_of_several_that_is_alone_now_is_the_one_that_was_shown() {
    let found = shown(&own("KAAA", 40.0), &few(), "KAAA");
    assert_eq!(
        (found.waypoint.kind, found.has_others),
        (PointKind::Airport, true)
    );
    let (points, few) = (UserPoints::default(), few());
    let index = Index::new(&points, &few, near(0.0));
    let confirmed = index.confirm(ident("KAAA"), Some(&found));
    assert_eq!(confirmed, Confirmed::It(found.waypoint));
}

/// Another edition of the database has it elsewhere.
#[test]
fn another_one_of_that_name_is_shown_before_it_is_taken() {
    let points = UserPoints::default();
    let found = shown(&points, &few(), "KAAA");
    let elsewhere = Few(std::vec![(point("KAAA", PointKind::Airport, 7.0), "")]);
    let index = Index::new(&points, &elsewhere, near(0.0));
    let Confirmed::Another(other) = index.confirm(ident("KAAA"), Some(&found)) else {
        panic!("it was not shown yet");
    };
    assert_eq!(
        (other.waypoint.at, other.has_others),
        (LatLon::new(7.0, 0.0), false)
    );
}

/// The crew has made one of that name meanwhile, which is not the one that is shown.
///
/// [2: WPT-105 failure]
#[test]
fn a_new_one_of_the_crew_does_not_hide_that_the_database_has_failed() {
    let found = shown(&UserPoints::default(), &few(), "KAAA");
    let (points, failing) = (own("KAAA", 0.6), failing());
    let index = Index::new(&points, &failing, near(0.0));
    let confirmed = index.confirm(ident("KAAA"), Some(&found));
    assert_eq!(confirmed, Confirmed::Unreadable);
}

/// The nearest was highlighted, and another is the nearest now.
#[test]
fn the_highlighted_one_is_confirmed_wherever_the_aircraft_is_by_then() {
    let (points, few) = (UserPoints::default(), few());
    let all = beacons(&points, 0);
    let index = Index::new(&points, &few, near(9.0));
    let Confirmed::It(waypoint) = index.confirm_of(&all) else {
        panic!("it is there");
    };
    assert_eq!(waypoint.at, LatLon::new(2.0, 0.0));
}

/// The database answers, and can read none of the entries, or fewer than before. The list does not go, nor does it
/// become shorter, without a word.
///
/// [2: WPT-105 failure]
#[test]
fn a_list_that_loses_what_cannot_be_read_says_so() {
    let beacon = |north| (point("IA", PointKind::Ndb, north), "");
    let torn = |norths: &[f64]| Lacking(Few(norths.iter().copied().map(beacon).collect()));
    let (none, own) = (UserPoints::default(), own("IA", 0.6));
    for (points, left) in [(&none, &[][..]), (&none, &[2.5, 5.5]), (&own, &[])] {
        let lacking = torn(left);
        let index = Index::new(points, &lacking, near(0.0));
        let confirmed = index.confirm_of(&beacons(points, 1));
        assert_eq!(confirmed, Confirmed::Unreadable, "{left:?}");
    }
    // That of the crew can always be read.
    let lacking = torn(&[]);
    let index = Index::new(&own, &lacking, near(0.0));
    assert!(matches!(
        index.confirm_of(&beacons(&own, 0)),
        Confirmed::It(waypoint) if waypoint.kind == PointKind::User
    ));
    // As many as before, so nothing is missing.
    let lacking = torn(&[2.5, 5.5, 9.5]);
    let index = Index::new(&none, &lacking, near(0.0));
    assert!(matches!(
        index.confirm_of(&beacons(&none, 1)),
        Confirmed::Several(all) if all.all == 3
    ));
}
