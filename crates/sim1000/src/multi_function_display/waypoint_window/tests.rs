// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::Bearing;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::user_points::{Comment, UserPoint};

use super::*;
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
    let at = ["N 38\u{b0}15.00'", "W094\u{b0}06.00'", FOOT];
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
    assert_eq!(seen[7..], place::UNKNOWN);
}
