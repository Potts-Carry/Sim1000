// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::time::Duration;

use sim1000_avionics::flight_display::{Clocks, Window};
use sim1000_avionics::setup::TimeFormat;
use sim1000_avionics::speed_references::{Field, ReferencesWindow};

use super::*;
use crate::seen::{areas, instrument, texts};

const SCENE: usize = 14;

fn written(display: &FlightDisplay) -> Vec<(String, [f32; 2])> {
    texts(&instrument(display, SCENE), WHITE)
}

fn at(seconds: Option<u64>) -> FlightDisplay {
    FlightDisplay {
        clocks: Clocks {
            time_of_day: seconds.map(Duration::from_secs),
            ..Clocks::default()
        },
        ..FlightDisplay::default()
    }
}

/// [2: SYS-336 normal] [2: PFD-261]
#[test]
fn the_time_has_two_figures_for_each_part_and_lines_while_it_is_not_known() {
    for (seconds, time) in [
        (Some(0), "00:00:00"),
        (Some(71_274), "19:47:54"),
        (Some(86_399), "23:59:59"),
    ] {
        let name = ("UTC".to_owned(), [902.5, 727.0]);
        let time = (time.to_owned(), [1_018.7, 726.2]);
        assert_eq!(written(&at(seconds)), [name, time]);
    }
    let seen = instrument(&at(None), SCENE);
    let words: Vec<_> = texts(&seen, WHITE)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    assert_eq!(words, ["UTC", ":", ":"]);
    let lines = areas(&seen, WHITE);
    assert_eq!(lines.len(), 6);
    // They stand side by side behind the name.
    let mut lefts: Vec<_> = lines.iter().map(|corners| corners[0][0]).collect();
    lefts.sort_by(f32::total_cmp);
    assert!(
        lefts.windows(2).all(|two| two[1] - two[0] >= 11.0),
        "{lefts:?}"
    );
    assert!(lefts[0] > 930.0 && lefts[5] == 1_008.7, "{lefts:?}");
}

/// Local time says so, and in two halves of the day which of them it is.
#[test]
fn local_time_has_its_own_name() {
    let words = |format, seconds| {
        let mut display = at(Some(seconds));
        display.clocks.format = format;
        let words = written(&display).into_iter().map(|(word, _)| word);
        words.collect::<Vec<_>>().join(" ")
    };
    let whole = TimeFormat::LocalTwentyFour;
    assert_eq!(words(whole, 71_274), "LCL 19:47:54");
    let halves = TimeFormat::LocalTwelve;
    assert_eq!(words(halves, 71_274), "LCL 07:47:54 PM");
    assert_eq!(words(halves, 59), "LCL 12:00:59 AM");
}

/// [2: PFD-261]
#[test]
fn it_stays_below_an_open_window() {
    let window = ReferencesWindow {
        field: Field::Knots(0),
        entry: None,
        menu: None,
    };
    let display = FlightDisplay {
        window: Some(Window::References(window)),
        ..at(Some(1))
    };
    assert_eq!(written(&display).len(), 2);
}

/// [2: PFD-219]
#[test]
fn it_goes_at_an_unusual_attitude() {
    let display = FlightDisplay {
        is_unusual: true,
        ..at(Some(1))
    };
    assert!(written(&display).is_empty());
}
