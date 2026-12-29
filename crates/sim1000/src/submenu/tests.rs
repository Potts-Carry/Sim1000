// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::direct_to::DirectWindow;
use sim1000_avionics::plan_work::PlanWindow;

use super::*;
use crate::direct_to::tests::{both, window};
use crate::plan_window::tests::both as over_the_plan;
use crate::seen::{At, Seen, Shape, areas, texts};

/// Six waypoints of the crew, of which the first four are in sight.
fn lists() -> Submenu {
    let ident = |ident| Some(Ident::new(ident).unwrap());
    Submenu {
        list: List::Recent,
        lines: ["USR000", "KAAA", "KBBB", "KCCC"].map(ident),
        above: 0,
        all: 6,
        selected: None,
        nobody: None,
        may_lack: false,
    }
}

/// What each display has more once the lists are open, first in the window of a direct course and then in that of
/// the flight plan. Their cursor is the only one then.
fn seen(lists: Submenu) -> Vec<Vec<Seen>> {
    let direct = |is_dark, lists| {
        both(DirectWindow {
            is_dark,
            lists,
            ..window()
        })
    };
    let plan = |is_dark, lists| {
        let direct = window();
        over_the_plan(PlanWindow::Entry {
            search: direct.search,
            is_dark,
            found: direct.found,
            way: Placed::default(),
            lists,
        })
    };
    let before = [direct(true, None), plan(true, None)].concat();
    let after = [direct(false, Some(lists)), plan(false, Some(lists))].concat();
    let displays = before.into_iter().zip(after);
    let more = displays.map(|(before, after)| {
        assert_eq!(after[..before.len()], before);
        after[before.len()..].to_vec()
    });
    more.collect()
}

fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    texts(seen, colour)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// The left, upper, right and lower end.
fn ends(corners: &[At]) -> [f32; 4] {
    let of = |axis: usize| corners.iter().map(move |at| at[axis]);
    [
        of(0).fold(f32::MAX, f32::min),
        of(1).fold(f32::MAX, f32::min),
        of(0).fold(f32::MIN, f32::max),
        of(1).fold(f32::MIN, f32::max),
    ]
}

/// The name of the list is dark on cyan, and beside it a green triangle stands for each list that follows.
///
/// [2: FPL-092]
#[test]
fn the_name_of_the_list_stands_between_the_other_lists() {
    for (list, name, before, behind) in [
        (List::Plan, "Flight Plan", NO_OTHER, ANOTHER),
        (List::Nearest, "Nearest", ANOTHER, ANOTHER),
        (List::Recent, "Recent", ANOTHER, ANOTHER),
        (List::User, "User", ANOTHER, NO_OTHER),
    ] {
        for seen in seen(Submenu { list, ..lists() }) {
            assert_eq!(words(&seen, BLACK), [name]);
            let ground = ends(&areas(&seen, CYAN)[0]);
            let triangle = |colour: Rgba8, is_left: bool| {
                let all = areas(&seen, colour);
                let mut all = all.iter().filter(|corners| corners.len() == 3);
                all.any(|corners| {
                    let [left, top, right, foot] = ends(corners);
                    let gap = if is_left {
                        ground[0] - right
                    } else {
                        left - ground[2]
                    };
                    (gap - 4.0).abs() < 0.1 && top > ground[1] && foot < ground[3]
                })
            };
            assert!(triangle(before, true), "{name}");
            assert!(triangle(behind, false), "{name}");
        }
    }
}

/// Four waypoints are in sight, with a bar beside them while there are more.
///
/// [2: FPL-092]
#[test]
fn four_waypoints_are_in_sight_beside_a_bar() {
    let is_bar = |seen: &[Seen]| {
        let thumb = |corners: &Vec<At>| {
            let [left, _, right, _] = ends(corners);
            (right - left - 5.0).abs() < 0.1 && corners.len() == 4
        };
        areas(seen, scroll_bar::COLOUR).iter().any(thumb)
    };
    for seen in seen(lists()) {
        assert_eq!(words(&seen, WHITE), ["USR000", "KAAA", "KBBB", "KCCC"]);
        let lines = texts(&seen, WHITE);
        let steps = lines.windows(2).map(|two| two[1].1[1] - two[0].1[1]);
        assert!(steps.into_iter().all(|step| (step - 24.0).abs() < 0.1));
        assert!(is_bar(&seen));
    }
    for seen in seen(Submenu { all: 4, ..lists() }) {
        assert!(!is_bar(&seen));
    }
}

/// The highlighted one is dark on cyan, also in a list of which the first is above the window, and the name of
/// the list is not any more.
///
/// [2: FPL-092]
#[test]
fn the_highlighted_waypoint_is_dark_on_cyan() {
    let further = Submenu {
        above: 2,
        selected: Some(3),
        ..lists()
    };
    for seen in seen(further) {
        assert_eq!(words(&seen, BLACK), ["KAAA"]);
        assert_eq!(words(&seen, CYAN), ["Recent"]);
        assert_eq!(words(&seen, WHITE), ["USR000", "KBBB", "KCCC"]);
        assert_eq!(areas(&seen, CYAN).len(), 1);
    }
}

/// [2: WPT-108]
#[test]
fn an_empty_or_incomplete_list_of_the_nearest_says_so() {
    let nearest = Submenu {
        list: List::Nearest,
        ..lists()
    };
    for (nobody, said) in [
        (Nobody::NoneNear, &["None Within 200nm"][..]),
        (Nobody::NoneListed, &["None in Database"]),
        (Nobody::NoPosition, &["NO GPS POSITION"]),
        (
            Nobody::Unreadable,
            &["Navigation database", "cannot be read."],
        ),
    ] {
        let empty = Submenu {
            lines: [None; LINES],
            all: 0,
            nobody: Some(nobody),
            ..nearest
        };
        for seen in seen(empty) {
            assert_eq!(words(&seen, WHITE), said);
        }
    }
    let lacking = Submenu {
        may_lack: true,
        ..nearest
    };
    for seen in seen(lacking) {
        assert!(words(&seen, WHITE).contains(&"INCOMPLETE".to_owned()));
    }
}

/// It covers neither the identifier nor anything beside the window of the waypoint.
///
/// [2: FPL-228]
#[test]
fn it_stands_in_the_window_of_the_waypoint() {
    let windows = [
        Rect::new(717.0, 490.0, 306.0, 221.0),
        Rect::new(731.0, 58.0, 293.0, 680.0),
    ];
    let windows = [windows, windows].concat().into_iter();
    let windows = windows.zip([526.0, 130.0, 526.0, 114.0]);
    for ((window, ident), seen) in windows.zip(seen(lists())) {
        let ground = areas(&seen, GROUND);
        let [left, top, right, foot] = ends(&ground.concat());
        assert!(left >= window.x && right <= window.x + window.w);
        assert!(foot <= window.y + window.h);
        // The capitals of the identifier are 15 units high, half of them below their middle.
        assert!(top > ident + 7.5, "{top}");
        for one in &seen {
            if let Shape::Text(word, [x, y], ..) = &one.shape {
                assert!(
                    (left..right).contains(x) && (top..foot).contains(y),
                    "{word}"
                );
            }
        }
    }
}
