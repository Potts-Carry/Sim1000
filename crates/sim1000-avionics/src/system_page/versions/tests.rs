// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::{String, ToString};
use std::vec::Vec;

use avionics_base::navdata::{Edition, Holds};

use super::*;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::softkeys::levels::Look;
use crate::system_page::Page;
use crate::system_page::tests::Aircraft;
use crate::unit::Act;

const DETAILS: Act = Act::Softkey(7);
/// The seconds of this day since 1970, and of one day.
const TODAY: i64 = 1_606_000_000;
const DAY: i64 = 86_400;

/// An edition that is good from so many days before today to so many behind it.
fn good(holds: Holds, [before, behind]: [i64; 2]) -> Edition<'static> {
    Edition {
        holds,
        coverage: "Everywhere",
        // bounded: a field with this name, not the iterator.
        cycle: "2611",
        effective: "31-DEC-2020",
        effective_utc_s: Some(TODAY.saturating_sub(before.saturating_mul(DAY))),
        expires: "25-FEB-2021",
        expires_utc_s: Some(TODAY.saturating_add(behind.saturating_mul(DAY))),
    }
}

/// An aircraft in which the crew has opened the page.
fn opened(aboard: &[Edition<'static>]) -> Aircraft {
    let mut aircraft = Aircraft::new();
    aircraft.utc_s = Some(TODAY as f64);
    aircraft.aboard.0 = aboard.to_vec();
    // It is the last page of the group, the third behind that with the state of the units.
    aircraft.step(&[Act::SmallFms(3)]);
    assert_eq!(aircraft.shown().title, "Databases");
    aircraft
}

fn page(aircraft: &Aircraft) -> VersionsPage {
    match aircraft.shown().system {
        Some(Page::Versions(page)) => page,
        other => panic!("the page is not open: {other:?}"),
    }
}

fn copy(aircraft: &Aircraft, about: About) -> Option<(String, String, bool)> {
    let place = LISTED.iter().position(|one| *one == about).unwrap();
    page(aircraft).active[place]
        .map(|copy| (copy.number.to_string(), copy.day.to_string(), copy.is_out))
}

fn says(number: &str, day: &str, is_out: bool) -> Option<(String, String, bool)> {
    Some((number.into(), day.into(), is_out))
}

/// The options of the menu that is open, those that do something.
fn offered(shown: &MultiFunctionDisplay) -> Vec<&'static str> {
    let menu = shown.menu.as_ref().unwrap();
    menu.options()
        .filter(|option| option.is_available)
        .map(|option| option.label)
        .collect()
}

/// [2: SYS-290] [2: DBM-044] [2: DBM-054] [2: DBM-061]
#[test]
fn each_database_has_its_number_and_the_day_of_its_end() {
    let terrain = Edition {
        holds: Holds::Terrain,
        // bounded: a field with this name, not the iterator.
        cycle: "3.00",
        ..Edition::default()
    };
    let aircraft = opened(&[good(Holds::Navigation, [10, 18]), terrain]);
    assert_eq!(
        copy(&aircraft, About::Navigation),
        says("2611", "25-FEB-21", false)
    );
    assert_eq!(copy(&aircraft, About::Terrain), says("3.00", "N/A", false));
    assert_eq!(copy(&aircraft, About::Basemap), None);
    assert_eq!(copy(&aircraft, About::Charts), None);
    assert_eq!(page(&aircraft).cursor, None);
}

/// [2: DBM-041 limit]
#[test]
fn a_database_is_out_behind_its_last_day_and_before_its_first() {
    let mut aircraft = opened(&[
        good(Holds::Navigation, [28, 0]),
        good(Holds::Obstacles, [28, 1]),
        good(Holds::Taxiways, [-1, 28]),
        good(Holds::Directory, [0, 28]),
    ]);
    let is_out = |aircraft: &Aircraft| {
        let abouts = [
            About::Navigation,
            About::Obstacles,
            About::Taxiways,
            About::Directory,
        ];
        abouts.map(|about| copy(aircraft, about).unwrap().2)
    };
    assert_eq!(is_out(&aircraft), [true, false, true, false]);
    assert_eq!(page(&aircraft).state, State::Out);
    // Nobody knows the day.
    aircraft.utc_s = None;
    aircraft.step(&[]);
    assert_eq!(is_out(&aircraft), [false; 4]);
    assert_eq!(page(&aircraft).state, State::Good);
}

/// [2: DBM-058] [2: DBM-086]
#[test]
fn the_state_is_that_of_the_worst() {
    let mut aircraft = opened(&[]);
    assert_eq!(page(&aircraft).state, State::None);
    let good_one = good(Holds::Navigation, [10, 18]);
    let old = good(Holds::Charts, [28, -1]);
    for (aboard, state) in [
        ([good_one, good(Holds::Terrain, [1, 1])], State::Good),
        ([old, good_one], State::Out),
        ([good_one, old], State::Out),
    ] {
        aircraft.aboard.0 = aboard.to_vec();
        aircraft.step(&[]);
        assert_eq!(page(&aircraft).state, state);
    }
}

