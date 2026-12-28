// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim_glass::Faces;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::user_page::{Entry, LINES};
use sim1000_avionics::user_points::{Comment, UserPoint};

use super::*;
use crate::seen::{Seen, areas, right, texts};

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

fn point(name: &str, is_temporary: bool) -> UserPoint {
    UserPoint {
        ident: ident(name),
        at: LatLon::new(37.822, -97.413_333),
        comment: Comment::new("HOME").unwrap(),
        is_temporary,
    }
}

/// The scenes that the page adds to those of every page.
fn told(page: UserPage) -> Vec<Vec<Seen>> {
    let shown = MultiFunctionDisplay {
        user: Some(page),
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    right(&shown).split_off(without)
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

fn with_two(cursor: Option<Cursor>) -> UserPage {
    let mut lines = [None; LINES];
    lines[0] = Some(point("BELA", false));
    lines[1] = Some(point("CARA", true));
    UserPage {
        point: lines[1],
        lines,
        above: 0,
        all: 2,
        cursor,
        question: None,
        fault: None,
    }
}

/// [2: WPT-055] [2: WPT-068] [2: WPT-085]
#[test]
fn the_page_has_the_waypoint_with_its_place_and_the_list() {
    let [seen] = &told(with_two(None))[..] else {
        panic!("one scene for the page");
    };
    let cyan = [
        "CARA",
        "LAT/LON",
        "N",
        "37\u{b0}49.32'",
        "W",
        "097\u{b0}24.80'",
        "HOME",
        "BELA",
        "CARA",
    ];
    assert_eq!(all(seen, CYAN), cyan);
    assert_eq!(all(seen, BLACK).len(), 0);
    let has_check = |seen: &[Seen]| seen.iter().any(|one| one.colour == GREEN);
    assert!(has_check(seen));
    // That of the chosen one, and one in each line of the list.
    assert_eq!(areas(seen, ORANGE).len(), 3);
    let mut page = with_two(None);
    page.point = page.lines[0];
    assert!(!has_check(&told(page)[0]));
}

/// Places in 02177-03b#fig-5-34, a pixel of which is a unit, and in the list of #fig-5-31.
#[test]
fn the_page_is_as_large_as_in_the_figures() {
    let seen = &told(with_two(None))[0];
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let [left, top] = areas(seen, ORANGE)[0][0];
    near(left, 879.0);
    near(top, 89.6);
    let [listed, below] = areas(seen, ORANGE)[1][0];
    near(listed, 856.0);
    let place = |word: &str, colour| {
        let texts = texts(seen, colour);
        let (_, at) = texts.iter().rfind(|(it, _)| it == word).unwrap();
        *at
    };
    let [name, line] = place("BELA", CYAN);
    near(name, 751.0);
    near(line, below + SYMBOL_WIDE / 2.0);
    near(place("HOME", WHITE)[0], 877.0);
    near(place("LAT/LON", CYAN)[0], 996.0);
    for (style, size) in [(VALUE, 12.0), (WORD, 9.3), (LOOK.name, 9.5), (LISTED, 10.6)] {
        near(style.size, size);
    }
    // The widest name does not reach the symbol.
    let faces = Faces::load().unwrap();
    let widest = faces.width(VALUE.face, VALUE.size, "WWWWWW").unwrap();
    assert!(TEXT_X + widest < LISTED_SYMBOL, "{widest}");
}

#[test]
fn without_a_waypoint_there_are_dashes() {
    let seen = &told(UserPage::default())[0];
    let place = ["_", "__\u{b0}__.__'", "_", "___\u{b0}__.__'"];
    assert_eq!(
        all(seen, CYAN),
        [&[NO_IDENT, "_______"][..], &place].concat()
    );
    assert!(areas(seen, ORANGE).is_empty());
}

/// [2: WPT-069]
#[test]
fn what_the_cursor_stands_on_is_dark_on_cyan() {
    let on = |field, entry| {
        let cursor = Cursor {
            field,
            entry,
            is_dark: false,
        };
        let seen = told(with_two(Some(cursor))).remove(0);
        all(&seen, BLACK).join(" ")
    };
    assert_eq!(on(Field::Name, None), "CARA");
    assert_eq!(on(Field::Temporary, None), "Temporary");
    assert_eq!(on(Field::Listed(0), None), "BELA");
    // The cursor counts from the first of the whole list.
    let further = UserPage {
        above: 7,
        ..with_two(Some(Cursor {
            field: Field::Listed(8),
            ..Cursor::default()
        }))
    };
    assert_eq!(all(&told(further)[0], BLACK), ["CARA"]);
    let entry = Entry {
        letters: *b"CARE  ",
        place: 3,
    };
    assert_eq!(on(Field::Name, Some(entry)), "E");
    let dark = Cursor {
        is_dark: true,
        ..Cursor::default()
    };
    assert!(all(&told(with_two(Some(dark)))[0], BLACK).is_empty());
}

/// [2: WPT-093] [2: WPT-101]
#[test]
fn a_question_stands_over_the_page_with_its_answer() {
    for (question, end, is_yes, lit) in [
        (Question::Make(ident("HOME")), "HOME?", true, "Yes"),
        (Question::Delete(ident("HOME")), "HOME?", false, "No"),
    ] {
        let page = UserPage {
            question: Some((question, is_yes)),
            ..with_two(None)
        };
        let scenes = told(page);
        assert_eq!(scenes.len(), 2);
        let [_, second] = &all(&scenes[1], WHITE)[..] else {
            panic!("two lines");
        };
        assert!(second.ends_with(end), "{second}");
        assert_eq!(all(&scenes[1], BLACK), [lit]);
    }
}

/// [2: WPT-059]
#[test]
fn a_longer_list_has_a_bar() {
    let bar = |above, count| {
        let mut page = with_two(None);
        page.lines = [Some(point("BELA", false)); LINES];
        (page.above, page.all) = (above, count);
        let seen = told(page).remove(0);
        assert_eq!(all(&seen, WHITE).len(), 5 + LINES);
        let tops = areas(&seen, BAR_COLOUR);
        tops.last().map(|corners| corners[0][1])
    };
    assert_eq!(bar(0, LINES), None);
    let [_, top, _, _] = BAR;
    assert_eq!(bar(0, LINES + 1), Some(top));
    assert!(bar(1, LINES + 1) > Some(top));
}

/// [2: WPT-104]
#[test]
fn a_creation_fault_stands_over_the_page_without_answers() {
    for (fault, first, second) in [
        (
            UserFault::Full,
            "User waypoint list is full.",
            "Delete unnecessary waypoints.",
        ),
        (UserFault::Exists, "User waypoint already exists.", ""),
    ] {
        let page = UserPage {
            fault: Some(fault),
            ..with_two(None)
        };
        let scenes = told(page);
        assert_eq!(scenes.len(), 2);
        let white = all(&scenes[1], WHITE);
        assert!(white.iter().any(|w| w == first), "{white:?}");
        if !second.is_empty() {
            assert!(white.iter().any(|w| w == second), "{white:?}");
        }
        assert!(all(&scenes[1], BLACK).is_empty());
    }
}
