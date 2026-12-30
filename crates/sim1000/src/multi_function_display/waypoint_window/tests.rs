// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    Count, EmptyNavDb, Found as Went, NavDb, NavDbError, NavPoint, PointKind, Region,
};
use avionics_base::readings::{Bearing, Readings};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim_glass::Faces;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::stored_plans::PlanName;
use sim1000_avionics::unit::Act;
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::user_points::{Comment, Reference, UserPoint};
use sim1000_avionics::waypoint::{Found, Search, Waypoint};

use super::*;
use crate::colours::{BLACK, ORANGE};
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{Seen, Shape, right, texts};
use crate::waypoint_sign::PURPLE;

const FOOT: &str = "Press \"ENT\" to accept";

/// The window over an empty plan, with a waypoint or none and the way there.
fn window(waypoint: Option<Waypoint>, way: Ahead) -> Vec<Seen> {
    let found = waypoint.map(|waypoint| Found {
        waypoint,
        has_others: false,
    });
    with(PlanWindow::Entry {
        search: Search::of(Entry {
            letters: *b"BAN   ",
            place: 3,
        }),
        is_dark: false,
        found,
        way: Placed::Measured(way),
        lists: None,
    })
}

/// This window over an empty plan.
fn with(window: PlanWindow) -> Vec<Seen> {
    let list = PlanList {
        name: PlanName {
            ends: [None, None],
            ..PlanName::default()
        },
        lines: [None; _],
        procedures: [None; 3],
        above: 0,
        all: 0,
        active: None,
        on_name: None,
        cursor: None,
        window: Some(window),
        menu: None,
    };
    let display = MultiFunctionDisplay {
        plan: Some(list),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

fn farm() -> Waypoint {
    Waypoint::of_the_crew(&UserPoint {
        ident: Ident::new("BAN").unwrap(),
        at: LatLon::new(38.25, -94.1),
        reference: Reference::Place,
        comment: Comment::new("OLD FARM").unwrap(),
        is_temporary: false,
    })
}

fn white(seen: &[Seen]) -> Vec<String> {
    let texts = texts(seen, WHITE).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// [2: WPT-005]
#[test]
fn the_window_has_its_boxes_the_way_and_what_accepts_it() {
    let way = Ahead {
        distance_nm: Some(25.6),
        bearing: Some(Bearing(7.4)),
    };
    let seen = window(Some(farm()), way);
    let names = [TITLE, "Ident, Facility, City", "Map", "Location", "BAN"];
    let far = ["007\u{b0}", "25.6", "NM"];
    let at = ["N", "38\u{b0}15.00'", "W", "094\u{b0}06.00'", FOOT];
    assert_eq!(white(&seen), [&names[..], &far, &at].concat());
    let labels: Vec<_> = texts(&seen, LABEL).into_iter().map(|(it, _)| it).collect();
    assert_eq!(labels, ["BRG", "DIS"]);
}

#[test]
fn the_foot_says_when_others_have_the_same_name() {
    let foot = |has_others| {
        let mut waypoint = farm();
        waypoint.region = Region::new("NY").unwrap();
        let seen = with(PlanWindow::Entry {
            search: Search::of(Entry {
                letters: *b"BAN   ",
                place: 3,
            }),
            is_dark: false,
            found: Some(Found {
                waypoint,
                has_others,
            }),
            way: Placed::default(),
            lists: None,
        });
        let white = white(&seen);
        assert!(white.iter().any(|word| word == "NY"), "{white:?}");
        white.last().unwrap().clone()
    };
    assert_eq!(foot(false), FOOT);
    assert_eq!(foot(true), "Press \"ENT\" for duplicates");
}

/// Two beacons of one name.
struct Two;

impl Two {
    fn give(each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>) -> Result<Went, NavDbError> {
        let mut count = Count::of(usize::MAX);
        for north in [1.0, 2.0] {
            let at = LatLon::new(north, 0.0);
            let point = NavPoint::new(Ident::new("IA").unwrap(), PointKind::Ndb, at);
            if count.give(|| each(&point)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }
}

impl NavDb for Two {
    fn named(
        &self,
        ident: &str,
        _near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        assert_eq!(ident, "IA");
        Self::give(each)
    }

    fn starting_with(
        &self,
        prefix: &str,
        _near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        assert_eq!(prefix, "I");
        Self::give(each)
    }
}

/// [2: WPT-006]
#[test]
fn the_key_opens_the_duplicates_as_the_foot_says() {
    let mut deck = Box::<Deck>::default();
    let mut now = Time::START;
    let mut after = |acts: &[Act]| {
        now = now.after(Duration::from_millis(100));
        let hands = acts.iter().map(|act| Hand {
            on: Display::MultiFunction,
            act: *act,
        });
        let hands: Vec<_> = hands.collect();
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        deck.step(now, handed, &hands, &Two).unwrap();
        let shown = deck.multi_function_display().unwrap().unit.shown();
        white(&right(shown).pop().unwrap())
    };
    after(&[Act::FlightPlan]);
    // One click opens the entry, and the I is nine from the blank.
    let entry = after(&[Act::PushFms, Act::SmallFms(1), Act::SmallFms(9)]);
    assert!(entry.contains(&TITLE.to_owned()), "{entry:?}");
    assert_eq!(entry.last().unwrap(), "Press \"ENT\" for duplicates");
    let chosen = after(&[Act::Enter]);
    assert!(chosen.contains(&DUPLICATES.to_owned()), "{chosen:?}");
}

/// An airport and a visual point have one name.
///
/// [2: WPT-007]
#[test]
fn the_duplicates_have_their_boxes_kinds_signs_and_regions() {
    let of = |kind, region: &str| {
        let mut point = NavPoint::new(Ident::new("BAN").unwrap(), kind, LatLon::new(1.0, 1.0));
        point.region = Region::new(region).unwrap();
        Waypoint::of_the_database(&point, &EmptyNavDb)
    };
    let all = Duplicates {
        ident: Ident::new("BAN").unwrap(),
        near: LatLon::new(0.0, 0.0),
        lines: [
            Some(of(PointKind::Airport, "NY")),
            Some(of(PointKind::VisualPoint, "VT")),
            None,
            None,
        ],
        above: 0,
        all: 2,
        selected: 0,
    };
    let way = Placed::default();
    let seen = with(PlanWindow::Duplicates { all, way });
    let white = white(&seen);
    for word in ["Waypoint", "Duplicates", "Information", "BAN", "APT", "VRP"] {
        assert!(white.iter().any(|it| it == word), "{word} in {white:?}");
    }
    assert_eq!(texts(&seen, BLACK)[0].0, "NY");
    assert!(texts(&seen, CYAN).iter().any(|(it, _)| it == "VT"));
    let foot = white.join(" ");
    assert!(foot.contains("Press \"ENT\" to select duplicate or \"CLR\" to cancel"));
    // The signs stand in the lines of their kinds, one below the other.
    let line = |word: &str| {
        let texts = texts(&seen, WHITE);
        texts.iter().find(|(it, _)| it == word).unwrap().1[1]
    };
    let has_sign = |word: &str, colour| {
        let is_there = |one: &Seen| match &one.shape {
            Shape::Disc(at, _) => one.colour == colour && (at[1] - line(word)).abs() < 3.0,
            Shape::Area(corners) => {
                one.colour == colour && corners.iter().all(|at| (at[1] - line(word)).abs() < 9.0)
            }
            _ => false,
        };
        seen.iter().any(is_there)
    };
    assert!(has_sign("APT", PURPLE) && !has_sign("APT", ORANGE));
    assert!(has_sign("VRP", ORANGE) && !has_sign("VRP", PURPLE));
}

/// Places from the upper left corner of the window in 02177-03b#fig-5-24, as large as it is there beside the window
/// of 02177-03b#fig-5-23.
#[test]
fn the_window_of_duplicates_is_as_large_as_in_the_figure() {
    let all = Duplicates {
        ident: Ident::new("BAN").unwrap(),
        near: LatLon::new(0.0, 0.0),
        lines: [Some(farm()), Some(farm()), Some(farm()), None],
        above: 0,
        all: 3,
        selected: 0,
    };
    let way = Placed::default();
    let seen = with(PlanWindow::Duplicates { all, way });
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let of = |word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, WHITE);
        let (_, at) = texts.iter().find(|(it, _)| it == word).unwrap();
        near(at[0] - ALIKE.x, x);
        near(at[1] - ALIKE.y, y);
    };
    of(DUPLICATES, [218.0, 21.0]);
    of("BAN", [23.5, 66.0]);
    of("USR", [23.5, 138.0]);
    of("OLD FARM", [23.5, 339.0]);
    of("N", [26.0, 367.5]);
    of("W", [26.0, 390.0]);
    of("___\u{b0}", [289.5, 367.5]);
    of("cancel", [218.0, 469.5]);
    let lines = texts(&seen, WHITE).into_iter();
    let lines: Vec<_> = lines
        .filter(|(it, _)| it == "USR")
        .map(|(_, at)| at[1])
        .collect();
    near(lines[2] - lines[0], 62.6);
    let measured = [[44.0, 85.0], [108.5, 264.5], [288.0, 415.0]];
    for ([left, top, right, foot], [from, to]) in boxes(&seen).zip(measured) {
        near(left - ALIKE.x, 10.5);
        near(right - ALIKE.x, 427.0);
        near(top - ALIKE.y, from);
        near(foot - ALIKE.y, to);
    }
    assert_eq!(boxes(&seen).count(), measured.len());
}

#[test]
fn what_is_not_known_is_a_line() {
    let unknown = ["___\u{b0}", "__._", "NM"];
    let seen = white(&window(Some(farm()), Ahead::default()));
    assert_eq!(seen[5..8], unknown);
    // Letters that are the name of nothing.
    let seen = white(&window(None, Ahead::default()));
    assert_eq!(seen[4..7], unknown);
    assert_eq!(seen[7..], ["_", "__\u{b0}__.__'", "_", "___\u{b0}__.__'"]);
}

/// Both lines of a place begin and end alike, and the figures of the longitude follow its letter without a gap.
#[test]
fn the_figures_of_a_place_stand_one_below_the_other() {
    let seen = texts(&window(Some(farm()), Ahead::default()), WHITE);
    let faces = Faces::load().unwrap();
    let wide = |word: &str| faces.width(VALUE.face, VALUE.size, word).unwrap();
    let at = |word: &str| seen.iter().find(|(it, _)| it == word).unwrap().1[0];
    let [north, west] = ["N", "W"].map(at);
    // The place of the figures is their right end.
    let [lat, lon] = ["38\u{b0}15.00'", "094\u{b0}06.00'"].map(at);
    assert_eq!((north, lat), (west, lon));
    let reaches = wide("W094\u{b0}06.00'");
    assert!((lon - west - reaches).abs() < 0.1, "{west}..{lon}");
}

/// Places from the upper left corner of the window, and heights of letters, in 02177-03b#fig-5-23.
#[test]
fn the_window_is_as_large_as_in_the_figure() {
    let seen = window(Some(farm()), Ahead::default());
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let of = |colour, word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, colour);
        let (_, at) = texts.iter().find(|(it, _)| it == word).unwrap();
        near(at[0] - WINDOW.x, x);
        near(at[1] - WINDOW.y, y);
    };
    of(WHITE, TITLE, [146.0, 16.0]);
    of(WHITE, "Location", [33.5, 467.5]);
    of(LABEL, "BRG", [21.5, 497.0]);
    of(LABEL, "DIS", [21.5, 522.0]);
    of(WHITE, "N", [140.0, 511.5]);
    of(WHITE, "W", [140.0, 530.5]);
    of(WHITE, FOOT, [143.5, 571.5]);
    // At the right edge of the page, below its title.
    near(WINDOW.x, 731.0);
    near(WINDOW.y, 58.0);
    let measured = [[36.5, 123.5], [143.5, 447.5], [467.5, 546.5]];
    let mut outer: Vec<_> = boxes(&seen)
        .filter(|[left, _, right, _]| right - left > 100.0)
        .collect();
    // Skip the inner dark mini-map fill rect that sits inside the Map box.
    outer.retain(|[_, top, _, foot]| !(top - WINDOW.y > 144.0 && foot - WINDOW.y < 447.0));
    for ([left, top, right, foot], [from, to]) in outer.iter().zip(measured) {
        near(left - WINDOW.x, 15.5);
        near(right - WINDOW.x, 271.5);
        near(top - WINDOW.y, from);
        near(foot - WINDOW.y, to);
    }
    assert_eq!(outer.len(), measured.len());
    let sizes = [VALUE, NAME, UNIT, NAMED].map(|style| style.size);
    assert_eq!(sizes, [12.0, 8.5, 8.5, 9.5]);
}
