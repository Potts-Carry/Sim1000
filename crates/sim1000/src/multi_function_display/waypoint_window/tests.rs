// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::Bearing;
use sim_glass::Faces;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::user_points::{Comment, UserPoint};

use super::*;
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{Seen, right, texts};

const FOOT: &str = "Press \"ENT\" to accept";

/// The window over an empty plan, with a waypoint or none and the way there.
fn window(point: Option<UserPoint>, way: Ahead) -> Vec<Seen> {
    let list = PlanList {
        ends: [None, None],
        lines: [None; _],
        above: 0,
        all: 0,
        active: None,
        cursor: None,
        window: Some(PlanWindow::Entry {
            entry: Entry {
                letters: *b"BAN   ",
                place: 3,
            },
            is_dark: false,
            point,
            way,
        }),
        menu: None,
    };
    let display = MultiFunctionDisplay {
        plan: Some(list),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

fn farm() -> UserPoint {
    UserPoint {
        ident: Ident::new("BAN").unwrap(),
        at: LatLon::new(38.25, -94.1),
        comment: Comment::new("OLD FARM").unwrap(),
        is_temporary: false,
    }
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
    let names = [TITLE, "Ident, Facility, City", "Map", "Location"];
    let far = ["007\u{b0}", "25.6", "NM"];
    let at = ["N", "38\u{b0}15.00'", "W", "094\u{b0}06.00'", FOOT];
    assert_eq!(white(&seen), [&names[..], &far, &at].concat());
    let labels: Vec<_> = texts(&seen, LABEL).into_iter().map(|(it, _)| it).collect();
    assert_eq!(labels, ["BRG", "DIS"]);
}

#[test]
fn what_is_not_known_is_a_line() {
    let unknown = ["___\u{b0}", "__._", "NM"];
    let seen = white(&window(Some(farm()), Ahead::default()));
    assert_eq!(seen[4..7], unknown);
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
    for ([left, top, right, foot], [from, to]) in boxes(&seen).zip(measured) {
        near(left - WINDOW.x, 15.5);
        near(right - WINDOW.x, 271.5);
        near(top - WINDOW.y, from);
        near(foot - WINDOW.y, to);
    }
    assert_eq!(boxes(&seen).count(), measured.len());
    let sizes = [VALUE, NAME, UNIT, NAMED].map(|style| style.size);
    assert_eq!(sizes, [12.0, 8.5, 8.5, 9.5]);
}
