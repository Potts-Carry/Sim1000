// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew enters is looked for in the database.

use std::string::ToString;

use avionics_base::navdata::NavDbError;

use super::*;
use crate::waypoint::tests::{Failing, Lacking, few};

/// An empty plan with a database beside the two waypoints of the crew.
pub(super) fn tried() -> Tried {
    Tried {
        database: Box::new(few()),
        ..Tried::empty()
    }
}

/// So many clicks of the small ring from the blank to a letter, one after the other.
pub(super) fn letters(tried: &mut Tried, clicks: &[i8]) {
    // The first click opens the entry.
    tried.small(1);
    for (place, clicks) in clicks.iter().enumerate() {
        tried.large(i8::from(place > 0));
        tried.small(*clicks);
    }
}

/// The letters of the entry, and what it has found.
pub(super) fn entry(tried: &Tried) -> (String, Option<Found>) {
    let Some(PlanWindow::Entry { search, found, .. }) = tried.window() else {
        panic!("{:?}", tried.window());
    };
    let letters = search.ident.letters.map(char::from).iter().collect();
    (letters, found)
}

/// The rest of the name comes by itself behind the cursor, and goes again where nothing begins so. K and A are
/// 11 clicks and one from the blank.
#[test]
fn the_rest_of_the_name_comes_with_every_letter() {
    let mut tried = tried();
    letters(&mut tried, &[11]);
    let (word, found) = entry(&tried);
    assert_eq!(
        (&*word, &*found.unwrap().waypoint.ident),
        ("KAAA  ", "KAAA")
    );
    // The cursor goes on to a letter that is there already.
    tried.large(3);
    assert_eq!(entry(&tried).0, "KAAA  ");
    tried.small(14);
    let (word, found) = entry(&tried);
    assert_eq!(
        (&*word, &*found.unwrap().waypoint.ident),
        ("KAAO  ", "KAAO")
    );
    tried.small(1);
    assert_eq!(entry(&tried), ("KAAP  ".to_string(), None));
    // A blank ends the name, and what stood behind it is gone.
    tried.large(-2);
    tried.small(-1);
    assert_eq!(entry(&tried), ("K     ".to_string(), None));
}

/// The airport is in the plan as the database has it.
#[test]
fn a_waypoint_of_the_database_goes_into_the_plan() {
    let mut tried = tried();
    letters(&mut tried, &[11]);
    tried.enter();
    assert_eq!(tried.window(), None);
    let legs = tried.plan.navigation().plan().legs();
    assert_eq!(legs[0].ends_at(), Some(&few().0[1].0));
}

/// The nearest is highlighted first. Taking back closes the window, and another one can be chosen.
#[test]
fn of_several_with_one_name_the_crew_chooses() {
    let mut tried = tried();
    letters(&mut tried, &[9]);
    let (word, found) = entry(&tried);
    assert_eq!((&*word, found.unwrap().has_others), ("IA    ", true));
    tried.enter();
    let regions = |tried: &Tried| {
        let Some(PlanWindow::Duplicates { all, .. }) = tried.window() else {
            panic!("{:?}", tried.window());
        };
        let regions = all.lines.iter().flatten().map(|one| one.region.to_string());
        (all.selected, regions.collect::<Vec<_>>())
    };
    let by_distance = ["NEAR", "MIDDLE", "FAR"].map(String::from).to_vec();
    assert_eq!(regions(&tried), (0, by_distance.clone()));
    assert!(tried.clear());
    assert_eq!((tried.window(), tried.names().len()), (None, 0));

    letters(&mut tried, &[9]);
    tried.enter();
    tried.small(1);
    tried.large(1);
    assert_eq!(regions(&tried), (2, by_distance));
    tried.enter();
    assert_eq!(tried.window(), None);
    let legs = tried.plan.navigation().plan().legs();
    assert_eq!(&*legs[0].ends_at().unwrap().region, "FAR");
}

