// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The procedures of an airport are looked at on the pages to which the softkeys of its page lead.

use super::*;
use crate::multi_function_unit::HELD;

const INFO: Act = Act::Softkey(5);
const DP: Act = Act::Softkey(6);
const STAR: Act = Act::Softkey(7);
const APR: Act = Act::Softkey(8);

/// The crew on the page of the airport at the end of the plan.
pub(super) fn at_the_airport() -> (Crew, Shared) {
    let (mut crew, world) = crew(Display::MultiFunction, &[&two_points]);
    crew.work(&[Act::LargeFms(2)]);
    assert_eq!(crew.page().title, "Airport Information");
    assert_eq!(crew.airport(), "BBBB");
    (crew, world)
}

impl Crew {
    /// The airport of the page, whichever of them is open.
    fn airport(&self) -> String {
        let page = self.page();
        let own = page.waypoint.as_ref().map(|page| page.waypoint);
        let looked_at = page
            .loading()
            .map(|page| page.airport.map(|it| it.waypoint));
        assert!(own.is_none() || looked_at.is_none());
        let airport = own.or(looked_at).expect("none of the pages is open");
        airport.map_or_else(String::new, |it| it.ident.as_str().to_owned())
    }

    /// Enters the airport with this letter as its first, which is so many clicks from an empty one.
    fn enter_airport(&mut self, letter: i8) {
        self.work(&[Act::SmallFms(1)]);
        self.work(&[Act::SmallFms(letter)]);
        self.work(&[Act::Enter]);
    }

    /// What the menu has, and whether each can be chosen. It is closed again.
    fn on_the_menu(&mut self) -> Vec<(&'static str, bool)> {
        self.work(&[Act::Menu]);
        let page = self.page();
        let menu = page.menu.as_ref().unwrap();
        let options = menu.options().map(|one| (one.label, one.is_available));
        let options = options.collect();
        self.work(&[Act::Clear]);
        assert_eq!(self.page().menu, None);
        options
    }
}

/// They have the airport of its page, and the first of its procedures.
///
/// [2: PRC-010] [2: PRC-013] [2: WPT-027]
#[test]
fn softkeys_lead_to_the_procedures_of_the_airport_and_back() {
    let (mut crew, _) = at_the_airport();
    let keys = |crew: &Crew| {
        let row = crew.page().softkeys;
        row.map(|key| key.map(|key| (key.label, key.look == Look::Plain)))
    };
    let row = keys(&crew);
    let labels = [
        ("Map Opt", false),
        ("Chart", false),
        ("Info 1", true),
        ("DP", true),
        ("STAR", true),
        ("APR", true),
        ("WX", false),
        ("NOTAM", false),
    ];
    assert_eq!(row[2..10], labels.map(Some));
    assert_eq!(row[11], Some(("Checklist", false)));
    for (key, title, kind, first) in [
        (
            STAR,
            "Arrival Information",
            ProcedureKind::Arrival,
            Some("DOWN1"),
        ),
        (
            APR,
            "Approach Information",
            ProcedureKind::Approach,
            Some("ILS 36"),
        ),
        (DP, "Departure Information", ProcedureKind::Departure, None),
    ] {
        crew.work(&[key]);
        assert_eq!(crew.page().title, title);
        assert_eq!(crew.airport(), "BBBB");
        let page = crew.loading();
        assert_eq!(
            (page.kind, page.is_viewed, page.has_cursor),
            (kind, true, false)
        );
        let title = page.selection.map(|own| own.titled.title);
        assert_eq!(title.as_ref().map(|title| title.as_str()), first);
        assert_eq!(page.has_none, first.is_none());
        assert_eq!(page.sequence.all > 0, first.is_some());
        assert_eq!((page.minimum, page.over), (None, None));
        assert_eq!(keys(&crew), row);
    }
    crew.work(&[INFO]);
    assert_eq!(crew.page().title, "Airport Information");
    assert_eq!((crew.is_open(), crew.airport().as_str()), (false, "BBBB"));
    // The flight display has none of it.
    assert_eq!(crew.loading_on(Display::Flight), None);
}

