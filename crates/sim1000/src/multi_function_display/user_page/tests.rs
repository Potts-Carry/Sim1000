// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim_glass::Faces;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_comment::CommentEntry;
use sim1000_avionics::user_page::{Entry, Form, LINES};
use sim1000_avionics::user_points::{Comment, Reference, UserPoint};

use super::*;
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{Seen, Shape, areas, right, texts};

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

fn point(name: &str, is_temporary: bool) -> UserPoint {
    UserPoint {
        ident: ident(name),
        at: LatLon::new(37.822, -97.413_333),
        reference: Reference::Place,
        comment: Comment::new("HOME").unwrap(),
        is_temporary,
    }
}

/// The scenes that the page adds to those of every page.
pub(super) fn told(page: UserPage) -> Vec<Vec<Seen>> {
    let shown = MultiFunctionDisplay {
        user: Some(page),
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    right(&shown).split_off(without)
}

pub(super) fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

pub(in crate::multi_function_display) fn with_two(cursor: Option<Cursor>) -> UserPage {
    let mut lines = [None; LINES];
    lines[0] = Some(point("BELA", false));
    lines[1] = Some(point("CARA", true));
    UserPage {
        point: lines[1],
        form: lines[1].as_ref().map(Form::of),
        lines,
        above: 0,
        all: 2,
        is_list_hidden: false,
        cursor,
        question: None,
        setup: None,
        window: None,
        fault: None,
    }
}

/// [2: WPT-085]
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

/// Places in 02177-03b#fig-5-34 and in the list of #fig-5-31, each with the size of its pixels.
#[test]
fn the_page_is_as_large_as_in_the_figures() {
    let seen = &told(with_two(None))[0];
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let [left, top] = areas(seen, ORANGE)[0][0];
    near(left, 875.2);
    near(top, 99.0);
    let [listed, below] = areas(seen, ORANGE)[1][0];
    near(listed, 866.0);
    let place = |word: &str, colour| {
        let texts = texts(seen, colour);
        let (_, at) = texts.iter().rfind(|(it, _)| it == word).unwrap();
        *at
    };
    let [name, line] = place("BELA", CYAN);
    near(name, 753.0);
    near(line, below + SYMBOL_WIDE / 2.0);
    near(line, 436.0);
    let foots = boxes(seen).map(|[_, top, _, foot]| [top, foot]);
    let measured = [
        [79.3, 185.2],
        [211.8, 256.0],
        [281.4, 388.1],
        [408.9, 697.1],
    ];
    for (is, to) in foots.zip(measured) {
        near(is[0], to[0]);
        near(is[1], to[1]);
    }
    assert_eq!(boxes(seen).count(), measured.len());
    near(place("HOME", CYAN)[1], 235.0);
    near(place("HOME", WHITE)[0], 886.0);
    near(place("LAT/LON", CYAN)[0], 986.0);
    let sizes = [VALUE, WORD, LOOK.name, LISTED].map(|style| style.size);
    assert_eq!(sizes, [14.5, 12.0, 12.0, 12.0]);
    // The widest name does not reach the symbol.
    let faces = Faces::load().unwrap();
    let widest = faces.width(VALUE.face, VALUE.size, "WWWWWW").unwrap();
    assert!(TEXT_X + widest < LISTED_SYMBOL, "{widest}");
}

/// The lines in the boxes, and the field with its frame: 02177-03b#fig-5-34.
#[test]
fn the_fields_stand_where_they_do_in_the_figure() {
    let seen = &told(with_two(None))[0];
    let height = |word: &str, colour| {
        let texts = texts(seen, colour);
        let (_, at) = texts.iter().find(|(it, _)| it == word).unwrap();
        at[1]
    };
    for (word, colour, y) in [
        ("CARA", CYAN, 102.3),
        ("Temporary", WHITE, 135.2),
        ("Waypoint Type", LABEL, 165.8),
        ("LAT/LON", CYAN, 165.8),
        ("N", CYAN, 303.9),
        ("W", CYAN, 328.0),
        // The first line of the list, and from there to the second.
        ("BELA", CYAN, 436.1),
    ] {
        assert!((height(word, colour) - y).abs() < 1.0, "{word}");
    }
    let listed = texts(seen, CYAN).into_iter().rfind(|(it, _)| it == "CARA");
    let (_, [_, second]) = listed.unwrap();
    assert!((second - height("BELA", CYAN) - 24.1).abs() < 0.5);
    let on_the_field = Cursor {
        field: Field::Temporary,
        ..Cursor::default()
    };
    let lit = areas(&told(with_two(Some(on_the_field)))[0], CYAN);
    let ends = |axis: usize| {
        let all = lit[0].iter().map(move |at| at[axis]);
        [
            all.clone().fold(f32::MAX, f32::min),
            all.fold(0.0, f32::max),
        ]
    };
    for (is, to) in [(ends(0), [747.9, 841.5]), (ends(1), [124.7, 145.7])] {
        assert!((is[0] - to[0]).abs() < 1.0 && (is[1] - to[1]).abs() < 1.0);
    }
}

/// The box above the list has the whole of the longest comment, and the list as much of it as has room.
///
/// [2: WPT-089 limit]
#[test]
fn a_long_comment_keeps_its_size_in_the_list() {
    let long = "WIDE MEADOW BY THE WATERS";
    // One letter more is refused.
    assert!(Comment::new(&format!("{long}S")).is_err());
    let mut page = with_two(None);
    let longest = UserPoint {
        comment: Comment::new(long).unwrap(),
        ..point("CARA", true)
    };
    page.point = Some(longest);
    page.lines[1] = Some(longest);
    let seen = &told(page)[0];
    assert!(all(seen, CYAN).iter().any(|word| word == long));
    let sizes = seen.iter().filter_map(|seen| match &seen.shape {
        Shape::Text(word, at, size, _) if long.starts_with(word.as_str()) => {
            (seen.colour == WHITE).then_some((word.len(), at[0], *size))
        }
        _ => None,
    });
    let &[(letters, left, size)] = &sizes.collect::<Vec<_>>()[..] else {
        panic!("one line of the list has it");
    };
    let plain = seen.iter().find_map(|seen| match &seen.shape {
        Shape::Text(word, _, size, _) if word == "HOME" => Some(*size),
        _ => None,
    });
    assert_eq!(Some(size), plain);
    let faces = Faces::load().unwrap();
    let wide = |letters: usize| {
        let word = &long[..letters];
        faces.width(LISTED.face, LISTED.size, word).unwrap()
    };
    let [first, room] = LISTED_COMMENT;
    assert!((left - first).abs() < 0.1);
    assert!(
        wide(letters) <= room && wide(letters + 1) > room,
        "{letters}"
    );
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
            ..Cursor::default()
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

/// The cursor on what is written, and the letter that is chosen. One without a letter can be found too.
///
/// [2: WPT-127]
#[test]
fn a_comment_is_dark_under_the_cursor_and_is_written_by_letters() {
    let on = |words: &str, entry: Option<CommentEntry>, is_dark| {
        let cursor = Cursor {
            field: Field::Comment,
            comment: entry,
            is_dark,
            ..Cursor::default()
        };
        let mut page = with_two(Some(cursor));
        let comment = Comment::new(words).unwrap();
        page.point = page.point.map(|point| UserPoint { comment, ..point });
        told(page).remove(0)
    };
    assert_eq!(all(&on("HOME", None, false), BLACK), ["HOME"]);
    assert!(all(&on("HOME", None, true), BLACK).is_empty());
    let lit = areas(&on("", None, false), CYAN);
    assert!(
        lit.len() == 1 && lit[0][1][0] - lit[0][0][0] > 10.0,
        "{lit:?}"
    );
    let mut entry = CommentEntry::of_waypoint(&Comment::new("A/BC").unwrap());
    entry.place = 2;
    let seen = on("HOME", Some(entry), false);
    assert_eq!(all(&seen, BLACK), ["B"]);
    assert!(all(&seen, CYAN).iter().any(|word| word == "A/"));
    let dark = on("HOME", Some(entry), true);
    assert!(all(&dark, BLACK).is_empty());
    assert!(
        all(&dark, CYAN)
            .iter()
            .any(|word| word.trim_end() == "A/BC")
    );
}

/// [2: WPT-093]
#[test]
fn a_question_stands_over_the_page_with_its_answer() {
    for (question, end, is_yes, lit) in [
        (Question::Make(ident("HOME")), "HOME?", true, "Yes"),
        (Question::Delete(ident("HOME")), "HOME?", false, "No"),
        (Question::DeleteAll, "all user waypoints?", true, "Yes"),
        (
            Question::Rename {
                from: ident("HOME"),
                to: ident("FARM"),
            },
            "waypoint HOME to FARM?",
            true,
            "Yes",
        ),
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

/// [2: WPT-100]
#[test]
fn the_window_for_new_waypoints_has_one_field() {
    for (storage, word) in [
        (Storage::Normal, "Normal"),
        (Storage::Temporary, "Temporary"),
    ] {
        for is_dark in [false, true] {
            let page = UserPage {
                setup: Some((storage, is_dark)),
                ..with_two(None)
            };
            let scenes = told(page);
            assert_eq!(scenes.len(), 2);
            assert_eq!(all(&scenes[1], WHITE)[0], "Waypoint Setup");
            let colour = if is_dark { CYAN } else { BLACK };
            assert_eq!(all(&scenes[1], colour), [word]);
        }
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
        assert_eq!(all(&seen, WHITE).len(), 8 + LINES);
        let tops = areas(&seen, BAR_COLOUR);
        tops.last().map(|corners| corners[0][1])
    };
    assert_eq!(bar(0, LINES), None);
    let [_, top, _, _] = BAR;
    assert_eq!(bar(0, LINES + 1), Some(top));
    assert!(bar(1, LINES + 1) > Some(top));
}

/// Where they stand in 02177-00b#fig-5-40, which has one waypoint.
///
/// [2: WPT-133]
#[test]
fn under_the_list_stands_how_many_there_are() {
    let page = UserPage {
        all: 1,
        ..with_two(None)
    };
    let seen = &told(page)[0];
    let place = |word: &str, colour| {
        let texts = texts(seen, colour);
        texts.into_iter().rfind(|(it, _)| it == word).unwrap().1
    };
    let faces = Faces::load().unwrap();
    let wide = |style: Text, word| faces.width(style.face, style.size, word).unwrap();
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let [name, y] = place("Used Waypoints", LABEL);
    near(name, 752.4);
    near(y, 678.2);
    near(place("1000", WHITE)[0], 1007.7);
    // As every word of this size here it is a little wider than in the figure.
    let [measured, ours] = [118.0, wide(WORD, "Used Waypoints")];
    assert!((ours / measured - 1.0).abs() < 0.05, "{ours}");
    // The last line of the list ends above the rule.
    assert!(FIRST + PITCH * (LINES as f32 - 0.5) < RULE.y, "{LINES}");
    assert!(place("1", WHITE)[0] < place("/", WHITE)[0]);
    let full = UserPage {
        all: MOST,
        ..with_two(None)
    };
    let both = all(&told(full)[0], WHITE);
    assert_eq!(both.iter().filter(|word| *word == "1000").count(), 2);
}

/// [2: WPT-132]
#[test]
fn a_list_that_is_put_away_is_not_drawn() {
    let page = UserPage {
        is_list_hidden: true,
        ..with_two(None)
    };
    let seen = &told(page)[0];
    assert_eq!(boxes(seen).count(), 3);
    assert!(!all(seen, CYAN).contains(&"BELA".to_owned()));
    let words = [all(seen, WHITE), all(seen, LABEL)].concat();
    assert!(
        !words
            .iter()
            .any(|word| word.contains("Used") || word.contains("List"))
    );
}

/// [2: WPT-104] [2: WPT-121] [2: WPT-124] [2: WPT-135] [2: WPT-137]
#[test]
fn a_fault_stands_over_the_page_without_answers() {
    for (fault, first, second) in [
        (
            UserFault::Full,
            "User waypoint list is full.",
            "Delete unnecessary waypoints.",
        ),
        (UserFault::Exists, "User waypoint already exists.", ""),
        (
            UserFault::Unreadable,
            "Navigation database cannot be read.",
            "The waypoint is not changed.",
        ),
        (
            UserFault::Itself,
            "A waypoint cannot be",
            "its own reference.",
        ),
        (
            UserFault::NoCrossing,
            "The radials do not cross.",
            "The waypoint is not moved.",
        ),
        (
            UserFault::Flown,
            "Waypoint is in use for navigation",
            "and cannot be moved or renamed.",
        ),
        (
            UserFault::NameFlown,
            "Name is in use for navigation.",
            "Choose another name.",
        ),
        (
            UserFault::NoPosition,
            "NO GPS POSITION",
            "No waypoint is created.",
        ),
        (
            UserFault::NoVariation,
            "Magnetic variation is not known.",
            "The waypoint is not changed.",
        ),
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
