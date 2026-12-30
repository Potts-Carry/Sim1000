// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How light the displays are, set on one of them.

use super::altitude_without_pfd::{BOTH, DARK, NEITHER, hand, step};
use super::*;
use crate::backlight_menu::{BacklightMenu, Field};
use crate::flight_display::Window;
use crate::setup::{Intensity, Lit, Setup};

const LEFT: Display = Display::Flight;
const RIGHT: Display = Display::MultiFunction;
/// Has the crew dim this screen, and takes it down by thirty percent.
const SCREEN_BY_HAND: [Act; 4] = [Act::Menu, Act::SmallFms(1), Act::Enter, Act::LargeFms(-3)];

impl Flight {
    /// The menu on this display, if that shows it.
    fn light_menu(&self, on: Display) -> Option<BacklightMenu> {
        match self.deck.screen(on)? {
            Screen::Flight(running) => match running.unit.shown().window? {
                Window::Backlight(menu) => Some(menu),
                _ => None,
            },
            Screen::Start(_) | Screen::Pages(_) => None,
        }
    }

    /// How light the screens are, from the left, in percent. None: that one is dark.
    fn lights(&self) -> [Option<f32>; 2] {
        Display::ALL.map(|which| {
            let intensity = match self.deck.screen(which)? {
                Screen::Flight(running) => running.unit.shown().settings.intensity,
                Screen::Start(running) => running.unit.intensity,
                Screen::Pages(running) => running.unit.shown().intensity,
            };
            Some((intensity.light() * 100.0).round())
        })
    }
}

fn level() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.step();
    flight
}

/// [2: SYS-374, SYS-074, SYS-463]
#[test]
fn the_key_of_the_flight_display_opens_the_menu_and_that_of_the_other_one_does_not() {
    let mut flight = level();
    assert_eq!(flight.lights(), [Some(100.0); 2]);
    flight.work_on(RIGHT, &SCREEN_BY_HAND);
    assert_eq!(Display::ALL.map(|on| flight.light_menu(on)), [None, None]);
    assert_eq!(flight.deck.setup().backlights, Setup::default().backlights);
    flight.work(&[Act::Menu]);
    let [first, second] = flight.light_menu(LEFT).unwrap().lines;
    assert_eq!((first.display, second.display), (LEFT, RIGHT));
    assert_eq!(
        (first.highlight, second.highlight),
        (Some(Field::Choice), None)
    );
    assert_eq!(flight.lights(), [Some(100.0); 2]);
}

/// [2: SYS-376, SYS-378, SYS-461, SYS-462]
#[test]
fn each_screen_is_as_light_as_it_is_set_with_the_same_step() {
    let mut flight = level();
    flight.work(&SCREEN_BY_HAND);
    assert_eq!(flight.lights(), [Some(70.0), Some(100.0)]);
    let to_the_other = [
        Act::Enter,
        Act::LargeFms(2),
        Act::SmallFms(1),
        Act::Enter,
        Act::LargeFms(-6),
    ];
    flight.work(&to_the_other);
    assert_eq!(flight.lights(), [Some(70.0), Some(40.0)]);
    for key in [Act::Clear, Act::Menu] {
        assert!(flight.light_menu(LEFT).is_some());
        flight.work(&[key]);
        assert_eq!(flight.light_menu(LEFT), None);
        assert_eq!(flight.lights(), [Some(70.0), Some(40.0)]);
        flight.work(&[Act::Menu]);
    }
}

/// [2: SYS-464]
#[test]
fn there_is_one_window_at_a_time() {
    // The references, the nearest airports and the messages.
    let keys = [10, 11, 12].map(Act::Softkey);
    let others = [Act::FlightPlan, Act::DirectTo, Act::Procedures];
    for opens in keys.into_iter().chain(others) {
        let mut flight = level();
        flight.work(&SCREEN_BY_HAND);
        flight.work(&[opens]);
        let shown = flight.deck.flight_display().unwrap().unit.shown();
        assert!(shown.window.is_some(), "{opens:?}");
        assert_eq!(flight.light_menu(LEFT), None, "{opens:?}");
        // The knob and the key are those of the other window now, and the menu does not wait behind it.
        flight.work(&[Act::SmallFms(-1), Act::LargeFms(-1)]);
        assert_eq!(flight.lights(), [Some(70.0), Some(100.0)], "{opens:?}");
        flight.work(&[Act::Menu]);
        assert_eq!(flight.light_menu(LEFT), None, "{opens:?}");
        flight.work(&[Act::Clear]);
        flight.work(&[opens]);
        assert_eq!(flight.light_menu(LEFT), None, "{opens:?}");
    }
}

