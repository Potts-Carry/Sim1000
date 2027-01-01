// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::State;
use avionics_msfs::{StandIn, Way};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_cockpit::Beside;

use super::*;
use crate::journal::lost;

/// The variable that says which camera is used, and the number of one in the menus.
const MENUS: (&str, f64) = ("CAMERA STATE", 15.0);
/// What no flight has shown yet on the display to the right.
const NOT_KNOWN: &str = "main bus, essential bus, main battery, standby battery";

/// The deck beside a stand-in, by a clock of its own.
struct Flown {
    stand_in: StandIn,
    aircraft: Aircraft<Way>,
    beside: Beside<Seen>,
    now: Instant,
    /// A variable that the simulator does not have.
    without: Option<&'static str>,
}

impl Flown {
    /// A second after the start.
    fn new() -> Self {
        let stand_in = StandIn::start();
        let mut flown = Self {
            aircraft: Aircraft::behind(stand_in.way()).unwrap(),
            stand_in,
            beside: Beside::new(),
            now: Instant::now(),
            without: None,
        };
        flown.fly(50);
        flown
    }

    fn fly(&mut self, frames: usize) {
        for _ in 0..frames {
            self.stand_in.fly(0.02);
            if let Some(name) = self.without {
                self.stand_in.forget(name);
            }
            self.stand_in.send();
            self.turn();
        }
    }

    /// Goes round once as the loop of the program does.
    fn turn(&mut self) -> Simulation {
        self.now += Duration::from_millis(20);
        let heard = self.aircraft.turn_blocking(self.now).unwrap();
        let simulation = Aircraft::<Way>::simulation(&heard);
        if Aircraft::<Way>::is_gone(simulation) {
            self.beside.fall_silent();
        }
        let turn = |pacer: &mut _, events: &mut _| self.aircraft.turn(&heard, pacer, events);
        self.beside.go_on(turn).unwrap();
        simulation
    }

    /// What has no data on the left, and then on the right.
    fn missing(&self) -> (Vec<&'static str>, String) {
        let left = missing(self.beside.left().unwrap().unit.shown());
        let right = self.beside.right().unwrap();
        (left, lost(&right.unit.shown().engine))
    }
}

/// The names of what this display shows without data: a cross, or the words that the transponder has failed.
fn missing(shown: &FlightDisplay) -> Vec<&'static str> {
    let (Placed::Measured(speed) | Placed::Reckoned(speed)) = shown.over_ground.speed;
    let (com, nav) = (&shown.com_radios, &shown.navigation_radios);
    let all = [
        ("pitch", shown.attitude.pitch.valid().is_some()),
        ("bank", shown.attitude.bank.valid().is_some()),
        ("heading", shown.heading.valid().is_some()),
        ("airspeed", shown.airspeed.valid().is_some()),
        ("altitude", shown.altitude.valid().is_some()),
        ("vertical speed", shown.vertical_speed.valid().is_some()),
        (
            "true airspeed",
            shown.outside.true_airspeed.valid().is_some(),
        ),
        (
            "temperature",
            shown.outside.temperatures.outside.valid().is_some(),
        ),
        ("ground speed", speed.valid().is_some()),
        ("first COM", com.first.frequencies.is_some()),
        ("second COM", com.second.frequencies.is_some()),
        ("first NAV", nav.first.frequencies.is_some()),
        ("second NAV", nav.second.frequencies.is_some()),
        ("transponder", shown.transponder.is_some()),
    ];
    let missing = all.into_iter().filter(|(_, is_there)| !is_there);
    missing.map(|(name, _)| name).collect()
}

#[test]
fn both_displays_show_what_the_simulator_tells() {
    let flown = Flown::new();
    let left = flown.beside.left().unwrap();
    let shown = left.unit.shown();
    assert!((shown.airspeed.valid().unwrap().0 - 100.0).abs() < 0.01);
    assert!((shown.altitude.valid().unwrap().0 - 3_000.0).abs() < 40.0);
    // 45 degrees from true north, where magnetic north lies 11 degrees to the west of it.
    assert!((shown.heading.valid().unwrap().0 - 56.0).abs() < 0.1);
    assert!((shown.attitude.pitch.valid().unwrap().0 - 2.0).abs() < 0.1);
    let through_the_air = shown.outside.true_airspeed.valid().unwrap().0;
    assert!((through_the_air - 104.5).abs() < 0.3, "{through_the_air}");
}

