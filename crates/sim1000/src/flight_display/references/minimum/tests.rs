// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::{FlightDisplay, Settings, Window};
use sim1000_avionics::minimum_altitude::Stage;
use sim1000_avionics::speed_references::ReferencesWindow;

use super::super::DARK;
use super::*;
use crate::colours::GREEN;
use crate::seen::{Seen, areas, instrument, texts, words};

/// The window with the cursor on this field, and with this altitude.
fn told(field: Field, feet: Option<u16>) -> Vec<Seen> {
    let stage = Stage::Set;
    let display = FlightDisplay {
        settings: Settings {
            minimum: feet.map(|feet| MinimumAltitude { feet, stage }),
            ..Settings::default()
        },
        window: Some(Window::References(ReferencesWindow {
            field,
            entry: None,
            menu: None,
        })),
        ..FlightDisplay::default()
    };
    instrument(&display, 12)
}

/// The words of a colour on the line, or a little lower.
fn line(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = words(seen, colour).into_iter();
    let here = all.filter(|(_, [_, y])| (y - LINE).abs() < 4.0);
    here.map(|(word, _)| word).collect()
}

/// The tips of the arrows of a colour on the line.
fn tips(seen: &[Seen], colour: Rgba8) -> Vec<f32> {
    let all = areas(seen, colour).into_iter();
    let here = all.filter(|corners| corners[1][1] == LINE);
    here.map(|corners| corners[1][0]).collect()
}

/// [2: PFD-195] [2: PFD-196 normal] [2: PFD-259]
#[test]
fn the_line_has_its_name_the_choice_and_the_altitude() {
    let off = told(Field::Knots(0), None);
    let name = ("MINS".to_owned(), [725.5, 647.0]);
    assert!(texts(&off, LABEL).contains(&name));
    assert_eq!(line(&off, CYAN), ["Off"]);
    assert_eq!(line(&off, WHITE), ["FT"]);
    let missing = |seen: &[Seen]| {
        let all = areas(seen, WHITE).into_iter();
        all.filter(|corners| corners[0][1] == LINE + 5.5).count()
    };
    assert_eq!(missing(&off), 5);
    let on = told(Field::Knots(0), Some(1_280));
    assert_eq!(line(&on, CYAN), ["BARO", "FT", "1280"]);
    assert!(line(&on, WHITE).is_empty());
    assert_eq!(missing(&on), 0);
    // It can be turned to the other side.
    let ([green], [dark]) = (&tips(&off, GREEN)[..], &tips(&off, DARK)[..]) else {
        panic!("one arrow of each");
    };
    assert!(*green == 905.0 && *dark < 870.0, "{green} {dark}");
    let ([green], [dark]) = (&tips(&on, GREEN)[..], &tips(&on, DARK)[..]) else {
        panic!("one arrow of each");
    };
    assert!(*dark == 905.0 && *green < 860.0, "{green} {dark}");
}

/// [2: PFD-195]
#[test]
fn what_the_cursor_stands_on_is_black_on_cyan() {
    let ground = |seen: &[Seen]| {
        let all = areas(seen, CYAN);
        let [ground] = &all[..] else {
            panic!("{all:?}");
        };
        let x = ground.iter().map(|[x, _]| *x);
        [x.clone().fold(f32::MAX, f32::min), x.fold(0.0, f32::max)]
    };
    let choice = told(Field::Minimum, Some(1_280));
    assert_eq!(line(&choice, BLACK), ["BARO"]);
    assert_eq!(line(&choice, CYAN), ["FT", "1280"]);
    assert_eq!(ground(&choice)[1], 894.5);
    let figures = told(Field::MinimumFeet, Some(1_280));
    assert_eq!(line(&figures, BLACK), ["FT", "1280"]);
    assert_eq!(line(&figures, CYAN), ["BARO"]);
    assert_eq!(ground(&figures), [934.5, 1_006.5]);
}