/// [2: DBM-057] [2: DBM-086]
#[test]
fn the_window_tells_more_of_the_database_at_the_cursor() {
    let mut aircraft = opened(&[good(Holds::Terrain, [28, -1])]);
    assert_eq!(aircraft.key(7).look, Look::Subdued);
    aircraft.step(&[DETAILS]);
    assert_eq!(page(&aircraft).details, None);
    aircraft.step(&[Act::PushFms]);
    assert_eq!(page(&aircraft).cursor, Some(0));
    assert_eq!(aircraft.key(7).look, Look::Plain);
    aircraft.step(&[Act::SmallFms(1), Act::LargeFms(1), DETAILS]);
    let said = |aircraft: &Aircraft| {
        let details = page(aircraft).details.unwrap();
        let lines = details.lines.map(|(label, value)| {
            let words = value.words.map(|words| words.to_string());
            (label, words, value.is_out)
        });
        (details.about, lines)
    };
    let some = |words: &str| Some(words.to_string());
    let terrain = [
        ("Region", some("Everywhere"), false),
        ("Cycle", some("2611"), false),
        ("Effective", some("31-DEC-2020"), false),
        ("Expires", some("25-FEB-2021"), true),
    ];
    assert_eq!(said(&aircraft), (About::Terrain, terrain));
    assert_eq!(aircraft.key(7).look, Look::Subdued);
    // The cursor stays behind the window.
    aircraft.step(&[Act::SmallFms(1), Act::LargeFms(-1)]);
    assert_eq!(page(&aircraft).cursor, Some(2));
    aircraft.step(&[Act::Enter, Act::SmallFms(1), DETAILS]);
    let (about, lines) = said(&aircraft);
    assert_eq!(about, About::Obstacles);
    assert!(lines.iter().all(|(_, words, _)| words.is_none()));
}

/// [2: DBM-057] [2: DBM-086]
#[test]
fn confirming_the_knob_and_the_key_that_takes_back_close_the_window() {
    let mut aircraft = opened(&[]);
    aircraft.step(&[Act::PushFms]);
    for close in [
        &[Act::Enter][..],
        &[Act::PushFms],
        &[Act::Clear, Act::ClearReleased],
    ] {
        aircraft.step(&[DETAILS]);
        assert!(page(&aircraft).details.is_some());
        aircraft.step(close);
        let page = page(&aircraft);
        assert_eq!((page.details, page.cursor), (None, Some(0)), "{close:?}");
    }
    aircraft.step(&[Act::PushFms]);
    assert_eq!(page(&aircraft).cursor, None);
}

/// Nobody tells of a copy that could take the place of another.
///
/// [2: DBM-057] [2: DBM-086]
#[test]
fn the_menu_opens_the_window_too_and_swaps_nothing() {
    let mut aircraft = opened(&[]);
    aircraft.step(&[Act::Menu]);
    assert!(offered(aircraft.shown()).is_empty());
    aircraft.step(&[Act::Menu, Act::PushFms, Act::PushFms, Act::Menu]);
    assert_eq!(offered(aircraft.shown()), [DETAILS_OPTION]);
    aircraft.step(&[Act::Enter]);
    assert_eq!(page(&aircraft).details.unwrap().about, About::Navigation);
    assert!(aircraft.shown().menu.is_none());
}

/// [2: DBM-086]
#[test]
fn the_cursor_goes_through_the_list_and_stops_at_its_ends() {
    let mut aircraft = opened(&[]);
    aircraft.step(&[Act::PushFms, Act::LargeFms(-3)]);
    let names = LISTED.map(|about| {
        let page = page(&aircraft);
        assert_eq!(LISTED.get(page.cursor.unwrap()), Some(&about));
        aircraft.step(&[Act::SmallFms(1)]);
        about.name()
    });
    assert_eq!(page(&aircraft).cursor, Some(7));
    let all = [
        "Navigation",
        "Basemap Land",
        "Terrain",
        "Obstacle",
        "Taxiways",
        "Airport Directory",
        "Terminal Charts",
        "IFR/VFR Charts",
    ];
    assert_eq!(names, all);
}

/// [2: DBM-061 limit]
#[test]
fn a_day_loses_its_century_and_other_words_stay() {
    for (day, said) in [
        ("25-FEB-2021", "25-FEB-21"),
        ("01-JAN-2100", "01-JAN-2100"),
        ("25-FEB-21", "25-FEB-21"),
        ("never", "never"),
    ] {
        assert_eq!(short(day).unwrap().as_str(), said);
    }
}

/// [2: DBM-086]
#[test]
fn the_page_begins_anew_each_time() {
    let mut aircraft = opened(&[]);
    aircraft.step(&[Act::PushFms, Act::SmallFms(2), DETAILS]);
    assert!(page(&aircraft).details.is_some());
    // Turning the knobs behind the details window does not move the cursor.
    aircraft.step(&[Act::SmallFms(3), Act::LargeFms(3)]);
    assert_eq!(page(&aircraft).cursor, Some(2));
    assert_eq!(page(&aircraft).details.unwrap().about, About::Terrain);
    // The first push closes the window, and the second one takes the cursor away.
    aircraft.step(&[Act::PushFms, Act::PushFms, Act::SmallFms(-2)]);
    assert_ne!(aircraft.shown().title, "Databases");
    aircraft.step(&[Act::SmallFms(1)]);
    assert_eq!(page(&aircraft).cursor, None);
    aircraft.step(&[Act::PushFms]);
    assert_eq!(page(&aircraft).cursor, Some(0));
}
