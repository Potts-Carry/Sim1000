// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{EmptyNavDb, NavPoint, PlaceName, PointKind, Region};
use avionics_base::readings::Bearing;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::direct_to::{CANCEL, CourseEntry, Over};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::menu::{Menu, MenuOption};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_work::PlanFault;
use sim1000_avionics::setup::Units;
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::waypoint::{Duplicates, Found, Search, Waypoint};

use super::*;
use crate::seen::{Seen, instrument, right, texts};

/// The number of the window among the scenes of the flight display.
const SCENE: usize = 12;

fn waypoint() -> Waypoint {
    let ident = Ident::new("KAAA").unwrap();
    let point = NavPoint {
        name: PlaceName::new("LOGAN CO").unwrap(),
        region: Region::new("NE").unwrap(),
        ..NavPoint::new(ident, PointKind::Airport, LatLon::new(1.0, 0.0))
    };
    let mut waypoint = Waypoint::of_the_database(&point, &EmptyNavDb);
    waypoint.city = PlaceName::new("LINCOLN").unwrap();
    waypoint
}

/// The window with a waypoint and the way there, and its cursor on the waypoint.
pub(crate) fn window() -> DirectWindow {
    DirectWindow {
        cursor: Cursor::Waypoint,
        is_dark: false,
        search: Search::whole(Some(waypoint().ident)),
        found: Some(Found {
            waypoint: waypoint(),
            has_others: false,
        }),
        way: Placed::Measured(Ahead {
            distance_nm: Some(203.4),
            bearing: Some(Bearing(182.2)),
        }),
        straight: Some(177),
        course: None,
        lists: None,
        over: None,
        menu: None,
    }
}

/// What each display shows of it.
pub(crate) fn both(window: DirectWindow) -> [Vec<Seen>; 2] {
    both_from(window, North::Magnetic)
}