/// The other display deletes the highlighted waypoint of the crew: the window shows what is there now, and
/// only the next confirmation takes it.
#[test]
fn a_waypoint_that_is_gone_meanwhile_is_not_taken() {
    let mut tried = tried();
    assert!(tried.points.make(name("IA"), LatLon::new(0.6, 0.0)));
    letters(&mut tried, &[9]);
    tried.enter();
    tried.points.delete(name("IA"));
    tried.enter();
    assert!(tried.names().is_empty());
    let Some(PlanWindow::Duplicates { all, .. }) = tried.window() else {
        panic!("{:?}", tried.window());
    };
    assert_eq!((all.all, all.chosen().unwrap().kind), (3, PointKind::Ndb));
    tried.enter();
    assert_eq!(tried.names(), ["IA"]);
}

/// Two are enough to be asked. The way is that to the one that is highlighted.
#[test]
fn of_two_with_one_name_the_crew_chooses_too() {
    let mut tried = tried();
    let mut two = few();
    two.0.remove(3);
    tried.database = Box::new(two);
    letters(&mut tried, &[9]);
    tried.enter();
    let far = |tried: &Tried| {
        let window = tried
            .work
            .window(Placed::Measured((tried.here, None)), false);
        let Some(PlanWindow::Duplicates { all, way }) = window else {
            panic!("{window:?}");
        };
        (
            all.all,
            way.measured().unwrap().distance_nm.unwrap().round(),
        )
    };
    // From half a degree north to two degrees and to five.
    assert_eq!(far(&tried), (2, 90.0));
    tried.small(1);
    assert_eq!(far(&tried), (2, 270.0));
}

/// The list stays while one is left, and goes with the last one.
#[test]
fn the_window_goes_when_none_of_the_name_is_left() {
    let mut tried = tried();
    assert!(tried.points.make(name("IA"), LatLon::new(0.6, 0.0)));
    letters(&mut tried, &[9]);
    tried.enter();
    tried.points.delete(name("IA"));
    tried.database = Box::new(EmptyNavDb);
    tried.small(1);
    assert!(matches!(
        tried.window(),
        Some(PlanWindow::Duplicates { all, .. }) if all.all == 4
    ));
    tried.enter();
    assert_eq!((tried.window(), tried.names().len()), (None, 0));
}

/// The other display takes out the line on which the entry was opened, while the crew chooses among several. The key
/// that confirms does not put the waypoint anywhere else.
#[test]
fn a_choice_goes_with_its_line() {
    let mut tried = Tried {
        database: Box::new(few()),
        ..Tried::new()
    };
    tried.large(1);
    letters(&mut tried, &[9]);
    tried.enter();
    assert!(matches!(
        tried.window(),
        Some(PlanWindow::Duplicates { .. })
    ));
    let one = tried.plan.navigation().plan().legs()[1].id();
    let left = tried.names().len() - 1;
    let removed = tried.plan.carry_out(&PlanCommand::Remove(one), tried.here);
    assert_eq!(removed, Ok(true));
    tried.enter();
    assert_eq!(tried.window(), Some(PlanWindow::Modified));
    tried.enter();
    assert_eq!((tried.window(), tried.names().len()), (None, left));
}

/// A blank ends the name. The cursor does not go beyond it but to the other fields, so that none is left among
/// the letters.
#[test]
fn no_letter_comes_behind_a_blank() {
    let mut tried = tried();
    letters(&mut tried, &[11]);
    tried.large(1);
    tried.small(-1);
    assert_eq!(entry(&tried).0, "K     ");
    tried.large(3);
    tried.large(-2);
    tried.small(1);
    assert_eq!(entry(&tried).0, "KAAA  ");
    tried.enter();
    assert_eq!(tried.names(), ["KAAA"]);
}

