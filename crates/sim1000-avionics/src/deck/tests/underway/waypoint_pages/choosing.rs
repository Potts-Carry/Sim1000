// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How a waypoint gets onto its page, and how long it stays there.

use avionics_base::navdata::NavDbError;

use super::*;
use crate::setup::North;
use crate::user_page::Entry;
use crate::user_points::{Comment, Reference, UserPoint};
use crate::waypoint::Field;
use crate::waypoint::tests::few;

impl Crew {
    /// Enters an identifier letter by letter with the cursor of the page, and confirms it.
    pub(super) fn enter(&mut self, ident: &str) {
        if self.page().cursor.is_none() {
            self.work(&[Act::PushFms]);
        }
        for (place, letter) in ident.bytes().enumerate() {
            if place > 0 {
                self.work(&[Act::LargeFms(1)]);
            }
            // As many clicks as it takes, one after the other.
            for _ in 0..40 {
                let has_begun = place > 0 || !self.page().search.is_whole();
                if has_begun && self.letter(place) == letter {
                    break;
                }
                self.work(&[Act::SmallFms(1)]);
            }
            assert_eq!(self.letter(place), letter, "{ident}");
        }
        self.work(&[Act::Enter]);
    }

    fn letter(&self, place: usize) -> u8 {
        let Entry { letters, .. } = self.page().search.ident;
        letters[place]
    }

    /// Goes with the small ring until the page has what is meant.
    fn turn_to(&mut self, is_meant: impl Fn(&WaypointPage) -> bool) {
        for _ in 0..40 {
            if is_meant(&self.page()) {
                return;
            }
            self.work(&[Act::SmallFms(1)]);
        }
        panic!("{:?}", self.page().waypoint);
    }
}

/// Only what is confirmed stays, and only a waypoint of the kind of the page is found.
///
/// [2: WPT-030] [2: WPT-069]
#[test]
fn an_identifier_brings_its_waypoint() {
    let mut crew = Crew::on(0, &[]);
    crew.enter("KEST");
    assert_eq!(crew.ident(), some("KEST"));
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.page().cursor, None);
    assert_eq!(crew.ident(), some("KEST"));
    // What is begun and not confirmed goes with the cursor, and with the key that takes back.
    for back in [Act::PushFms, Act::Clear] {
        crew.work(&[Act::PushFms, Act::SmallFms(-1)]);
        assert!(!crew.page().search.is_whole());
        crew.work(&[back]);
        assert_eq!(crew.ident(), some("KEST"), "{back:?}");
        assert!(crew.page().search.is_whole());
        if back == Act::Clear {
            crew.work(&[Act::PushFms]);
        }
    }

    // Two navaids of this name are no VOR, and a VOR is no beacon.
    let mut vor = Crew::on(3, &[]);
    vor.enter("TO");
    let waypoint = vor.page().waypoint.unwrap();
    assert_eq!(
        (waypoint.kind, waypoint.khz()),
        (PointKind::Vor, Some(110_000))
    );
}

/// [2: WPT-030 invalid] [2: WPT-069 invalid]
#[test]
fn a_name_that_none_has_is_not_accepted() {
    let mut crew = Crew::on(0, &[]);
    crew.work(&[Act::PushFms, Act::SmallFms(1)]);
    crew.turn_to(|page| page.search.ident.letters[0] == b'Z');
    assert_eq!(crew.page().waypoint, None);
    assert_eq!(crew.page().facts, None);
    crew.work(&[Act::Enter]);
    assert!(!crew.page().search.is_whole());
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.ident(), some("KLSD"));
}

