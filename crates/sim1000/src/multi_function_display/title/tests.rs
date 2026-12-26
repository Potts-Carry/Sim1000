// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Knots, Reading};
use sim1000_avionics::pages::Group;

use super::*;
use crate::seen::{is, right, texts};

type Placed = Vec<(String, [f32; 2])>;

/// The names of the fields, their figures, and the title.
fn told(shown: &MultiFunctionDisplay) -> [Placed; 3] {
    let scenes = right(shown);
    [LABEL, MAGENTA, CYAN].map(|colour| texts(&scenes[1], colour))
}

fn words(placed: &Placed) -> Vec<&str> {
    placed.iter().map(|(word, _)| word.as_str()).collect()
}

fn with(speed: Reading<Knots>, track: f64) -> MultiFunctionDisplay {
    MultiFunctionDisplay {
        data: [
            Datum::GroundSpeed(speed),
            Datum::DesiredTrack(Reading::default()),
            Datum::Track(is(track)),
            Datum::TimeEnroute,
        ],
        ..MultiFunctionDisplay::default()
    }
}

/// [2: MAP-040, MAP-045, MAP-050, MAP-054, MAP-059]
#[test]
fn four_fields_stand_from_left_to_right_with_lines_for_what_is_not_known() {
    let [names, figures, _] = told(&with(is(115.6), 359.7));
    assert_eq!(words(&names), ["GS", "DTK", "TRK", "ETE"]);
    let known = ["116", "KT", "___\u{b0}", "360\u{b0}", "__:__"];
    assert_eq!(words(&figures), known);
    // Measured, where each name begins.
    for ((name, [x, _]), left) in names.iter().zip([254.0, 382.0, 510.0, 638.0]) {
        assert!((x - left).abs() < 1.0, "{name} {x}");
    }
    let [_, figures, _] = told(&MultiFunctionDisplay::default());
    let unknown = ["___", "KT", "___\u{b0}", "___\u{b0}", "__:__"];
    assert_eq!(words(&figures), unknown);
}

#[test]
fn a_speed_without_room_has_lines() {
    let first = |speed: f64| {
        let [_, figures, _] = told(&with(is(speed), 0.0));
        figures[0].0.clone()
    };
    assert_eq!(first(0.0), "0");
    assert_eq!(first(999.4), "999");
    assert_eq!(first(999.6), "___");
    assert_eq!(first(-1.0), "___");
}

/// [2: SYS-263, MAP-038]
#[test]
fn group_and_title_stand_under_the_fields_in_the_middle() {
    let shown = MultiFunctionDisplay {
        group: Group::Nearest,
        title: "Nearest Airports",
        ..MultiFunctionDisplay::default()
    };
    let [_, _, title] = told(&shown);
    let [(text, [x, y])] = &title[..] else {
        panic!("{title:?}");
    };
    assert_eq!(text, "NRST - Nearest Airports");
    assert!((x - 512.0).abs() < 0.1 && (y - 41.0).abs() < 0.1, "{x} {y}");
    let [_, _, none] = told(&MultiFunctionDisplay::default());
    assert!(none.is_empty());
}