/// Of the waypoints that the database gives before it fails none is offered, and none is made in place of one
/// that it may have. [2: WPT-105 failure]
#[test]
fn a_database_that_cannot_be_read_is_told() {
    for given in 0..4 {
        let mut tried = tried();
        tried.database = Box::new(Failing(few(), given, NavDbError::Unreadable));
        letters(&mut tried, &[11, 1, 1, 1]);
        assert_eq!(entry(&tried), ("KAAA  ".to_string(), None));
        tried.enter();
        let told = Some(PlanWindow::Fault(PlanFault::DatabaseUnreadable));
        assert_eq!(tried.window(), told);
        if given % 2 == 0 {
            tried.enter();
        } else {
            assert!(tried.clear());
        }
        assert_eq!((tried.window(), tried.names().len()), (None, 0));
        assert_eq!(tried.points.all().len(), 2);
    }
}

/// So it is with the facility and with the city, of which the cursor passes the identifier and the facility.
#[test]
fn a_database_that_cannot_be_read_is_told_with_a_name_too() {
    let told = Some(PlanWindow::Fault(PlanFault::DatabaseUnreadable));
    for (fields, letter, given) in [(1, 3, 0), (1, 3, 1), (2, 23, 0), (2, 23, 1)] {
        let mut tried = tried();
        tried.database = Box::new(Failing(few(), given, NavDbError::Unreadable));
        tried.small(1);
        tried.large(fields);
        tried.small(letter);
        assert_eq!(entry(&tried).1, None);
        tried.enter();
        assert_eq!(tried.window(), told);
        assert!(tried.names().is_empty());
    }
    let mut lacking = tried();
    lacking.database = Box::new(Lacking(few()));
    lacking.small(1);
    lacking.large(2);
    // With X no city begins that can be read, and with W one does.
    lacking.small(24);
    lacking.enter();
    assert_eq!(lacking.window(), told);
    lacking.enter();
    lacking.small(1);
    lacking.large(2);
    lacking.small(23);
    lacking.enter();
    assert_eq!(lacking.names(), ["KAAO"]);
}

/// The other display deletes what an entry has found, or makes what it has not. The window shows what is there
/// now, and only the next confirmation counts.
#[test]
fn an_entry_follows_what_the_other_display_does() {
    let mut tried = Tried::empty();
    let shown = |tried: &Tried| {
        let (word, found) = entry(tried);
        (word, found.map(|found| found.waypoint.ident))
    };
    // B and BARN are there, and the letter is a B.
    letters(&mut tried, &[2]);
    assert_eq!(shown(&tried), ("B     ".to_string(), Some(name("B"))));
    tried.points.delete(name("B"));
    tried.enter();
    assert_eq!(shown(&tried), ("BARN  ".to_string(), Some(name("BARN"))));
    tried.points.delete(name("BARN"));
    tried.enter();
    assert_eq!(shown(&tried), ("B     ".to_string(), None));
    assert!(tried.points.make(name("B"), LatLon::new(1.7, 0.1)));
    tried.enter();
    assert_eq!(shown(&tried), ("B     ".to_string(), Some(name("B"))));
    assert!(tried.names().is_empty());
    tried.enter();
    assert_eq!(tried.names(), ["B"]);
}

/// A name that nothing has can still be given to a new waypoint of the crew.
#[test]
fn what_nobody_knows_is_made() {
    let mut tried = tried();
    // From the A that has come behind the K.
    letters(&mut tried, &[11, 23]);
    tried.enter();
    assert_eq!(tried.asks(), Some((PlanQuestion::Make(name("KX")), true)));
}

/// The one that is shown goes into the plan, though another airport has the same city. The large ring goes past
/// the empty identifier and the name of the facility. Of the name nothing is made where nothing has it.
///
/// [2: WPT-002]
#[test]
fn one_that_is_found_by_its_city_goes_into_the_plan() {
    let mut tried = tried();
    tried.small(1);
    tried.large(2);
    // W for Wichita, and X, with which no city begins.
    tried.small(24);
    tried.enter();
    let still = entry(&tried);
    assert_eq!(still, ("      ".to_string(), None));
    tried.small(-1);
    assert_eq!(&*entry(&tried).1.unwrap().waypoint.ident, "KAAO");
    tried.enter();
    assert_eq!(tried.window(), None);
    assert_eq!(tried.names(), ["KAAO"]);
}