/// By the identifier, by the facility and by the city. What stands on the page stays there.
///
/// [2: WPT-105 failure]
#[test]
fn a_database_that_cannot_be_read_is_told_on_the_page() {
    for (fields, letter) in [(0, 11), (1, 3), (2, 23)] {
        let mut crew = Crew::on(0, &[]);
        crew.broken = Some(Failing(few(), 1, NavDbError::Unreadable));
        crew.work(&[Act::PushFms, Act::LargeFms(fields), Act::SmallFms(letter)]);
        assert_eq!(crew.page().waypoint, None);
        for close in [Act::Enter, Act::Clear] {
            crew.work(&[Act::Enter]);
            assert!(crew.page().is_unreadable);
            let search = crew.page().search;
            crew.work(&[Act::SmallFms(1), Act::LargeFms(1)]);
            assert!(crew.page().is_unreadable);
            crew.work(&[close]);
            let page = crew.page();
            assert_eq!((page.is_unreadable, page.search), (false, search));
        }
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.ident(), some("KLSD"));
    }
}

/// It answers while the letter is entered and fails when it is confirmed, or the other way round.
///
/// [2: WPT-105 failure]
#[test]
fn only_the_waypoint_that_is_shown_comes_on_the_page() {
    let broken = || Some(Failing(few(), 0, NavDbError::Unreadable));
    let mut crew = Crew::on(0, &[]);
    let stood = crew.ident();
    crew.work(&[Act::PushFms, Act::SmallFms(1)]);
    crew.turn_to(|page| page.search.ident.letters[0] == b'K');
    assert!(crew.page().waypoint.is_some());
    crew.broken = broken();
    crew.work(&[Act::Enter]);
    assert!(crew.page().is_unreadable);
    crew.work(&[Act::Enter]);
    crew.broken = None;
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.ident(), stood);

    let mut crew = Crew::on(0, &[]);
    crew.work(&[Act::PushFms, Act::SmallFms(1)]);
    for (place, letter) in "KEST".bytes().enumerate() {
        crew.work(&[Act::LargeFms(i8::from(place > 0))]);
        crew.turn_to(|page| page.search.ident.letters[place] == letter);
    }
    let whole = crew.page().waypoint;
    assert!(whole.is_some());
    crew.broken = broken();
    crew.work(&[Act::SmallFms(1), Act::SmallFms(-1)]);
    assert_eq!(crew.page().waypoint, None);
    crew.broken = None;
    crew.work(&[Act::Enter]);
    assert_eq!(crew.page().waypoint, whole);
    assert!(!crew.page().search.is_whole());
    crew.work(&[Act::Enter]);
    assert!(crew.page().search.is_whole());
    assert_eq!(crew.ident(), some("KEST"));
}

/// [2: WPT-030] [2: WPT-069]
#[test]
fn a_facility_or_a_city_brings_its_airport() {
    for (down, field) in [(1, Field::Facility), (2, Field::City)] {
        let mut crew = Crew::on(0, &[]);
        crew.enter("KEST");
        crew.work(&[Act::LargeFms(down)]);
        assert_eq!(crew.page().search.field, field);
        crew.turn_to(|page| {
            page.waypoint
                .is_some_and(|waypoint| waypoint.ident == *"KLSD")
        });
        crew.work(&[Act::Enter]);
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.ident(), some("KLSD"), "{field:?}");
    }
}

/// The page of an intersection has no facility, and that of a visual point no city.
#[test]
fn the_cursor_stays_in_the_fields_that_a_page_has() {
    for (page, last) in [
        (1, Field::Ident),
        (2, Field::City),
        (3, Field::City),
        (4, Field::Facility),
    ] {
        let mut crew = Crew::on(page, &[]);
        crew.work(&[Act::PushFms, Act::LargeFms(9)]);
        let shown = crew.page();
        assert_eq!(
            (shown.cursor, shown.search.field),
            (Some(Cursor::Waypoint), last)
        );
        crew.work(&[Act::LargeFms(-9)]);
        assert_eq!(crew.page().search.field, Field::Ident);
    }
}