/// [2: SYS-074]
#[test]
fn in_reversion_the_display_that_is_left_has_the_menu() {
    let mut flight = level();
    step(&mut flight, Some(3_000.0), DARK, &[]);
    let by_hand = SCREEN_BY_HAND.map(|act| hand(RIGHT, act));
    // The menu begins with the line of the flight display.
    step(&mut flight, Some(3_000.0), DARK, &by_hand);
    assert_eq!(flight.lights(), [None, Some(100.0)]);
    let own = [
        Act::Enter,
        Act::LargeFms(2),
        Act::SmallFms(1),
        Act::Enter,
        Act::LargeFms(-5),
    ];
    step(
        &mut flight,
        Some(3_000.0),
        DARK,
        &own.map(|act| hand(RIGHT, act)),
    );
    assert!(flight.light_menu(RIGHT).is_some());
    assert_eq!(flight.lights(), [None, Some(50.0)]);
    // Its pages are as light, and the display that comes back is as it was set meanwhile.
    step(&mut flight, Some(3_000.0), BOTH, &[]);
    assert_eq!(flight.lights(), [Some(70.0), Some(50.0)]);
    assert_eq!(Display::ALL.map(|on| flight.light_menu(on)), [None, None]);
}

/// [2: PFD-210] [2: SYS-464]
#[test]
fn at_an_unusual_attitude_it_goes_and_cannot_be_opened() {
    let mut flight = level();
    flight.work(&[Act::Menu]);
    flight.says.pitch_deg = Some(40.0);
    flight.step();
    assert_eq!(flight.light_menu(LEFT), None);
    flight.work(&[Act::Menu]);
    flight.says.pitch_deg = Some(0.0);
    flight.step();
    assert_eq!(flight.light_menu(LEFT), None);
    flight.work(&[Act::Menu]);
    assert!(flight.light_menu(LEFT).is_some());
}

/// [2: SYS-465]
#[test]
fn what_is_set_outlives_the_power_and_a_new_flight() {
    let mut flight = level();
    flight.work(&SCREEN_BY_HAND);
    step(&mut flight, Some(3_000.0), NEITHER, &[]);
    assert_eq!(flight.lights(), [None, None]);
    step(&mut flight, Some(3_000.0), BOTH, &[]);
    assert_eq!(flight.lights(), [Some(70.0), Some(100.0)]);
    // The menu is that of the display, and went with its power.
    assert_eq!(flight.light_menu(LEFT), None);
    flight.deck.new_flight();
    // What a host hands over says nothing of the light.
    flight.deck.take_setup(Setup::default());
    flight.step();
    assert_eq!(flight.lights(), [Some(70.0), Some(100.0)]);
    let set = &flight.deck.setup().backlights;
    assert_eq!(set.intensity(RIGHT, Lit::Screen), Intensity::FULL);
}

/// [2: SYS-377] [2: SYS-461]
#[test]
fn a_screen_goes_by_the_dimmer_until_the_crew_dims_it() {
    let mut flight = level();
    let dimmed = |flight: &mut Flight, to| {
        flight.dimmer = to;
        flight.step();
        flight.lights()
    };
    assert_eq!(dimmed(&mut flight, Some(0.4)), [Some(40.0); 2]);
    assert_eq!(dimmed(&mut flight, Some(0.55)), [Some(55.0); 2]);
    // By hand it begins with the light that it has.
    flight.work(&SCREEN_BY_HAND);
    let [line, _] = flight.light_menu(LEFT).unwrap().lines;
    assert_eq!(line.intensity.light(), 0.25);
    assert_eq!(flight.lights(), [Some(25.0), Some(55.0)]);
    assert_eq!(dimmed(&mut flight, Some(0.8)), [Some(25.0), Some(80.0)]);
    assert_eq!(dimmed(&mut flight, None), [Some(25.0), Some(100.0)]);
    flight.dimmer = Some(0.7);
    flight.work(&[Act::Enter, Act::SmallFms(-1)]);
    assert_eq!(flight.lights(), [Some(70.0); 2]);
    let [line, _] = flight.light_menu(LEFT).unwrap().lines;
    assert_eq!(line.intensity.light(), 0.7);
}
