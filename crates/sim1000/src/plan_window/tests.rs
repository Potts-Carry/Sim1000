// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{EmptyNavDb, NavPoint, PlaceName, PointKind, Region};
use avionics_base::readings::{Bearing, Readings};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim_glass::Rgba8;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::stored_plans::PlanName;
use sim1000_avionics::unit::Act;
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::user_points::{Comment, Reference, UserPoint, UserPoints};
use sim1000_avionics::waypoint::Found;

use super::*;
use crate::colours::{BLACK, WHITE};
use crate::seen::{Seen, instrument, right, texts};

/// The number of the window among the scenes of the flight display.
const SCENE: usize = 12;

/// To activate a leg, by way of a deck in which one was entered: only a plan gives it a number.
fn activate() -> PlanOption {
    let mut points = UserPoints::default();
    assert!(points.add(UserPoint {
        ident: name("A"),
        at: LatLon::new(1.6, 0.1),
        reference: Reference::Place,
        comment: Comment::new("").unwrap(),
        is_temporary: false,
    }));
    let mut deck = Box::<Deck>::default();
    deck.take_user_points(&points);
    let acts = [Act::FlightPlan, Act::SmallFms(2), Act::Enter];
    let hands = acts.map(|act| Hand {
        on: Display::Flight,
        act,
    });
    let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
    deck.step(Time::START, handed, &hands, &EmptyNavDb).unwrap();
    PlanOption::Activate(deck.navigation().plan().legs()[0].id())
}

/// An empty list with this window over it.
fn none<const LINES: usize>(window: PlanWindow) -> PlanList<LINES> {
    PlanList {
        name: PlanName {
            ends: [None, None],
            ..PlanName::default()
        },
        lines: [None; LINES],
        procedures: [None; 3],
        above: 0,
        all: 0,
        active: None,
        on_name: None,
        cursor: None,
        window: Some(window),
        menu: None,
    }
}