/// The same with the directions counted from this north.
pub(crate) fn both_from(window: DirectWindow, north: North) -> [Vec<Seen>; 2] {
    let units = Units {
        north,
        ..Units::default()
    };
    let flight = FlightDisplay {
        window: Some(Window::Direct(window)),
        units,
        ..FlightDisplay::default()
    };
    let multi_function = MultiFunctionDisplay {
        key: Some(KeyWindow::Direct(window)),
        units,
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    let mut scenes = right(&multi_function);
    assert_eq!(scenes.len(), without + 1);
    [instrument(&flight, SCENE), scenes.pop().unwrap()]
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// All words of one colour in a row, for what is written in several parts.
fn joined(seen: &[Seen], colour: Rgba8) -> String {
    all(seen, colour).concat()
}

/// The heading of a window is cyan on one display and white on the other.
fn has(seen: &[Seen], word: &str) -> bool {
    let mut texts = [WHITE, BLACK, CYAN].into_iter();
    texts.any(|colour| all(seen, colour).iter().any(|it| it == word))
}

/// The course is that of the way straight there while the crew has entered none, and not the bearing.
#[test]
fn it_has_the_waypoint_the_way_there_and_the_course() {
    for seen in both(window()) {
        let cyan = joined(&seen, CYAN);
        for part in ["LOGAN CO", "LINCOLN NE", "_____FT", "+0NM", "177\u{b0}"] {
            assert!(cyan.contains(part), "{part} {cyan}");
        }
        // The whole identifier is under the cursor.
        assert_eq!(all(&seen, BLACK), ["KAAA"]);
        let white = joined(&seen, WHITE);
        for part in ["182\u{b0}", "203NM", "Activate?", "Hold?"] {
            assert!(white.contains(part), "{part} {white}");
        }
        assert!(has(&seen, TITLE));
    }
}

#[test]
fn what_is_not_known_is_a_line() {
    let empty = DirectWindow {
        search: Search::whole(None),
        found: None,
        way: Placed::default(),
        straight: None,
        ..window()
    };
    for seen in both(empty) {
        assert_eq!(all(&seen, BLACK), ["______"]);
        assert!(joined(&seen, WHITE).contains("___\u{b0}"));
        assert!(joined(&seen, CYAN).contains("___\u{b0}"));
        assert!(!joined(&seen, CYAN).contains("LOGAN"));
    }
}

/// One thing at a time is under the cursor, and where something is entered it flashes.
#[test]
fn the_cursor_stands_where_it_is() {
    let letters = Search::of(Entry {
        letters: *b"KA    ",
        place: 1,
    });
    let course = |place| {
        Some(CourseEntry {
            figures: [0, 9, 5],
            place,
        })
    };
    let base = window();
    for (window, lit) in [
        (base, &["KAAA"][..]),
        (
            DirectWindow {
                search: letters,
                ..base
            },
            &["A"],
        ),
        (
            DirectWindow {
                search: letters,
                is_dark: true,
                ..base
            },
            &[],
        ),
        (
            DirectWindow {
                cursor: Cursor::Course,
                ..base
            },
            &["1", "7", "7"],
        ),
        (
            DirectWindow {
                cursor: Cursor::Course,
                course: course(1),
                ..base
            },
            &["9"],
        ),
        (
            DirectWindow {
                cursor: Cursor::Course,
                course: course(1),
                is_dark: true,
                ..base
            },
            &[],
        ),
        (
            DirectWindow {
                cursor: Cursor::Activate,
                course: course(1),
                ..base
            },
            &["Activate?"],
        ),
    ] {
        for seen in both(window) {
            assert_eq!(all(&seen, BLACK), lit);
        }
    }
}

/// The figures of the crew stand there then, and the bearing still stands above them.
#[test]
fn the_course_that_is_entered_takes_the_place_of_the_other() {
    let entered = DirectWindow {
        cursor: Cursor::Activate,
        course: Some(CourseEntry {
            figures: [0, 9, 5],
            place: 0,
        }),
        ..window()
    };
    for seen in both(entered) {
        let cyan = joined(&seen, CYAN);
        assert!(
            cyan.contains("095\u{b0}") && !cyan.contains("177"),
            "{cyan}"
        );
        assert!(joined(&seen, WHITE).contains("182\u{b0}"));
    }
}

/// Only one of them stands there.
#[test]
fn what_stands_over_the_window_takes_its_place() {
    let option = MenuOption {
        label: CANCEL,
        is_available: true,
    };
    let menu = DirectWindow {
        menu: Some(Menu::new([option], Some(0))),
        ..window()
    };
    let several = DirectWindow {
        over: Some(Over::Duplicates(Duplicates {
            ident: Ident::new("KAAA").unwrap(),
            near: LatLon::new(0.0, 0.0),
            lines: [Some(waypoint()), Some(waypoint()), None, None],
            above: 0,
            all: 2,
            selected: 0,
        })),
        ..window()
    };
    for (window, there) in [(menu, CANCEL), (several, plan_window::DUPLICATES)] {
        for seen in both(window) {
            assert!(has(&seen, there) && !has(&seen, TITLE), "{there}");
        }
    }
    // What is said stands over the window, which goes on to be seen around it.
    let words = |window| both(window).map(|seen| all(&seen, WHITE));
    for (why, said) in [
        (PlanFault::Invalid, "Invalid flight plan modification"),
        (PlanFault::NoPosition, "NO GPS POSITION"),
        (
            PlanFault::DatabaseUnreadable,
            "Navigation database cannot be read.",
        ),
    ] {
        let fault = DirectWindow {
            over: Some(Over::Fault(why)),
            ..window()
        };
        for (with, without) in words(fault).iter().zip(words(window())) {
            assert!(with.starts_with(&without) && with.len() > without.len());
        }
        for seen in both(fault) {
            assert!(has(&seen, said), "{said}");
        }
    }
}
