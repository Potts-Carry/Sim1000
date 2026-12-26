// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::rc::Rc;

use avionics_base::readings::{Quantity, Range, Reading};
use glam::DQuat;
use sim_avionics_bay::{AirData, Attitude};
use sim_glass::UnitFrame;
use sim1000_aircraft as aircraft;

use super::*;
use crate::sensed::tests::{AIR, LIES, fly as step_at, fly_with_engine};
use crate::set::tests::fly;

#[derive(Debug, thiserror::Error)]
#[error("broken")]
struct Broken;

/// Stands in for the graphics card, and fills its pictures with `ink`.
struct Stand {
    ink: u8,
    taken: u32,
}

impl Camera for Stand {
    type Error = Broken;

    fn picture(&mut self, _: &UnitFrame, [across, down]: [u32; 2]) -> Result<Vec<u8>, Broken> {
        self.taken += 1;
        Ok(vec![self.ink; (across * down * 4) as usize])
    }
}

/// The two screens, another size each.
fn places() -> Vec<ScreenPlace> {
    [
        (MULTI_FUNCTION, [3, 2]),
        (FLIGHT, [2, 1]),
        ("another", [1, 1]),
    ]
    .map(|(name, size_px)| ScreenPlace {
        name: name.to_owned(),
        size_px,
    })
    .to_vec()
}

/// A panel with its cameras.
struct Bench {
    screens: Screens<Broken>,
    cameras: [Stand; 2],
}

impl Bench {
    fn new() -> Self {
        Self {
            screens: Screens::new().unwrap(),
            cameras: [1, 2].map(|ink| Stand { ink, taken: 0 }),
        }
    }

    fn show(&mut self, set: Option<&Set>, places: &[ScreenPlace]) {
        let cameras = self.cameras.each_mut();
        self.screens.show(set, places, Duration::ZERO, cameras);
    }

    /// How many pictures each display got from showing `set`.
    fn drawn(&mut self, set: &Set) -> [u32; 2] {
        let before = self.cameras.each_ref().map(|camera| camera.taken);
        self.show(Some(set), &places());
        let after = self.cameras.each_ref().map(|camera| camera.taken);
        [after[0] - before[0], after[1] - before[1]]
    }

    /// The steps behind each picture, from the flight display on.
    fn steps(&self) -> Vec<u64> {
        let screens = self.screens.cockpit_screens();
        screens.iter().map(|screen| screen.steps).collect()
    }

    fn names(&self) -> Vec<&str> {
        let screens = self.screens.cockpit_screens();
        screens.iter().map(|screen| screen.name).collect()
    }
}

fn flown() -> Set {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 3);
    set
}

#[test]
fn the_screens_have_the_names_that_the_aircraft_gives_them() {
    assert_eq!(FLIGHT, aircraft::FLIGHT_DISPLAY.name);
    assert_eq!(MULTI_FUNCTION, aircraft::MULTI_FUNCTION_DISPLAY.name);
}

#[test]
fn each_display_is_on_its_own_screen_in_the_size_of_that() {
    let mut bench = Bench::new();
    bench.show(Some(&flown()), &places());
    let screens = bench.screens.cockpit_screens();
    let seen: Vec<_> = screens
        .iter()
        .map(|screen| {
            let ScreenPicture::Srgb { size_px, rgba, .. } = screen.picture else {
                panic!("{} is dark", screen.name);
            };
            (screen.name, screen.steps, size_px, rgba)
        })
        .collect();
    let wanted = [
        (FLIGHT, 3, [2, 1], &[1; 8][..]),
        (MULTI_FUNCTION, 3, [3, 2], &[2; 24][..]),
    ];
    assert_eq!(seen, wanted);
}

/// Steps `set` for the `nth` time, so that the flight display has something new when `pitch` is, and the
/// other one when `engine` is. Nothing that takes time to settle changes.
fn change(set: &mut Set, nth: u32, [pitch, engine]: [u32; 2]) {
    let lies = Attitude {
        body_to_level: DQuat::from_rotation_y(f64::from(pitch).to_radians()),
        specific_force_m_s2: None,
        ..LIES
    };
    let rpm = 1_000.0 + 100.0 * f64::from(engine);
    fly_with_engine(set, u64::from(nth) * 20, (lies, AIR), rpm);
}

#[test]
fn displays_that_both_change_are_drawn_in_turn_and_one_in_a_frame() {
    let (mut set, mut bench) = (Set::switched_on(Rc::default()), Bench::new());
    change(&mut set, 1, [1, 1]);
    assert_eq!(bench.drawn(&set), [1, 1], "a dark screen does not wait");
    let mut turns = Vec::new();
    for nth in 2..8 {
        change(&mut set, nth, [nth, nth]);
        turns.push(bench.drawn(&set));
        // The one that waits is a step behind, and says so.
        let steps = [nth, nth - 1].map(u64::from);
        let steps = if nth % 2 == 0 {
            steps
        } else {
            [steps[1], steps[0]]
        };
        assert_eq!(bench.steps(), steps);
    }
    assert_eq!(turns, [[1, 0], [0, 1], [1, 0], [0, 1], [1, 0], [0, 1]]);
    // Without another step, the next frame of the simulator draws the one that waited, and then none.
    assert_eq!(bench.drawn(&set), [1, 0]);
    assert_eq!(bench.steps(), [7, 7]);
    assert_eq!(bench.drawn(&set), [0, 0]);
}

