// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_msfs::{StandIn, Way};
use sim1000_cockpit::Beside;

use super::*;

/// The deck beside a stand-in, a second after the start.
struct Flown {
    stand_in: StandIn,
    aircraft: Aircraft<Way>,
    beside: Beside<Seen>,
}

impl Flown {
    fn with(change: impl FnOnce(&mut StandIn)) -> Self {
        let mut stand_in = StandIn::start();
        change(&mut stand_in);
        let aircraft = Aircraft::behind(stand_in.way(), false).unwrap();
        let mut flown = Self {
            stand_in,
            aircraft,
            beside: Beside::new(),
        };
        flown.fly(50);
        flown
    }

    fn fly(&mut self, frames: usize) {
        for _ in 0..frames {
            self.stand_in.fly(0.02);
            self.stand_in.send();
            let heard = self.aircraft.turn_blocking(Instant::now()).unwrap();
            for hand in Aircraft::<Way>::hands(&heard) {
                self.beside.take(hand);
            }
            let turn = |pacer: &mut _, events: &mut _| self.aircraft.turn(&heard, pacer, events);
            self.beside.go_on(turn).unwrap();
        }
    }
}

#[test]
fn both_displays_show_what_the_simulator_tells() {
    let flown = Flown::with(|_| {});
    let left = flown.beside.left().unwrap();
    let shown = left.unit.shown();
    assert!((shown.airspeed.valid().unwrap().0 - 100.0).abs() < 0.01);
    assert!((shown.altitude.valid().unwrap().0 - 3_000.0).abs() < 40.0);
    // 45 degrees from true north, where magnetic north lies 11 degrees to the west of it.
    assert!((shown.heading.valid().unwrap().0 - 56.0).abs() < 0.1);
    assert!((shown.attitude.pitch.valid().unwrap().0 - 2.0).abs() < 0.1);
    let through_the_air = shown.true_airspeed.valid().unwrap().0;
    assert!((through_the_air - 104.5).abs() < 0.3, "{through_the_air}");
    let right = flown.beside.right().unwrap();
    let engine = &right.unit.shown().engine;
    assert!(engine.speed.at.is_some());
    assert!(engine.fuel.iter().all(|tank| tank.at.is_some()));
}

/// The stand-in has a transponder with a code, a live bus and a battery. What they are is not known of the
/// real simulator, so nothing of them is shown.
#[test]
fn what_no_flight_has_shown_yet_has_no_data() {
    let flown = Flown::with(|_| {});
    let left = flown.beside.left().unwrap();
    assert!(left.unit.shown().transponder.is_none());
    let right = flown.beside.right().unwrap();
    let engine = &right.unit.shown().engine;
    assert_eq!(engine.volts, [None; 2]);
    assert_eq!(engine.amperes, [None; 2]);
}

#[test]
fn a_reading_that_ends_is_not_shown_any_more() {
    let flown = Flown::with(|stand_in| assert!(stand_in.set("PARTIAL PANEL ATTITUDE", 1.0)));
    let left = flown.beside.left().unwrap();
    let shown = left.unit.shown();
    assert!(shown.attitude.pitch.valid().is_none());
    assert!(shown.heading.valid().is_none());
    assert!(shown.airspeed.valid().is_some());
}

/// In the menus nobody is in the aircraft, and a silence is not wanted by anybody.
#[test]
fn only_a_pause_is_one() {
    for simulation in [
        Simulation::Flies,
        Simulation::NoFlight,
        Simulation::StandsStill,
        Simulation::Silent,
    ] {
        assert!(!Aircraft::<Way>::is_paused(simulation), "{simulation:?}");
    }
    assert!(Aircraft::<Way>::is_paused(Simulation::Paused));
}

/// No other computer is called.
#[test]
fn a_simulator_elsewhere_is_refused() {
    let elsewhere = Aircraft::at(([192, 0, 2, 1], 500).into(), false);
    assert!(matches!(elsewhere, Err(FlightError::Msfs(_))));
}

/// What is selected: the heading and the altitude.
fn selected(flown: &Flown) -> (u16, Option<i32>) {
    let left = flown.beside.left().unwrap();
    let shown = left.unit.shown();
    (shown.selected_heading, shown.selected_altitude.feet)
}

#[test]
fn a_knob_in_its_cockpit_selects_the_finished_value() {
    let mut flown = Flown::with(|_| {});
    let below = (-200_i32).cast_unsigned();
    for (name, value, expected) in [
        (HEADING, 271, (271, None)),
        (ALTITUDE, 5_500, (271, Some(5_500))),
        (HEADING, 0, (360, Some(5_500))),
        (ALTITUDE, below, (360, Some(-200))),
        // No heading, and one that would be 1 if its number were cut off.
        (HEADING, 400, (360, Some(-200))),
        (HEADING, 65_537, (360, Some(-200))),
        ("AP_MASTER", 1, (360, Some(-200))),
    ] {
        flown.stand_in.press(name, value);
        flown.fly(2);
        assert_eq!(selected(&flown), expected, "{name} {value}");
    }
    assert_eq!(flown.stand_in.events(), [], "nothing is sent by it");
}
