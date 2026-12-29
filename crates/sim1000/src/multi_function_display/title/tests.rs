// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Knots, Reading};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::pages::Group;

use super::*;
use crate::seen::{is, right, texts};

type Words = Vec<(String, [f32; 2])>;

/// The names of the fields, their figures, and the title.
fn told(shown: &MultiFunctionDisplay) -> [Words; 3] {
    let scenes = right(shown);
    [LABEL, MAGENTA, CYAN].map(|colour| texts(&scenes[1], colour))
}

fn words(placed: &Words) -> Vec<&str> {
    placed.iter().map(|(word, _)| word.as_str()).collect()
}

fn data(speed: Reading<Knots>, track: f64) -> [Datum; 4] {
    [
        Datum::GroundSpeed(speed),
        Datum::DesiredTrack(None),
        Datum::Track(is(track)),
        Datum::TimeEnroute(None),
    ]
}

fn with(speed: Reading<Knots>, track: f64) -> MultiFunctionDisplay {
    MultiFunctionDisplay {
        data: Placed::Measured(data(speed, track)),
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

/// As in 02177-03b#fig-5-5. The largest unit has two figures.
///
/// [2: MAP-045, MAP-050]
#[test]
fn course_and_time_of_the_leg_stand_in_their_fields() {
    let figures = |course: u16, seconds: u64| {
        let mut data = data(is(260.0), 288.0);
        data[1] = Datum::DesiredTrack(Some(course));
        data[3] = Datum::TimeEnroute(Some(Duration::from_secs(seconds)));
        let shown = MultiFunctionDisplay {
            data: Placed::Measured(data),
            ..MultiFunctionDisplay::default()
        };
        let [_, figures, _] = told(&shown);
        words(&figures).join(" ")
    };
    assert_eq!(figures(288, 98), "260 KT 288\u{b0} 288\u{b0} 01:38");
    for (seconds, time) in [
        (0, "00:00"),
        (3_599, "59:59"),
        (3_600, "01+00"),
        (3_779, "01+02"),
        (359_999, "99+59"),
    ] {
        let all = figures(5, seconds);
        assert!(
            all.ends_with(&format!("005\u{b0} 288\u{b0} {time}")),
            "{all}"
        );
    }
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