fn name(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// What both displays show, each with this window over an empty plan.
pub(crate) fn both(window: PlanWindow) -> [Vec<Seen>; 2] {
    let flight = FlightDisplay {
        window: Some(Window::Plan(none(window))),
        ..FlightDisplay::default()
    };
    let multi_function = MultiFunctionDisplay {
        plan: Some(none(window)),
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    let mut scenes = right(&multi_function);
    assert_eq!(scenes.len(), without + 2);
    [instrument(&flight, SCENE), scenes.pop().unwrap()]
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

fn entered(is_dark: bool, point: Option<&UserPoint>) -> [Vec<Seen>; 2] {
    both(PlanWindow::Entry {
        search: Search::of(Entry {
            letters: *b"BA N  ",
            place: 1,
        }),
        is_dark,
        found: point.map(|point| Found {
            waypoint: Waypoint::of_the_crew(point),
            has_others: false,
        }),
        way: Placed::default(),
        lists: None,
    })
}

/// The cursor is on the whole field until a letter is entered there, and the identifier has none.
///
/// [2: WPT-002]
#[test]
fn a_facility_is_entered_where_it_stands() {
    let farm = UserPoint {
        ident: name("BAN"),
        at: LatLon::new(38.25, -94.1),
        reference: Reference::Place,
        comment: Comment::new("OLD FARM").unwrap(),
        is_temporary: false,
    };
    let found = Found {
        waypoint: Waypoint::of_the_crew(&farm),
        has_others: false,
    };
    let window = |words, is_dark, found| {
        let mut search = Search::of(Entry {
            letters: *b"BAN   ",
            place: 0,
        });
        search.field = Field::Facility;
        search.words = Name::new(words).unwrap();
        both(PlanWindow::Entry {
            search,
            is_dark,
            found,
            way: Placed::default(),
            lists: None,
        })
    };
    for (words, is_dark, found, lit, around) in [
        ("", false, Some(found), &["OLD FARM"][..], &[][..]),
        ("OLD", false, Some(found), &["D"], &["OL", " FARM"]),
        ("OLD ", false, Some(found), &["_"], &["OLD", "FARM"]),
        ("OLD", true, Some(found), &[], &["OLD FARM"]),
        ("OX", false, None, &["X"], &["O"]),
        ("OX", true, None, &[], &["OX"]),
    ] {
        for seen in window(words, is_dark, found) {
            assert_eq!(all(&seen, BLACK), lit, "{words}");
            let cyan = all(&seen, CYAN);
            assert!(
                around.iter().all(|one| cyan.iter().any(|it| it == one)),
                "{words} {cyan:?}"
            );
        }
    }
}

/// Neither goes beyond the window: the beginning is left out, and what is behind the cursor is cut off.
#[test]
fn a_long_name_stays_in_its_window() {
    let long = "ABCDEFGHIJKLMNOPQRSTUVWX";
    let mut search = Search::of(Entry {
        letters: [b' '; 6],
        place: 0,
    });
    search.field = Field::City;
    search.words = Name::new(long).unwrap();
    for seen in both(PlanWindow::Entry {
        search,
        is_dark: false,
        found: None,
        way: Placed::default(),
        lists: None,
    }) {
        assert_eq!(all(&seen, BLACK), ["X"]);
        let cyan = all(&seen, CYAN);
        let before = cyan.iter().find(|word| word.ends_with("VW")).unwrap();
        assert!(before.len() > 10 && before.len() < 23, "{before}");
    }
}

/// The waypoint of the name stands there as soon as the name is that of one.
#[test]
fn a_name_is_entered_letter_by_letter_and_its_waypoint_comes() {
    let letters = ["B", "A", "_", "N", "_", "_"];
    let farm = UserPoint {
        ident: name("BAN"),
        at: LatLon::new(38.25, -94.1),
        reference: Reference::Place,
        comment: Comment::new("OLD FARM").unwrap(),
        is_temporary: false,
    };
    let place = ["N", "38\u{b0}15.00'", "W", "094\u{b0}06.00'"];
    // The one window has the place in the colour of what is entered, and the other in that of what is told.
    for (seen, colour) in entered(false, Some(&farm)).iter().zip([CYAN, WHITE]) {
        let its = all(seen, colour);
        assert!(its.contains(&TITLE.to_owned()));
        assert!(its.windows(4).any(|four| four == place), "{its:?}");
        assert_eq!(all(seen, BLACK), ["A"]);
        let mut cyan = all(seen, CYAN);
        if let Some(first) = cyan.windows(4).position(|four| four == place) {
            cyan.drain(first..first + 4);
        }
        cyan.retain(|word| word != TITLE);
        let without_the_lit = [&letters[..1], &letters[2..], &["OLD FARM"]].concat();
        assert_eq!(cyan, without_the_lit);
    }
    for seen in entered(true, None) {
        assert!(all(&seen, BLACK).is_empty());
        let mut cyan = all(&seen, CYAN);
        cyan.retain(|word| word != TITLE);
        assert_eq!(cyan, letters);
    }
}

/// An airport with a tower and a beacon of one name, of which the second is highlighted.
fn alike() -> Duplicates {
    let of = |kind, name: &str, region: &str, north| {
        let point = NavPoint {
            name: PlaceName::new(name).unwrap(),
            region: Region::new(region).unwrap(),
            towered: kind == PointKind::Airport,
            ..NavPoint::new(self::name("IA"), kind, LatLon::new(north, -78.838_333))
        };
        Waypoint::of_the_database(&point, &EmptyNavDb)
    };
    let mut first = of(PointKind::Airport, "LOGAN CO", "IL", 40.0);
    first.city = PlaceName::new("LINCOLN").unwrap();
    let second = of(PointKind::Ndb, "KATHI", "NY", 43.109_17);
    Duplicates {
        ident: name("IA"),
        near: LatLon::new(0.0, 0.0),
        lines: [Some(first), Some(second), None, None],
        above: 0,
        all: 2,
        selected: 1,
    }
}

/// Each has a line with what it is and where. Of the highlighted one there is all that is known.
#[test]
fn the_waypoints_of_one_name_stand_below_one_another() {
    let way = Placed::Measured(Ahead {
        distance_nm: Some(764.8),
        bearing: Some(Bearing(66.0)),
    });
    let window = PlanWindow::Duplicates { all: alike(), way };
    let told = [
        "KATHI",
        "N",
        "43\u{b0}06.55'",
        "W",
        "078\u{b0}50.30'",
        "066\u{b0}",
        "765",
        "NM",
    ];
    for (seen, title) in both(window).iter().zip([CYAN, WHITE]) {
        assert!(all(seen, title).iter().any(|word| word == DUPLICATES));
        let white = all(seen, WHITE);
        let kinds = white
            .iter()
            .filter(|word| ["APT", "NDB"].contains(&word.as_str()));
        assert_eq!(kinds.collect::<Vec<_>>(), ["APT", "NDB"]);
        assert!(white.iter().any(|word| word == "IA"));
        assert!(
            white.windows(told.len()).any(|words| words == told),
            "{white:?}"
        );
        assert_eq!(all(seen, BLACK), ["NY"]);
        assert!(all(seen, CYAN).iter().any(|word| word == "IL"));
        let foot = white.join(" ");
        assert!(
            foot.contains("Press \"ENT\" to select duplicate or \"CLR\" to cancel"),
            "{foot}"
        );
    }
    let first = Duplicates {
        selected: 0,
        ..alike()
    };
    for seen in both(PlanWindow::Duplicates { all: first, way }) {
        assert_eq!(all(&seen, BLACK), ["IL"]);
        let white = all(&seen, WHITE);
        assert!(
            white
                .windows(2)
                .any(|two| two == ["LINCOLN IL", "LOGAN CO"]),
            "{white:?}"
        );
    }
}

/// Of a list that goes on above the window the highlight is on the line that has it.
#[test]
fn the_highlight_is_where_the_list_has_been_moved_to() {
    let moved = Duplicates {
        above: 3,
        all: 5,
        selected: 4,
        ..alike()
    };
    let way = Placed::default();
    for seen in both(PlanWindow::Duplicates { all: moved, way }) {
        assert_eq!(all(&seen, BLACK), ["NY"]);
    }
}

/// [2: WPT-094] [2: FPL-098] [2: FPL-087] [2: FPL-096] [2: FPL-199] [2: FPL-203]
/// [2: FPL-090] [2: FPL-237]
#[test]
fn what_is_asked_and_said_stands_there_in_the_words_of_the_guide() {
    let question = |what, is_yes| PlanWindow::Question { what, is_yes };
    let make = PlanQuestion::Make(name("ABC"));
    let remove = PlanQuestion::Remove(name("ABC"));
    let activate = PlanQuestion::Chosen(activate());
    let asks = ["ABC does not exist.", "Create User Waypoint?"];
    let full = ["Flight plan is full.", "Remove unnecessary waypoints."];
    for (window, words, lit, other) in [
        (question(make, true), &asks[..], Some("Yes"), Some("No")),
        (question(make, false), &asks[..], Some("No"), Some("Yes")),
        (
            question(remove, true),
            &["Remove ABC?"][..],
            Some("OK"),
            Some("Cancel"),
        ),
        (
            question(remove, false),
            &["Remove ABC?"][..],
            Some("Cancel"),
            Some("OK"),
        ),
        (
            question(activate, true),
            &["Activate Leg"][..],
            Some("Activate?"),
            Some("Cancel"),
        ),
        (
            question(activate, false),
            &["Activate Leg"][..],
            Some("Cancel"),
            Some("Activate?"),
        ),
        (
            question(PlanQuestion::Chosen(PlanOption::Invert), true),
            &["Invert active flight plan?"][..],
            Some("OK"),
            Some("Cancel"),
        ),
        (
            question(PlanQuestion::Chosen(PlanOption::Delete), false),
            &["Delete all waypoints in", "flight plan?"][..],
            Some("Cancel"),
            Some("OK"),
        ),
        (PlanWindow::Fault(PlanFault::Full), &full[..], None, None),
        (
            PlanWindow::Fault(PlanFault::Invalid),
            &["Invalid flight plan modification"][..],
            None,
            None,
        ),
        (
            PlanWindow::Modified,
            &["Flight Plan Modified By Other User"][..],
            None,
            None,
        ),
    ] {
        for seen in both(window) {
            let white = all(&seen, WHITE);
            for word in words {
                assert!(white.iter().any(|one| one == word), "{word} in {white:?}");
            }
            assert_eq!(all(&seen, BLACK), Vec::from_iter(lit));
            let cyan = all(&seen, CYAN);
            let answers = ["Yes", "No", "OK", "Cancel", "Activate?"];
            let answers = cyan.iter().filter(|word| answers.contains(&word.as_str()));
            assert_eq!(Vec::from_iter(answers), Vec::from_iter(other));
        }
    }
}

/// [2: FPL-233]
#[test]
fn the_crew_is_asked_before_a_plan_is_stored_and_told_that_there_is_no_place() {
    let what = PlanQuestion::Chosen(PlanOption::Store);
    let has = |words: Vec<String>, word: &str| words.iter().any(|one| one == word);
    for (is_yes, lit, other) in [(true, "OK", "Cancel"), (false, "Cancel", "OK")] {
        for seen in both(PlanWindow::Question { what, is_yes }) {
            assert!(has(all(&seen, WHITE), "Store flight plan?"));
            assert_eq!(all(&seen, BLACK), [lit]);
            assert!(has(all(&seen, CYAN), other));
        }
    }
    for seen in both(PlanWindow::Fault(PlanFault::NoFreePlace)) {
        assert!(has(all(&seen, WHITE), "Flight plan memory is full."));
        assert!(has(all(&seen, WHITE), "Delete unnecessary flight plans."));
        assert!(all(&seen, BLACK).is_empty());
    }
}

/// It names the procedure as the line above its points does.
///
/// [2: PRC-115]
#[test]
fn what_is_asked_before_a_procedure_goes_names_it() {
    let loaded = crate::procedures::tests::window().loaded;
    let names = ["KBBB-FAR.INTO3.ALL", "KAAA-RW01.AWAY4.AWAYS"];
    for (procedure, name) in loaded.into_iter().flatten().zip(names) {
        let what = PlanQuestion::Chosen(PlanOption::Remove(procedure));
        for (is_yes, lit) in [(true, "OK"), (false, "Cancel")] {
            for seen in both(PlanWindow::Question { what, is_yes }) {
                let white = all(&seen, WHITE);
                let asked = [format!("Remove {name}"), "from flight plan?".to_owned()];
                assert!(asked.iter().all(|line| white.contains(line)), "{white:?}");
                assert_eq!(all(&seen, BLACK), [lit]);
            }
        }
    }
}

/// [2: WPT-104]
#[test]
fn faults_stand_without_answers() {
    for (fault, words) in [
        (
            PlanFault::UserPointsFull,
            &[
                "User waypoint list is full.",
                "Delete unnecessary waypoints.",
            ][..],
        ),
        (
            PlanFault::UserPointExists,
            &["User waypoint already exists."][..],
        ),
        (
            PlanFault::NoProcedure,
            &["Procedure is no longer available.", "It has been removed."][..],
        ),
        (
            PlanFault::DatabaseUnreadable,
            &[
                "Navigation database cannot be read.",
                "No waypoint is created.",
            ][..],
        ),
    ] {
        for seen in both(PlanWindow::Fault(fault)) {
            let white = all(&seen, WHITE);
            for word in words {
                assert!(white.iter().any(|one| one == word), "{word} in {white:?}");
            }
            assert!(all(&seen, BLACK).is_empty());
        }
    }
}
