// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{EmptyNavDb, NavPoint, PlaceName, PointKind, Region};
use avionics_base::readings::Bearing;
use sim1000_avionics::altitude_entry::{AltitudeEntry, CountedFrom, CrossingAltitude};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::direct_to::{CourseEntry, Crossing, Over};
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
use crate::seen::{Seen, areas, instrument, near, right, texts};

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
        crossing: Crossing::default(),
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
        (
            DirectWindow {
                cursor: Cursor::Hold,
                course: course(1),
                ..base
            },
            &["Hold?"],
        ),
    ] {
        for seen in both(window) {
            assert_eq!(all(&seen, BLACK), lit);
        }
    }
}

/// The altitude, the distance before the waypoint, and what of them is dark on cyan.
///
/// [2: FPL-133] [2: FPL-023] [2: VNV-109]
#[test]
fn the_altitude_and_the_distance_before_the_waypoint_stand_in_their_fields() {
    let (feet, level) = (CrossingAltitude::Feet(3_000.0), CrossingAltitude::Level(90));
    let altitude = |entry| Some(CrossingEntry::Altitude(entry));
    let of_level = |clicks| {
        let mut entry = AltitudeEntry::of(Some(level));
        entry.go(clicks);
        altitude(entry)
    };
    let from = |from| altitude(AltitudeEntry::From(3_000, from));
    let entered = altitude(AltitudeEntry::of(Some(feet)));
    use Cursor::{Altitude, Before, Course};
    for (cursor, altitude, before_nm, entry, told, dark) in [
        (Course, None, 0, None, "_____FT +0NM", None),
        (Course, Some(feet), 5, None, "3000FT -5NM", None),
        (Course, Some(level), 120, None, "FL090 -120NM", None),
        (Altitude, None, 0, None, "_____FT +0NM", Some("_____FT")),
        (Altitude, Some(level), 0, None, "FL090 +0NM", Some("FL090")),
        (Before, Some(feet), 5, None, "3000FT -5NM", Some("-5NM")),
        (Altitude, None, 0, entered, "03000FT +0NM", Some("0")),
        (Altitude, None, 0, of_level(0), "FL090 +0NM", Some("FL")),
        (Altitude, None, 0, of_level(2), "FL090 +0NM", Some("9")),
        (
            Altitude,
            None,
            0,
            from(CountedFrom::Sea),
            "3000MSL +0NM",
            Some("MSL"),
        ),
        (
            Altitude,
            None,
            0,
            from(CountedFrom::Field),
            "3000AGL +0NM",
            Some("AGL"),
        ),
        (
            Before,
            Some(feet),
            0,
            Some(CrossingEntry::before(45)),
            "3000FT -045NM",
            Some("0"),
        ),
    ] {
        for is_dark in [false, true] {
            let crossing = Crossing {
                altitude,
                before_nm,
                entry,
            };
            let shown = DirectWindow {
                cursor,
                crossing,
                is_dark,
                ..window()
            };
            for seen in &both(shown) {
                assert_eq!(line(seen), told.replace(' ', ""), "{cursor:?} {is_dark}");
                let lit = if is_dark { None } else { dark };
                let black = all(seen, BLACK).concat();
                if cursor != Course {
                    assert_eq!(black, lit.unwrap_or_default(), "{told}");
                }
            }
        }
    }
}

/// The first letter stands where that of the altitude stood before.
///
/// [2: FPL-133]
#[test]
fn an_entry_begins_where_the_altitude_did() {
    let level = CrossingAltitude::Level(90);
    let on_letters = {
        let mut entry = AltitudeEntry::of(Some(level));
        entry.go(-9);
        entry
    };
    let lit = |entry: Option<AltitudeEntry>| {
        let crossing = Crossing {
            entry: entry.map(CrossingEntry::Altitude),
            ..Crossing::default()
        };
        let shown = DirectWindow {
            cursor: Cursor::Altitude,
            crossing,
            ..window()
        };
        both(shown).map(|seen| ends_of_the_cursor(&seen))
    };
    let feet = AltitudeEntry::of(Some(CrossingAltitude::Feet(3_000.0)));
    let from = AltitudeEntry::From(3_000, CountedFrom::Field);
    let [whole, figure] = [lit(None), lit(Some(feet))];
    let [letters, word] = [lit(Some(on_letters)), lit(Some(from))];
    for display in 0..2 {
        let left = whole[display][0];
        let [first, end] = figure[display];
        assert!((first - left).abs() < 0.1);
        assert!((letters[display][0] - left).abs() < 0.1);
        // The word is lit behind four figures.
        let figures = 4.0 * (end - first);
        assert!((word[display][0] - left - figures).abs() < 0.1);
    }
}

/// The window has no room for three figures behind where `+0` begins.
///
/// [2: FPL-133 limit]
#[test]
fn every_distance_before_the_waypoint_ends_at_the_same_place() {
    let unit = |before_nm, entry| {
        let shown = DirectWindow {
            cursor: Cursor::Before,
            crossing: Crossing {
                altitude: Some(CrossingAltitude::Feet(3_000.0)),
                before_nm,
                entry,
            },
            // Then nothing is lit.
            is_dark: true,
            ..window()
        };
        both(shown).map(|seen| {
            let mut units = texts(&seen, CYAN);
            units.retain(|(word, _)| word == "NM");
            assert_eq!(units.len(), 1);
            units[0].1
        })
    };
    let none = unit(0, None);
    for ends in [
        unit(5, None),
        unit(999, None),
        unit(0, Some(CrossingEntry::before(999))),
    ] {
        for (one, other) in ends.into_iter().zip(none) {
            assert!(near(one, other), "{one:?} {other:?}");
        }
    }
}

/// Where the ground of the cursor begins and ends in the line of the altitude.
fn ends_of_the_cursor(seen: &[Seen]) -> [f32; 2] {
    let unit = texts(seen, CYAN).into_iter().find(|(word, _)| word == "NM");
    let y = unit.unwrap().1[1];
    let areas = areas(seen, CYAN).into_iter();
    let mut lit = areas.filter(|area| {
        let [top, foot] = [f32::min, f32::max].map(|of| {
            let mut ys = area.iter().map(|at| at[1]);
            let first = ys.next().unwrap();
            ys.fold(first, of)
        });
        top < y && y < foot
    });
    let area = lit.next().unwrap();
    assert_eq!(lit.next(), None);
    let xs = || area.iter().map(|at| at[0]);
    [
        xs().fold(f32::INFINITY, f32::min),
        xs().fold(f32::NEG_INFINITY, f32::max),
    ]
}

/// What stands in the line of the distance before the waypoint, from the left to the right, without the names of the
/// fields.
fn line(seen: &[Seen]) -> String {
    let mut words: Vec<_> = [CYAN, BLACK]
        .into_iter()
        .flat_map(|colour| texts(seen, colour))
        .collect();
    let unit = words.iter().find(|(word, _)| word == "NM");
    let y = unit.unwrap().1[1];
    words.retain(|(_, at)| (at[1] - y).abs() < 5.0);
    // A figure that is entered is told by its right end, where its unit begins.
    words.sort_by_key(|(word, at)| (at[0].round() as i32, word.len()));
    words.into_iter().map(|(word, _)| word).collect()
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
    let label = "Cancel Direct-To NAV";
    let option = MenuOption {
        label,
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
    for (window, there) in [(menu, label), (several, plan_window::DUPLICATES)] {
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
