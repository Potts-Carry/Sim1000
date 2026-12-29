// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::{FlightDisplay, Settings, Window};
use sim1000_avionics::minimum_altitude::MinimumAltitude;
use sim1000_avionics::speed_references::ReferencesWindow;
use sim1000_avionics::temperature_compensation::DestinationAir;

use super::super::DARK;
use super::*;
use crate::colours::GREEN;
use crate::seen::{Seen, areas, instrument, texts, words};

/// The window with the cursor on this field, and with this altitude.
fn told(field: Field, feet: Option<u16>) -> Vec<Seen> {
    let minimum = feet.map(|feet| MinimumAltitude {
        feet,
        ..MinimumAltitude::default()
    });
    window(field, minimum)
}

/// The window with the cursor on this field, and with this minimum altitude.
fn window(field: Field, minimum: Option<MinimumAltitude>) -> Vec<Seen> {
    instrument(&display(field, minimum), 12)
}

fn display(field: Field, minimum: Option<MinimumAltitude>) -> FlightDisplay {
    FlightDisplay {
        settings: Settings {
            minimum,
            ..Settings::default()
        },
        window: Some(Window::References(ReferencesWindow {
            field,
            entry: None,
            menu: None,
        })),
        ..FlightDisplay::default()
    }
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
    // It can be turned to where there is another choice: from the first one to the right only.
    let ([green], [dark]) = (&tips(&off, GREEN)[..], &tips(&off, DARK)[..]) else {
        panic!("one arrow of each");
    };
    assert!(*green == 905.0 && *dark < 870.0, "{green} {dark}");
    let ([left, right], []) = (&tips(&on, GREEN)[..], &tips(&on, DARK)[..]) else {
        panic!("two arrows to turn to");
    };
    assert!(*right == 905.0 && *left < 860.0, "{left} {right}");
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

/// 1200 feet in this air, of which 1295 are made if it is known.
fn compensated(field: Field, celsius: Option<i8>, has_airport: bool) -> Vec<Seen> {
    window(field, Some(in_air(celsius, has_airport)))
}

fn in_air(celsius: Option<i8>, has_airport: bool) -> MinimumAltitude {
    let air = has_airport.then(|| DestinationAir {
        airport: Ident::new("KLSE").unwrap(),
        elevation_ft: Some(655.4),
        celsius,
    });
    let feet = celsius.map(|_| 1_295);
    MinimumAltitude {
        feet: 1_200,
        compensated: Some(Compensated { air, feet }),
        ..MinimumAltitude::default()
    }
}

#[test]
fn the_temperature_has_the_unit_of_the_setup() {
    let mut shown = display(Field::Minimum, Some(in_air(Some(-29), true)));
    shown.units.temperature = TemperatureUnit::Fahrenheit;
    let seen = below(&instrument(&shown, 12), CYAN);
    assert_eq!(seen, ["F", "-20°"]);
}

/// The words of a colour on the second line, or a little lower.
fn below(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = words(seen, colour).into_iter();
    let here = all.filter(|(_, [_, y])| (y - SECOND).abs() < 4.0);
    here.map(|(word, _)| word).collect()
}

/// [2: PFD-195, PFD-197]
#[test]
fn the_second_line_has_the_temperature_and_what_it_makes_of_the_altitude() {
    let seen = compensated(Field::MinimumFeet, Some(-29), true);
    assert_eq!(line(&seen, CYAN), ["TEMP COMP"]);
    assert_eq!(line(&seen, BLACK), ["FT", "1200"]);
    // Nothing stands to the right of this choice.
    assert_eq!(tips(&seen, DARK), [905.0]);
    assert_eq!(tips(&seen, GREEN).len(), 1);
    assert_eq!(below(&seen, LABEL), ["Temp At"]);
    assert_eq!(below(&seen, CYAN), ["C", "-29°"]);
    assert_eq!(below(&seen, WHITE), ["KLSE", "FT", "1295"]);
    let seen = compensated(Field::MinimumCelsius, Some(-29), true);
    assert_eq!(below(&seen, BLACK), ["C", "-29°"]);
    assert!(below(&seen, CYAN).is_empty());
}

/// [2: PFD-265]
#[test]
fn what_is_missing_has_lines() {
    let lines = |seen: &[Seen], colour: Rgba8| {
        let all = areas(seen, colour).into_iter();
        all.filter(|corners| corners[0][1] == SECOND + 5.5).count()
    };
    let flakes = |seen: &[Seen]| crate::seen::lines(seen, WHITE, TWIG_WIDTH).len();
    let known = compensated(Field::Minimum, Some(-29), true);
    assert_eq!((lines(&known, WHITE), lines(&known, CYAN)), (0, 0));
    // No temperature yet, and no snowflake of six arms with two twigs each.
    let seen = compensated(Field::Minimum, None, true);
    assert_eq!(flakes(&known) - flakes(&seen), 18);
    assert_eq!((lines(&seen, WHITE), lines(&seen, CYAN)), (5, 3));
    assert_eq!(below(&seen, WHITE), ["KLSE", "FT"]);
    assert_eq!(below(&seen, CYAN), ["C"]);
    // Neither that nor an airport.
    let seen = compensated(Field::Minimum, None, false);
    assert_eq!((lines(&seen, WHITE), lines(&seen, CYAN)), (9, 3));
    assert_eq!(below(&seen, WHITE), ["FT"]);
}

/// What it is made of lies between the words of the line and those of the next one.
#[test]
fn nothing_of_the_second_line_lies_over_another_part() {
    let flight_id = FIELD.y + 192.0;
    const { assert!(MADE_END < FLAKE - ARM) };
    const { assert!(FLAKE + ARM < FIELD.x + FIELD.w - EDGE_WIDTH) };
    assert!(SECOND + ARM < flight_id && LINE + ARM < SECOND - ARM);
}
