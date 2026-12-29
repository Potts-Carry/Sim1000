// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::super::{NORMAL, REVERSION};
use super::*;

fn at(seconds: u64) -> Time {
    Time::default().after(Duration::from_secs(seconds))
}

fn flight(page: &'static str) -> Levels {
    Levels::new(Display::Flight, page, at(0))
}

/// Nothing is installed that a key needs, and everything else can be pressed.
fn plain(key: &Key<'_>) -> KeyState {
    if key.needs.is_some() {
        KeyState::Missing
    } else {
        KeyState::Ready
    }
}

fn labels(levels: &Levels) -> Vec<&'static str> {
    let row = levels.row(plain).unwrap();
    row.map(|key| key.map_or("", |key| key.label)).to_vec()
}

/// Presses these slots one after another.
fn pressed(slots: &[u8]) -> Levels {
    let mut levels = flight(NORMAL);
    for slot in slots {
        assert!(levels.press(*slot, at(0), plain).unwrap().is_some());
    }
    levels
}

/// [2: SYS-155, SYS-157, SYS-158, SYS-161, SYS-178, SYS-179, SYS-202, SYS-431]
#[test]
fn each_page_begins_with_its_first_level() {
    let rest = [
        "PFD Opt", "OBS", "CDI", "", "XPDR", "Ident", "TMR/REF", "Nearest", "Alerts",
    ];
    let normal = labels(&flight(NORMAL));
    assert_eq!(normal[..3], ["CAS", "Map/HSI", "TFC Map"]);
    assert_eq!(normal[3..], rest);
    let mut levels = flight(NORMAL);
    levels.press(4, at(0), plain).unwrap();
    levels.turn_to(REVERSION, at(1));
    let reversion = labels(&levels);
    assert_eq!(reversion[..3], ["Engine", "CAS", "Map/HSI"]);
    assert_eq!(reversion[3..], rest);
    // The same page again changes nothing.
    levels.press(4, at(2), plain).unwrap();
    levels.turn_to(REVERSION, at(3));
    assert_eq!(levels.open(), "PFD Opt");
}

/// [2: SYS-151, SYS-154, SYS-207]
#[test]
fn a_key_opens_its_level_and_back_leaves_it() {
    let mut levels = pressed(&[8, 8]);
    assert_eq!(levels.open(), "Code");
    let shown = labels(&levels);
    assert_eq!(
        shown,
        [
            "0", "1", "2", "3", "4", "5", "6", "7", "Ident", "BKSP", "Back", "Alerts"
        ]
    );
    for before in ["XPDR", "Top"] {
        levels.press(11, at(0), plain).unwrap();
        assert_eq!(levels.open(), before);
    }
}

/// [2: SYS-152]
#[test]
fn a_level_without_use_goes_back_after_forty_five_seconds() {
    let mut levels = pressed(&[4, 6]);
    for (seconds, open) in [
        (44, "ALT Units"),
        (45, "PFD Opt"),
        (89, "PFD Opt"),
        (90, "Top"),
        (500, "Top"),
    ] {
        levels.advance(at(seconds)).unwrap();
        assert_eq!(levels.open(), open, "{seconds}");
    }
    // All at once is the same as step by step.
    let mut levels = pressed(&[4, 6]);
    levels.advance(at(1_000)).unwrap();
    assert_eq!(levels.open(), "Top");
    // A press begins the time anew.
    let mut levels = pressed(&[4, 6]);
    let key = levels.press(3, at(40), plain).unwrap();
    assert_eq!(key.unwrap().label, "HPA");
    levels.advance(at(84)).unwrap();
    assert_eq!(levels.open(), "ALT Units");
    levels.advance(at(85)).unwrap();
    assert_eq!(levels.open(), "PFD Opt");
    // A press that comes too late meets the level that is open then.
    let mut levels = pressed(&[4, 6]);
    let key = levels.press(6, at(45), plain).unwrap();
    assert_eq!(key.unwrap().label, "ALT Units");
}

/// [2: CNS-125]
#[test]
fn the_levels_of_the_transponder_go_to_the_first_one_at_once() {
    for slots in [&[8][..], &[8, 8]] {
        let mut levels = pressed(slots);
        let open = levels.open();
        levels.advance(at(44)).unwrap();
        assert_eq!(levels.open(), open);
        levels.advance(at(45)).unwrap();
        assert_eq!(levels.open(), TOP);
    }
}

/// [2: SYS-153]
#[test]
fn a_key_that_is_not_available_is_subdued_and_does_nothing() {
    let closed = |key: &Key<'_>| match key.label {
        "XPDR" => KeyState::Unavailable,
        _ => plain(key),
    };
    let mut levels = flight(NORMAL);
    assert_eq!(levels.press(8, at(0), closed), Ok(None));
    assert_eq!(levels.open(), TOP);
    let row = levels.row(closed).unwrap();
    let looks = row.map(|key| key.map(|key| key.look));
    assert_eq!(looks[7], Some(Look::Subdued));
    assert_eq!(looks[8], Some(Look::Plain));
    // A slot that is blank and one that does not exist do nothing either.
    for slot in [0, 7, 13] {
        assert_eq!(levels.press(slot, at(0), plain), Ok(None));
    }
}

