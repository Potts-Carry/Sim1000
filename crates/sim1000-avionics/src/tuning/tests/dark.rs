// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The radios while one of the displays has failed and the other one is in reversion.

use super::*;

/// What a display shows of each radio: those to talk with from the top, and those to navigate by.
fn shown(flight: &Flight, on: Display) -> [Option<Frequencies>; 4] {
    let (com, nav) = match flight.deck.screen(on).unwrap() {
        Screen::Flight(running) => {
            let shown = running.unit.shown();
            (shown.com_radios, shown.navigation_radios)
        }
        Screen::Start(_) => panic!("the page of the start is open"),
        Screen::Pages(running) => {
            let shown = running.unit.shown();
            (shown.com_radios, shown.navigation_radios)
        }
    };
    [
        com.first.frequencies,
        com.second.frequencies,
        nav.first.frequencies,
        nav.second.frequencies,
    ]
}

/// The display that has failed takes the radios of its number along, by whatever it fails. They come back with it.
///
/// [2: SYS-077 failure] [2: SYS-080 failure]
#[test]
fn the_radios_of_a_failed_display_are_crossed_out_on_the_other_one() {
    for (fails, bright) in [(0, RIGHT), (1, LEFT)] {
        for has_power in [false, true] {
            let mut flight = Flight::new();
            assert!(shown(&flight, bright).iter().all(Option::is_some));
            if has_power {
                flight.pictures[fails] = Picture::Dark;
            } else {
                flight.volts[fails] = 0.0;
            }
            flight.work(bright, &[]);
            let is_there = shown(&flight, bright).map(|radio| radio.is_some());
            let expected = [0, 1, 0, 1].map(|its| its != fails);
            assert_eq!(is_there, expected, "{bright:?} {has_power}");
            flight.pictures = [Picture::Shown; 2];
            flight.volts = [28.0; 2];
            flight.work(bright, &[]);
            assert!(shown(&flight, bright).iter().all(Option::is_some));
        }
    }
}

/// Nothing has failed when the crew presses the button, so both displays have every radio.
#[test]
fn the_button_costs_no_radio() {
    let mut flight = Flight::new();
    flight.step(&[deck::Hand {
        on: LEFT,
        act: Act::DisplayBackup,
    }]);
    for on in [LEFT, RIGHT] {
        assert!(flight.deck.is_in_reversion(on));
        assert!(shown(&flight, on).iter().all(Option::is_some), "{on:?}");
    }
}

/// The other display tunes the radio that it still reaches, and asks nothing of the one that is lost, also not
/// for the emergency channel.
///
/// [2: SYS-073 failure] [2: SYS-077 failure]
#[test]
fn the_bright_display_tunes_the_radio_that_is_left() {
    let up = Hand::Large(Kind::Com, 1);
    for (volts, dark, bright, left) in [
        ([0.0, 28.0], LEFT, RIGHT, Which::Second),
        ([28.0, 0.0], RIGHT, LEFT, Which::First),
    ] {
        let mut flight = Flight::new();
        if left == Which::First {
            flight.work(bright, &[Hand::Push(Kind::Com)]);
        }
        flight.volts = volts;
        assert_eq!(flight.work(dark, &[up]), []);
        // The box is on the one that is lost.
        assert_eq!(flight.work(bright, &[up, Hand::Press(Kind::Com)]), []);
        assert_eq!(flight.wait(Duration::from_secs(3)), []);
        flight.work(bright, &[Hand::Release(Kind::Com)]);
        let asked = flight.work(bright, &[Hand::Push(Kind::Com), up]);
        let numbers: Vec<_> = asked.iter().map(|(_, number, _)| *number).collect();
        let number = if left == Which::First { 1 } else { 2 };
        assert_eq!(numbers, [number], "{bright:?}");
    }
}