/// One airport is entered for all of the pages, and the cursor goes from box to box.
///
/// [2: PRC-118]
#[test]
fn an_airport_that_is_entered_there_is_that_of_the_other_pages() {
    let (mut crew, _) = at_the_airport();
    crew.work(&[DP]);
    crew.work(&[Act::PushFms]);
    assert!(crew.loading().has_cursor);
    crew.enter_airport(1);
    assert_eq!(crew.airport(), "AAAA");
    // The list of the departures is open.
    crew.pick("AWAY4");
    for _ in 0..5 {
        if crew.loading().list.is_some() {
            crew.work(&[Act::Enter]);
        }
    }
    let page = crew.loading();
    assert_eq!((page.cursor, page.over), (Cursor::Sequence, None));
    assert_eq!(crew.chosen()[0], "AWAY4");
    // There is nothing behind the legs, and nothing is loaded.
    crew.work(&[Act::LargeFms(3), Act::Enter]);
    assert_eq!(crew.loading(), page);
    assert_eq!(crew.loaded(), [None, None, None]);
    crew.work(&[Act::LargeFms(-9)]);
    assert_eq!(crew.loading().cursor, Cursor::Airport);
    crew.work(&[STAR]);
    assert_eq!(crew.airport(), "AAAA");
    assert!(crew.loading().has_none);
    crew.work(&[INFO]);
    assert_eq!(crew.airport(), "AAAA");
}

/// Without the cursor the knob turns to other pages. A push takes the cursor and what is not confirmed.
///
/// [2: PRC-118]
#[test]
fn the_cursor_comes_and_goes_with_a_push() {
    let (mut crew, _) = at_the_airport();
    crew.work(&[APR]);
    let first = crew.loading();
    for hands in [
        &[Act::SmallFms(1), Act::SmallFms(1)][..],
        &[Act::LargeFms(1), Act::SmallFms(1)],
        &[Act::LargeFms(1), Act::SmallFms(2)],
        &[Act::Clear],
        &[],
    ] {
        crew.work(&[Act::PushFms]);
        for hand in hands {
            crew.work(&[*hand]);
        }
        assert!(crew.loading().has_cursor);
        crew.work(&[Act::PushFms]);
        let page = crew.loading();
        assert_eq!((page.has_cursor, page.list), (false, None));
        assert_eq!((page.airport, page.search), (first.airport, first.search));
        assert!(page.selection.is_some());
    }
    crew.work(&[Act::SmallFms(1)]);
    assert!(crew.page().window.is_some());
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(crew.page().title, "Intersection Information");
    assert!(!crew.is_open());
    // The page of the airport comes first again.
    crew.work(&[Act::SmallFms(-1)]);
    assert_eq!(crew.page().title, "Airport Information");
}

/// What is entered on the page of the airport and not confirmed goes too, with its cursor.
#[test]
fn an_airport_that_is_being_entered_is_not_taken_along() {
    let (mut crew, _) = at_the_airport();
    crew.work(&[Act::PushFms]);
    crew.work(&[Act::SmallFms(1)]);
    crew.work(&[Act::SmallFms(1)]);
    crew.work(&[STAR]);
    assert_eq!(crew.airport(), "BBBB");
    crew.work(&[INFO]);
    assert_eq!(crew.airport(), "BBBB");
    let page = crew.page().waypoint.unwrap();
    assert_eq!(page.cursor, None);
    assert!(page.search.is_whole());
}

/// `CLR` leaves the page when it is held, whether the page has something to take back or not.
#[test]
fn the_key_that_is_held_brings_the_map() {
    for hands in [&[][..], &[Act::PushFms], &[Act::PushFms, Act::SmallFms(1)]] {
        let (mut crew, _) = at_the_airport();
        crew.work(&[APR]);
        for hand in hands {
            crew.work(&[*hand]);
        }
        crew.work(&[Act::Clear]);
        assert_eq!(crew.page().title, "Approach Information");
        for _ in 0..HELD.as_millis().div_ceil(STEP.as_millis()) {
            crew.work(&[]);
        }
        assert_eq!(crew.page().title, "Navigation Map");
        assert!(!crew.is_open());
    }
}