/// [2: SYS-149, SYS-156]
#[test]
fn a_switch_has_a_bar_and_a_key_that_calls_is_marked() {
    let state = |key: &Key<'_>| match key.label {
        "OBS" => KeyState::On,
        "Alerts" => KeyState::Calls,
        _ => plain(key),
    };
    let row = flight(NORMAL).row(state).unwrap();
    let bars = row.map(|key| key.and_then(|key| key.bar));
    assert_eq!(bars[2..6], [Some(false), None, Some(true), None]);
    let looks = row.map(|key| key.map(|key| key.look));
    assert_eq!(looks[10..], [Some(Look::Plain), Some(Look::Marked)]);
}

/// [2: SYS-417]
#[test]
fn the_key_of_the_open_level_is_marked() {
    let mut levels = flight(REVERSION);
    levels.press(1, at(0), plain).unwrap();
    let row = levels.row(plain).unwrap();
    let marked = |key: &Option<Softkey>| key.is_some_and(|key| key.look == Look::Marked);
    let marked: Vec<_> = row.iter().map(marked).collect();
    assert!(marked[0]);
    assert_eq!(marked.iter().filter(|one| **one).count(), 1);
}

#[test]
fn an_option_brings_its_key_and_takes_the_place_of_another() {
    let all = |_: &Key<'_>| KeyState::Ready;
    let mut levels = flight(NORMAL);
    assert_eq!(levels.row(all).unwrap()[6].unwrap().label, "ADF/DME");
    levels.press(2, at(0), all).unwrap();
    assert_eq!(levels.row(all).unwrap()[5].unwrap().label, "PRECIP");
    assert_eq!(levels.row(plain).unwrap()[5].unwrap().label, "NEXRAD");
}

#[test]
fn a_clock_that_was_set_back_lets_a_level_go_back_in_its_time() {
    let mut levels = flight(NORMAL);
    levels.press(4, at(1_000), plain).unwrap();
    levels.advance(at(10)).unwrap();
    levels.advance(at(54)).unwrap();
    assert_eq!(levels.open(), "PFD Opt");
    levels.advance(at(55)).unwrap();
    assert_eq!(levels.open(), TOP);
}

/// Every key that needs an option has it.
fn all_fitted(_: &Key<'_>) -> KeyState {
    KeyState::Ready
}

/// The level that the keys with these labels lead to, from the first one of a page.
fn reached(display: Display, page: &'static str, path: &[&str], state: State) -> Levels {
    let mut levels = Levels::new(display, page, at(0));
    for label in path {
        let row = levels.row(state).unwrap();
        let slot = (1..)
            .zip(row)
            .find(|(_, key)| key.is_some_and(|key| key.label == *label));
        levels.press(slot.unwrap().0, at(0), state).unwrap();
    }
    levels
}

type State = fn(&Key<'_>) -> KeyState;

/// The keys by their slots, without the blank ones.
fn keys_of(levels: &Levels, state: State) -> Vec<(u8, &'static str)> {
    let row = levels.row(state).unwrap();
    let keys = (1..).zip(row);
    keys.filter_map(|(slot, key)| Some((slot, key?.label)))
        .collect()
}

/// [2: SYS-162, SYS-194, SYS-420, SYS-421, SYS-422, SYS-423]
#[test]
fn the_keys_of_a_level_of_the_flight_display_stand_in_their_slots() {
    let flight_keys = |path: &[&str]| {
        keys_of(
            &reached(Display::Flight, NORMAL, path, all_fitted),
            all_fitted,
        )
    };
    let with_the_last = |keys: &[&'static str]| {
        let mut wanted: Vec<_> = (1..).zip(keys.iter().copied()).collect();
        wanted.extend([(11, "Back"), (12, "Alerts")]);
        wanted
    };
    assert_eq!(
        flight_keys(&["CAS"]),
        with_the_last(&["CAS Up", "CAS Down"])
    );
    // The key that opens the keys of the map's layout is the first one of its level.
    assert_eq!(flight_keys(&["Map/HSI"])[0], (1, "Layout"));
    assert_eq!(
        flight_keys(&["Map/HSI", "Layout"]),
        with_the_last(&["Map Off", "Inset Map", "HSI Map", "Inset Trfc", "HSI Trfc"])
    );
    let options = [
        "SVS",
        "Wind",
        "DME",
        "Bearing 1",
        "Bearing 2",
        "ALT Units",
        "STD Baro",
    ];
    assert_eq!(flight_keys(&["PFD Opt"]), with_the_last(&options));
    assert_eq!(
        flight_keys(&["PFD Opt", "ALT Units"]),
        with_the_last(&["Meters", "IN", "HPA"])
    );
}

/// The page of the other display whose keys the table has.
const MAP_PAGE: &str = "Map - Navigation Map";

/// [2: SYS-432]
#[test]
fn in_reversion_the_levels_of_the_engine_are_those_of_the_other_display() {
    for path in [
        &["Engine"][..],
        &["Engine", "Lean"],
        &["Engine", "System"],
        &["Engine", "System", "GAL REM"],
    ] {
        let reversion = reached(Display::Flight, REVERSION, path, plain);
        let other = reached(Display::MultiFunction, MAP_PAGE, path, plain);
        let mut wanted = keys_of(&other, plain);
        assert!(!wanted.is_empty());
        wanted.push((12, "Alerts"));
        assert_eq!(keys_of(&reversion, plain), wanted, "{path:?}");
    }
}