/// The stand-in has a transponder with a code, a live bus and a battery. What they are is not known of the
/// real simulator, so these places look as they do without data, and nothing else does.
#[test]
fn what_no_flight_has_shown_yet_has_no_data() {
    let (left, right) = Flown::new().missing();
    assert_eq!(left, ["transponder"]);
    assert_eq!(right, NOT_KNOWN);
}

/// Neither zero nor the last value stays where the simulator stops telling one.
#[test]
fn a_value_that_ends_has_no_data() {
    for (variable, name) in [
        ("PLANE PITCH DEGREES", "pitch"),
        ("PLANE BANK DEGREES", "bank"),
        ("PLANE HEADING DEGREES MAGNETIC", "heading"),
        ("AIRSPEED INDICATED", "airspeed"),
        ("PRESSURE ALTITUDE", "altitude"),
        ("VERTICAL SPEED", "vertical speed"),
        ("AMBIENT TEMPERATURE", "temperature"),
        ("GPS GROUND SPEED", "ground speed"),
    ] {
        let mut flown = Flown::new();
        assert!(!flown.missing().0.contains(&name), "{name}");
        flown.without = Some(variable);
        flown.fly(250);
        let (left, right) = flown.missing();
        assert!(left.contains(&name), "{name}: {left:?}");
        assert!(!left.contains(&"first COM"), "{name}: {left:?}");
        assert_eq!(right, NOT_KNOWN, "{name}");
    }
    for (variable, name) in [
        ("GENERAL ENG RPM:1", "speed"),
        ("ENG FUEL FLOW PPH:1", "fuel flow"),
        ("ENG OIL PRESSURE:1", "oil pressure"),
        ("ENG OIL TEMPERATURE:1", "oil temperature"),
        ("ENG EXHAUST GAS TEMPERATURE:1", "exhaust"),
        ("FUEL LEFT QUANTITY", "left tank"),
        ("FUEL RIGHT QUANTITY", "right tank"),
    ] {
        let mut flown = Flown::new();
        flown.without = Some(variable);
        flown.fly(250);
        let (left, right) = flown.missing();
        assert_eq!(left, ["transponder"], "{name}");
        assert_eq!(right, format!("{name}, {NOT_KNOWN}"));
    }
}

/// When the simulator ends, and in its menus, time goes on and nothing of the flight stays on the displays. With
/// the next frame of the same flight all of it is there again.
#[test]
fn nothing_of_a_flight_stays_without_it() {
    let before = Flown::new().missing();
    for ends in [true, false] {
        let mut flown = Flown::new();
        let (menus, number) = MENUS;
        if ends {
            flown.stand_in.end();
        } else {
            assert!(flown.stand_in.set(menus, number));
        }
        for _ in 0..250 {
            if !ends {
                flown.stand_in.fly(0.02);
                flown.stand_in.send();
            }
            let simulation = flown.turn();
            assert!(Aircraft::<Way>::is_gone(simulation), "{simulation:?}");
        }
        let (left, right) = flown.missing();
        assert_eq!(left.len(), 14, "{ends}: {left:?}");
        assert!(right.starts_with("speed, fuel flow, "), "{ends}: {right}");
        assert!(right.ends_with(NOT_KNOWN), "{ends}: {right}");
        assert_eq!(right.split(", ").count(), 11, "{ends}: {right}");
        if ends {
            flown.stand_in.come_again();
        } else {
            assert!(flown.stand_in.set(menus, 2.0));
        }
        flown.fly(50);
        assert_eq!(flown.missing(), before, "{ends}");
    }
}

#[test]
fn a_unit_that_has_failed_does_not_show_its_last_value() {
    let mut flown = Flown::new();
    assert!(flown.stand_in.set("PARTIAL PANEL ATTITUDE", 1.0));
    flown.fly(5);
    let left = flown.beside.left().unwrap();
    let shown = left.unit.shown();
    assert_ne!(shown.attitude.pitch.state(), State::Valid);
    assert_ne!(shown.heading.state(), State::Valid);
    assert_eq!(shown.airspeed.state(), State::Valid);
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
    let elsewhere = Aircraft::at(([192, 0, 2, 1], 500).into());
    assert!(matches!(elsewhere, Err(FlightError::Msfs(_))));
}