/// What is chosen goes into the active plan, which the display shows then.
///
/// [2: PRC-023] [2: PRC-028]
#[test]
fn the_menu_loads_a_departure_and_an_arrival() {
    let (mut crew, _) = at_the_airport();
    crew.work(&[STAR]);
    assert_eq!(crew.on_the_menu(), [("Load Arrival", true)]);
    crew.work(&[Act::Menu]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.page().title, "Active Flight Plan");
    assert!(!crew.is_open());
    assert_eq!(crew.loaded(), [None, Some("DOWN1".to_owned()), None]);
    crew.work(&[Act::PushFms]);
    crew.work(&[Act::FlightPlan]);
    assert_eq!(crew.page().title, "Airport Information");
    crew.work(&[DP]);
    // This one has no departure, and an approach is not loaded from here.
    assert_eq!(crew.on_the_menu(), [("Load Departure", false)]);
    crew.work(&[APR]);
    assert_eq!(crew.on_the_menu(), []);
    crew.work(&[DP]);
    crew.work(&[Act::PushFms]);
    crew.enter_airport(1);
    crew.pick("AWAY4");
    let chosen = crew.chosen();
    // An open list closes for the menu, and what it had highlighted stays.
    crew.work(&[Act::Menu]);
    assert_eq!(crew.loading().list, None);
    assert_eq!(crew.chosen(), chosen);
    crew.work(&[Act::Enter]);
    let loaded = crew.loaded();
    assert_eq!(loaded[0].as_deref(), Some("AWAY4"));
    assert_eq!(loaded[1].as_deref(), Some("DOWN1"));
}

/// The crew is told once and the page has nothing to load. An airport without a procedure is another thing.
///
/// [2: PRC-118 failure]
#[test]
fn a_database_that_cannot_be_read_is_told_on_the_page() {
    for fails in [Fails::Lists, Fails::PartOfLists, Fails::Legs] {
        let (mut crew, world) = at_the_airport();
        world.0.fails.set(fails);
        crew.work(&[STAR]);
        let page = crew.loading();
        assert!(!page.has_none, "{fails:?}");
        assert_eq!(page.sequence.all, 0);
        assert_eq!(crew.on_the_menu(), [("Load Arrival", false)]);
        crew.work(&[STAR]);
        crew.work(&[Act::Menu]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loaded(), [None, None, None]);
    }
    let (mut crew, world) = at_the_airport();
    world.0.fails.set(Fails::Lists);
    crew.work(&[APR]);
    for closes in [Act::Enter, Act::Clear] {
        assert_eq!(
            crew.loading().over,
            Some(Over::Trouble(Trouble::Unreadable))
        );
        crew.work(&[closes]);
        assert_eq!(crew.loading().over, None);
        crew.work(&[STAR]);
    }
    world.0.fails.set(Fails::Nothing);
    crew.work(&[APR]);
    assert!(crew.loading().selection.is_some());
    // It fails between the menu and the key that confirms.
    crew.work(&[STAR]);
    crew.work(&[Act::Menu]);
    world.0.fails.set(Fails::Legs);
    crew.work(&[Act::Enter]);
    assert_eq!(
        crew.loading().over,
        Some(Over::Trouble(Trouble::Unreadable))
    );
    assert_eq!(crew.loaded(), [None, None, None]);
}

/// A window with a key of its own takes the place of what is chosen, and leaves the airport.
///
/// [2: PRC-118]
#[test]
fn another_window_over_the_page_leaves_the_airport() {
    let (mut crew, _) = at_the_airport();
    crew.work(&[DP]);
    crew.work(&[Act::PushFms]);
    crew.enter_airport(1);
    crew.work(&[Act::DirectTo]);
    assert!(!crew.is_open());
    assert_eq!(crew.stands().0, "AAAA");
    crew.work(&[Act::DirectTo]);
    assert_eq!(crew.airport(), "AAAA");
    crew.work(&[Act::Procedures]);
    assert!(!crew.is_open());
    crew.work(&[Act::Procedures]);
    assert_eq!(crew.page().title, "Departure Information");
    assert_eq!(
        (crew.airport().as_str(), crew.chosen()[0].as_str()),
        ("AAAA", "AWAY4")
    );
    crew.open(ProcedureKind::Arrival);
    assert!(!crew.loading().is_viewed);
    crew.work(&[Act::Clear]);
    assert!(crew.loading().is_viewed);
}
