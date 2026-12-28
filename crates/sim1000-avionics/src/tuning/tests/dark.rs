// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The radios while one of the displays has no power.

use super::*;

/// What a display shows of each radio: those to talk with from the top, and those to navigate by.
fn shown(flight: &Flight, on: Display) -> [Option<Frequencies>; 4] {
    let (com, nav) = match on {
        LEFT => {
            let shown = flight.deck.flight_display().unwrap().unit.shown();
            (shown.com_radios, shown.navigation_radios)
        }
        RIGHT => {
            let unit = flight.deck.multi_function_display().unwrap().unit;
            (unit.shown().com_radios, unit.shown().navigation_radios)
        }
    };
    [
        com.first.frequencies,
        com.second.frequencies,
        nav.first.frequencies,
        nav.second.frequencies,
    ]
}

/// The display that is dark takes the radios of its number along. They come back with it.
///
/// [2: SYS-077 failure] [2: SYS-080 failure]
#[test]
fn the_radios_of_a_dark_display_are_crossed_out_on_the_other_one() {
    for (volts, bright, lost) in [([0.0, 28.0], RIGHT, 0), ([28.0, 0.0], LEFT, 1)] {
        let mut flight = Flight::new();
        assert!(shown(&flight, bright).iter().all(Option::is_some));
        flight.volts = volts;
        flight.work(bright, &[]);
        let is_there = shown(&flight, bright).map(|radio| radio.is_some());
        let expected = [0, 1, 0, 1].map(|its| its != lost);
        assert_eq!(is_there, expected, "{bright:?}");
        flight.volts = [28.0; 2];
        flight.work(bright, &[]);
        assert!(shown(&flight, bright).iter().all(Option::is_some));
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
