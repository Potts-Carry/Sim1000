// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::menu::{Menu, MenuOption};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::pages::Group;
use sim1000_avionics::procedure_loading::Cursor;

use crate::procedure_loading::tests::{
    approach, by_radio, departure, has, lit, on_the_right, written,
};
use crate::seen::{At, right};

/// Where a word stands that is there once, or the last with these letters.
fn place(all: &[(String, At)], word: &str) -> At {
    let found = all.iter().rev().find(|(it, _)| it == word);
    found.unwrap_or_else(|| panic!("{word} in {all:?}")).1
}

/// The words of a figure with the height of each in its pixels, and those of the page. The first and the last word
/// tell the scale.
fn compare(all: &[(String, At)], figure: &[(&str, f32)]) {
    let height = |word: &str| place(all, word)[1];
    let (first, last) = (figure.first().unwrap(), figure.last().unwrap());
    let scale = (height(last.0) - height(first.0)) / (last.1 - first.1);
    for (word, at) in figure {
        let there = height(first.0) + (at - first.1) * scale;
        let is = height(word);
        assert!((is - there).abs() < 2.5, "{word}: {is}, {there}");
    }
}

/// [2: PRC-079]
#[test]
fn the_page_of_an_approach_is_as_in_figure_5_74() {
    let seen = on_the_right(approach());
    let all = written(&seen);
    let boxes = [
        ("Airport", 57.0),
        ("Approach Channel", 175.0),
        ("Approach", 236.0),
        ("Transition", 297.0),
        ("Minimums", 357.0),
        ("Primary Frequency", 447.0),
        ("Sequence", 508.0),
        ("TURNS", 559.0),
        ("FINAL", 588.0),
        ("Load?", 654.0),
    ];
    compare(&all, &boxes);
    has(&seen, &["Channel", "ID", "or", "Activate?", "TEMP At KBBB"]);
    has(&seen, &["PROC - Approach Loading"]);
    // The legs behind those have no room, and no other is written.
    assert!(!all.iter().any(|(word, _)| word == "HOLDS"));
    has(&seen, &[" faf", " map", "259\u{b0}", "7.6"]);
}

#[test]
fn the_page_of_a_departure_and_that_of_an_arrival_are_as_in_figure_5_68() {
    let seen = on_the_right(departure());
    let all = written(&seen);
    let places = [
        ("Airport", 59.0),
        ("Departure", 182.0),
        ("2000", 429.0),
        ("MANSEQ", 458.0),
        ("Load?", 619.0),
    ];
    compare(&all, &places);
    has(&seen, &["hdg 008\u{b0}", "PROC - Departure Loading"]);
    assert!(place(&all, "Runway")[1] < place(&all, "Transition")[1]);
    let mut page = departure();
    page.kind = avionics_base::navdata::ProcedureKind::Arrival;
    let all = written(&on_the_right(page));
    assert!(place(&all, "Transition")[1] < place(&all, "Runway")[1]);
    assert!(place(&all, "Arrival")[1] < place(&all, "Transition")[1]);
}

/// Four legs of an approach have room, and the one with the cursor is lit.
#[test]
fn the_box_has_the_legs_in_sight() {
    let mut page = approach();
    let lines = page.sequence.lines;
    page.sequence.lines = std::array::from_fn(|place| lines.get(place + 2).copied().flatten());
    (page.sequence.above, page.sequence.selected) = (2, 5);
    page.cursor = Cursor::Sequence;
    let seen = on_the_right(page);
    has(&seen, &["FINAL", "RW35R", "6370"]);
    assert_eq!(lit(&seen), "HOLDS");
    assert!(!written(&seen).iter().any(|(word, _)| word == "TURNS"));
}

/// The altitude, the temperature at the airport and what that makes of it, and the radio aid of the approach.
#[test]
fn an_approach_has_its_minimum_and_its_frequency() {
    let words = ["TEMP COMP", "6390", "-15", "6410", "I-ABC", "110.90"];
    has(&on_the_right(by_radio()), &words);
    let mut page = by_radio();
    let set = page.minimum.as_mut().unwrap().set.as_mut().unwrap();
    set.compensated.as_mut().unwrap().feet = None;
    let all = written(&on_the_right(page));
    assert!(!all.iter().any(|(word, _)| word == "6410"));
    set_without_compensation(&mut page);
    let seen = on_the_right(page);
    has(&seen, &["BARO", "6390", "___"]);
    assert!(!written(&seen).iter().any(|(word, _)| word == "-15"));
}

fn set_without_compensation(page: &mut super::LoadingPage) {
    let set = page.minimum.as_mut().unwrap().set.as_mut().unwrap();
    set.compensated = None;
}

/// The course gives way to a long distance, and stays where it is beside a short one.
#[test]
fn a_long_leg_keeps_its_course_and_its_length_apart() {
    let places = |nm: Option<f64>, far: &str| {
        let mut page = approach();
        page.sequence.lines[1].as_mut().unwrap().distance_nm = nm;
        let all = written(&on_the_right(page));
        let course = place(&all, "259\u{b0}")[0];
        (course, nm.map(|_| place(&all, far)[0]))
    };
    let (alone, _) = places(None, "");
    let (course, far) = places(Some(6.0), "6.0");
    assert_eq!(course, alone);
    let between = far.unwrap() - course;
    for (nm, word) in [(22.0, "22.0"), (122.0, "122")] {
        let (moved, far) = places(Some(nm), word);
        assert!(moved < course, "{word}: {moved}");
        assert!(
            far.unwrap() - moved > between - 5.0,
            "{word}: {moved} {far:?}"
        );
    }
}

/// Where nothing is loaded there are no buttons, and the page has the title of the group.
///
/// [2: PRC-118]
#[test]
fn a_page_on_which_procedures_are_looked_at_has_no_buttons() {
    let mut page = departure();
    (page.is_viewed, page.has_cursor) = (true, false);
    for cursor in [Cursor::Airport, Cursor::Title, Cursor::Sequence] {
        page.cursor = cursor;
        let seen = on_the_right(page);
        has(&seen, &["Departure", "AWAY4", "Sequence", "MANSEQ"]);
        let all = written(&seen);
        let is_there = |word: &str| all.iter().any(|(it, _)| it == word);
        assert!(!is_there("Load?") && !is_there("PROC - Departure Loading"));
        assert_eq!(lit(&seen), "");
    }
    page.has_cursor = true;
    // The cursor is on the first of the legs.
    assert_eq!(lit(&on_the_right(page)), "RW01");
    page.has_cursor = false;
    let option = MenuOption {
        label: "Load Departure",
        is_available: true,
    };
    let display = MultiFunctionDisplay {
        group: Group::Waypoint,
        title: "Departure Information",
        key: Some(KeyWindow::Loading(page)),
        menu: Some(Menu::new([option], Some(0))),
        ..MultiFunctionDisplay::default()
    };
    let seen: Vec<_> = right(&display).into_iter().flatten().collect();
    has(&seen, &["WPT - Departure Information", "AWAY4"]);
    assert_eq!(lit(&seen), "Load Departure");
}