/// The compass has its north ten degrees to the east.
///
/// [2: SYS-448]
#[test]
fn the_bearing_goes_by_the_north_that_is_set() {
    let mut crew = Crew::on(0, &[]);
    crew.enter("KEST");
    let bearing = |crew: &Crew| crew.page().way.measured().unwrap().bearing.unwrap().0;
    let there = crew.page().waypoint.unwrap().at;
    let true_deg = crew.flight.at.unwrap().course_deg(there);
    assert!((wrap_360(true_deg - 10.0) - bearing(&crew)).abs() < 0.01);
    let mut setup = *crew.flight.deck.setup();
    setup.units.north = North::True;
    crew.flight.deck.take_setup(setup);
    crew.work(&[]);
    assert!((true_deg - bearing(&crew)).abs() < 0.01);
}

/// Two beacons have this name; the VOR that has it too is none of them.
#[test]
fn of_several_with_one_name_the_crew_chooses() {
    let mut crew = Crew::on(2, &[]);
    crew.enter("TO");
    let all = crew.page().duplicates.unwrap();
    assert_eq!((all.all, all.selected), (2, 0));
    let nearest = crew.page().way.either().distance_nm.unwrap();
    crew.work(&[Act::SmallFms(1)]);
    assert!(crew.page().way.either().distance_nm.unwrap() > nearest);
    // Taken back, what was entered is still there.
    crew.work(&[Act::Clear]);
    assert_eq!(crew.page().duplicates, None);
    assert!(!crew.page().search.is_whole());
    crew.work(&[Act::Enter]);
    crew.work(&[Act::LargeFms(1), Act::Enter]);
    assert_eq!(crew.page().duplicates, None);
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.page().waypoint.unwrap().khz(), Some(300));
}

/// What the crew has chosen stays when the page is left. Another airport of the plan takes its place, and without
/// power it is forgotten.
///
/// [2: WPT-106]
#[test]
fn a_choice_stays_until_the_plan_has_another_airport() {
    let chosen = || {
        let mut crew = Crew::on(0, &[&over_the_large_to_the_bare]);
        crew.enter("KLSD");
        crew.work(&[Act::PushFms]);
        crew.open(1);
        assert_eq!(crew.ident(), None);
        crew.open(0);
        assert_eq!(crew.ident(), some("KLSD"));
        crew
    };
    let mut lost = chosen();
    for volts in [0.0, 28.0] {
        lost.volts = volts;
        lost.work(&[]);
    }
    lost.open(0);
    assert_eq!(lost.ident(), some("KEST"));

    let mut crew = chosen();
    let plan = &mut crew.flight.deck.counted.plan;
    plan.change(&|plan, numbers| plan.set_destination(end("H1", [0.1, 0.1]), numbers))
        .unwrap();
    crew.work(&[]);
    assert_eq!(crew.ident(), some("H1"));
}

/// Neither while the page is open nor while another one is.
///
/// [2: WPT-106]
#[test]
fn a_choice_does_not_come_back_with_the_airport_that_it_replaced() {
    for page in [0, 1] {
        let mut crew = Crew::on(0, &[&over_the_large_to_the_bare]);
        crew.enter("H1");
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.ident(), some("H1"));
        crew.open(page);
        for active in [1, 2] {
            crew.flight.activate(active);
            crew.work(&[]);
        }
        crew.open(0);
        assert_eq!(crew.ident(), some("KEST"), "{page}");
    }
}

/// While the cursor stands on another field than the waypoint, letters that were entered are given up.
#[test]
fn what_is_entered_goes_when_the_cursor_goes_on_below() {
    let mut crew = Crew::on(0, &[]);
    crew.work(&[Act::PushFms, Act::LargeFms(2), Act::SmallFms(1)]);
    crew.turn_to(|page| page.waypoint.is_some());
    for _ in 0..40 {
        if crew.page().cursor != Some(Cursor::Waypoint) {
            break;
        }
        assert!(!crew.page().search.is_whole());
        crew.work(&[Act::LargeFms(1)]);
    }
    assert_ne!(crew.page().cursor, Some(Cursor::Waypoint));
    assert!(crew.page().search.is_whole());
}