#[test]
fn a_display_that_changes_alone_is_drawn_at_once_and_the_other_one_comes_next() {
    let (mut set, mut bench) = (Set::switched_on(Rc::default()), Bench::new());
    change(&mut set, 1, [1, 1]);
    bench.drawn(&set);
    // The flight display changes with every step, and the other one now and then.
    let mut turns = Vec::new();
    for (nth, engine) in (2..).zip([1, 1, 2, 2, 3, 3]) {
        change(&mut set, nth, [nth, engine]);
        turns.push(bench.drawn(&set));
    }
    assert_eq!(turns, [[1, 0], [1, 0], [0, 1], [1, 0], [0, 1], [1, 0]]);
    // And the other way round.
    turns.clear();
    for (nth, pitch) in (8..).zip([7, 7, 8, 8]) {
        change(&mut set, nth, [pitch, nth]);
        turns.push(bench.drawn(&set));
    }
    assert_eq!(turns, [[0, 1], [0, 1], [1, 0], [0, 1]]);
}

/// As when no camera of the simulator has seen the cockpit for a while.
#[test]
fn displays_that_were_not_drawn_for_a_while_do_not_wait() {
    let (mut set, mut bench) = (Set::switched_on(Rc::default()), Bench::new());
    change(&mut set, 1, [1, 1]);
    bench.drawn(&set);
    for (steps, drawn) in [(9, [1, 0]), (10, [1, 1])] {
        let from = bench.steps()[0];
        for nth in (from + 1)..=(from + steps) {
            let nth = u32::try_from(nth).unwrap();
            change(&mut set, nth, [nth, nth]);
        }
        assert_eq!(bench.drawn(&set), drawn, "{steps} steps later");
        bench.drawn(&set);
    }
}

#[test]
fn a_picture_that_waits_does_not_pass_for_one_to_fly_by() {
    let (mut set, mut bench) = (Set::switched_on(Rc::default()), Bench::new());
    let primary = |bench: &Bench| bench.screens.cockpit_screens()[0].primary;
    // No airspeed yet.
    let blocked = AirData {
        impact_pa: None,
        ..AIR
    };
    fly_with_engine(&mut set, 20, (LIES, blocked), 1_000.0);
    bench.drawn(&set);
    assert!(!primary(&bench));
    fly_with_engine(&mut set, 40, (LIES, blocked), 1_000.0);
    bench.drawn(&set);
    bench.screens.last = Display::Flight;
    fly_with_engine(&mut set, 60, (LIES, AIR), 1_100.0);
    assert_eq!(bench.drawn(&set), [0, 1]);
    assert!(!primary(&bench), "the picture has no airspeed yet");
    assert_eq!(bench.drawn(&set), [1, 0]);
    assert!(primary(&bench));
}

#[test]
fn without_a_set_or_a_place_a_screen_is_dark() {
    let (set, mut bench) = (flown(), Bench::new());
    let mut places = places();
    bench.show(Some(&set), &places);
    assert_eq!(bench.names(), [FLIGHT, MULTI_FUNCTION]);
    places.retain(|place| place.name != FLIGHT);
    bench.show(Some(&set), &places);
    assert_eq!(bench.names(), [MULTI_FUNCTION]);
    bench.show(None, &places);
    assert!(bench.names().is_empty());
    // A set that has not stepped yet knows nothing to show.
    bench.show(Some(&Set::switched_on(Rc::default())), &places);
    assert!(bench.names().is_empty());
}

#[test]
fn it_hides_the_instruments_of_the_simulator_only_with_all_that_one_flies_by() {
    let (mut set, mut bench) = (flown(), Bench::new());
    let primary = |bench: &Bench| -> Vec<bool> {
        let screens = bench.screens.cockpit_screens();
        screens.iter().map(|screen| screen.primary).collect()
    };
    bench.show(Some(&set), &places());
    assert_eq!(primary(&bench), [true, false]);
    let blocked = AirData {
        impact_pa: None,
        ..AIR
    };
    step_at(&mut set, 80, Some(LIES), Some(blocked));
    bench.show(Some(&set), &places());
    assert_eq!(primary(&bench), [false, false], "there is no airspeed");
}

#[test]
fn each_of_the_values_that_one_flies_by_is_needed() {
    fn is<Q: Quantity>(value: f64) -> Reading<Q> {
        Reading::measured(value, Range::new(-1e6, 1e6).unwrap())
    }
    let mut all = FlightDisplay::default();
    all.attitude.pitch = is(1.0);
    all.attitude.bank = is(1.0);
    all.airspeed = is(100.0);
    all.altitude = is(9_000.0);
    assert!(is_flown_by(&all));
    let without = |change: fn(&mut FlightDisplay)| {
        let mut less = all;
        change(&mut less);
        is_flown_by(&less)
    };
    assert!(!without(|less| less.attitude.pitch = Reading::no_data()));
    assert!(!without(|less| less.attitude.bank = Reading::no_data()));
    assert!(!without(|less| less.airspeed = Reading::no_data()));
    assert!(!without(|less| less.altitude = Reading::no_data()));
}

#[test]
fn a_panel_in_an_aircraft_without_this_deck_is_dark() {
    let mut panel = Panel::new().unwrap();
    panel.is_aboard = true;
    panel.attend(None);
    assert!(!panel.is_aboard && panel.cockpit_screens().is_empty());
    assert!(panel.quads().is_empty());
}
