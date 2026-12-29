// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the pages say of a waypoint that the database has and cannot read.

use super::*;

/// With one entry that cannot be read.
fn without(unread: &'static str, page: usize, changes: &[Change<'_>]) -> Crew {
    let mut crew = Crew::new(changes);
    crew.world.unread = Some(unread);
    crew.open(page);
    crew
}

/// The aircraft stands on it. The next airport, thirty miles away, is not the one where it is.
///
/// [2: WPT-011 failure]
#[test]
fn another_airport_does_not_stand_for_the_one_that_cannot_be_read() {
    let mut crew = Crew::new(&[]);
    crew.world.unread = Some("KLSD");
    crew.flight.at = Some(LatLon::new(0.5, 0.0));
    crew.open(0);
    assert_eq!((crew.ident(), crew.page().is_unreadable), (None, true));
    crew.work(&[Act::Clear]);
    assert!(!crew.page().is_unreadable);
    // Where the aircraft stands it is not asked for again.
    crew.world.unread = None;
    crew.work(&[]);
    assert_eq!(crew.ident(), None);
    crew.world.unread = Some("KLSD");
    // It was told once, and is not told again at every mile.
    crew.flight.at = Some(LatLon::new(0.6, 0.0));
    crew.work(&[]);
    assert_eq!((crew.ident(), crew.page().is_unreadable), (None, false));
    // Another airport that is nearer now is the one.
    crew.flight.at = Some(LatLon::new(0.0, 0.8));
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KEST"));
}

/// [2: WPT-107 failure]
#[test]
fn an_airport_that_is_not_shown_is_not_told_of() {
    let crew = without("KLSD", 0, &[&over_the_large_to_the_bare]);
    assert_eq!(crew.ident(), some("KEST"));
    assert!(crew.page().facts.is_some());
    assert!(!crew.page().is_unreadable);
}

/// Of the waypoint at the end of the plan only its place is known.
///
/// [2: WPT-107 failure]
#[test]
fn an_airport_whose_facts_cannot_be_read_says_so() {
    let mut crew = without("KEST", 0, &[&over_the_large_to_the_bare]);
    assert_eq!(crew.ident(), some("KEST"));
    assert_eq!((crew.page().facts, crew.page().is_unreadable), (None, true));
    crew.work(&[Act::Enter]);
    crew.work(&[]);
    assert!(!crew.page().is_unreadable);
    // A page that is opened anew asks anew.
    crew.world.unread = None;
    crew.open(1);
    crew.open(0);
    assert!(crew.page().facts.is_some());
    assert!(!crew.page().is_unreadable);
}

/// The nearest one of those that can be read is not told as the nearest.
///
/// [2: WPT-053 failure] [2: WPT-057 failure]
#[test]
fn the_nearest_beside_a_waypoint_is_not_another_one() {
    for (page, ident, unread) in [(1, "HORRO", "TOP"), (3, "TOP", "KLSD")] {
        let mut crew = without(unread, page, &[]);
        crew.enter(ident);
        let page = crew.page();
        assert_eq!((page.facts, page.is_unreadable), (None, true), "{ident}");
        assert_eq!(crew.ident(), some(ident));
    }
}

/// While letters are entered many waypoints come past, and the crew is told of the one that it takes.
#[test]
fn it_is_told_only_of_the_waypoint_that_is_chosen() {
    let mut crew = Crew::on(3, &[]);
    crew.world.unread = Some("KLSD");
    crew.work(&[Act::PushFms, Act::SmallFms(1)]);
    for _ in 0..40 {
        assert!(!crew.page().is_unreadable);
        if crew.page().waypoint.is_some() {
            break;
        }
        crew.work(&[Act::SmallFms(1)]);
    }
    assert!(crew.page().waypoint.is_some());
    crew.work(&[Act::Enter]);
    assert!(crew.page().search.is_whole());
    assert!(crew.page().is_unreadable);
}

/// What the page says goes with the menu that comes over it.
#[test]
fn the_menu_takes_away_what_the_page_says() {
    let mut crew = without("KEST", 0, &[&over_the_large_to_the_bare]);
    assert!(crew.page().is_unreadable);
    crew.work(&[Act::Menu]);
    assert!(!crew.page().is_unreadable);
    crew.work(&[Act::Clear]);
    assert!(!crew.page().is_unreadable);
}