/// A waypoint that the crew has made is on none of these pages, and is no second one of the name of an airport.
///
/// [2: WPT-030 invalid]
#[test]
fn a_waypoint_of_the_crew_is_not_found() {
    let mut crew = Crew::on(0, &[]);
    for ident in ["ZZZ", "KEST"] {
        assert!(crew.flight.deck.counted.points.add(UserPoint {
            ident: Ident::new(ident).unwrap(),
            at: LatLon::new(0.0, 0.1),
            reference: Reference::Place,
            comment: Comment::new("").unwrap(),
            is_temporary: false,
        }));
    }
    crew.enter("KEST");
    assert_eq!(crew.page().duplicates, None);
    assert_eq!(crew.page().waypoint.unwrap().kind, PointKind::Airport);
    crew.work(&[Act::PushFms]);
    for page in 0..TITLES.len() {
        crew.open(page);
        crew.work(&[Act::PushFms, Act::SmallFms(1)]);
        crew.turn_to(|page| page.search.ident.letters[0] == b'Z');
        assert_eq!(crew.page().waypoint, None);
        crew.work(&[Act::PushFms]);
    }
}

/// [2: WPT-032]
#[test]
fn the_menu_shows_the_airport_at_the_end_of_the_plan() {
    let mut crew = Crew::on(0, &[&over_the_large_to_the_bare]);
    crew.enter("KLSD");
    crew.work(&[Act::PushFms, Act::Menu]);
    let menu = crew.display().menu.unwrap();
    let option = menu.options().next().unwrap();
    assert_eq!(
        (option.label, option.is_available),
        ("View Destination Airport", true)
    );
    crew.work(&[Act::Enter]);
    assert_eq!(crew.display().menu, None);
    assert_eq!(crew.ident(), some("KEST"));

    let mut without = Crew::on(0, &[]);
    without.work(&[Act::Menu]);
    let menu = without.display().menu.unwrap();
    assert!(menu.options().all(|option| !option.is_available));
}

/// [2: WPT-003]
#[test]
fn the_direct_to_key_takes_the_waypoint_of_the_page() {
    let mut crew = Crew::on(3, &[]);
    crew.enter("BVO");
    crew.work(&[Act::DirectTo]);
    let window = *crew.display().direct().unwrap();
    assert_eq!(window.found.unwrap().waypoint.ident, *"BVO");
    crew.work(&[Act::Enter]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.flight.goal(), "BVO");
}

/// What the page asks goes, and what was entered. The cursor stays where it was.
#[test]
fn what_the_page_asks_does_not_outlive_the_window() {
    let mut crew = Crew::on(2, &[]);
    crew.enter("TO");
    assert!(crew.page().duplicates.is_some());
    crew.work(&[Act::DirectTo]);
    crew.work(&[Act::DirectTo]);
    let page = crew.page();
    assert_eq!((page.duplicates, page.search.is_whole()), (None, true));
    assert_eq!(page.cursor, Some(Cursor::Waypoint));
}

/// Without a database the pages are empty, and nothing on them can be chosen.
///
/// [2: WPT-069 failure]
#[test]
fn without_a_database_there_is_nothing() {
    let mut crew = Crew::new(&[]);
    crew.world = World {
        fields: Vec::new(),
        navaids: Vec::new(),
        others: Vec::new(),
        unread: None,
        knows_all_ways: true,
    };
    for page in 0..TITLES.len() {
        crew.open(page);
        assert_eq!((crew.ident(), crew.page().facts), (None, None));
        crew.work(&[Act::PushFms, Act::SmallFms(1), Act::LargeFms(1), Act::Enter]);
        assert_eq!(crew.page().waypoint, None);
        crew.work(&[Act::PushFms]);
    }
}
