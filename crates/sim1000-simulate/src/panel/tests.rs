// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Quantity, Range, Reading};
use sim_avionics_bay::AirData;
use sim_glass::UnitFrame;
use sim1000_aircraft as aircraft;

use super::*;
use crate::sensed::tests::{AIR, LIES, fly as step_at};
use crate::set::tests::fly;

#[derive(Debug, thiserror::Error)]
#[error("broken")]
struct Broken;

/// Stands in for the graphics card, and fills its pictures with `ink`.
struct Stand {
    ink: u8,
    broken: bool,
}

impl Camera for Stand {
    type Error = Broken;

    fn picture(&mut self, _: &UnitFrame, [across, down]: [u32; 2]) -> Result<Vec<u8>, Broken> {
        if self.broken {
            return Err(Broken);
        }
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
            cameras: [1, 2].map(|ink| Stand { ink, broken: false }),
        }
    }

    fn show(&mut self, set: Option<&Set>, places: &[ScreenPlace]) {
        let cameras = self.cameras.each_mut();
        self.screens.show(set, places, Duration::ZERO, cameras);
    }

    fn names(&self) -> Vec<&str> {
        let screens = self.screens.cockpit_screens();
        screens.iter().map(|screen| screen.name).collect()
    }
}

fn flown() -> Set {
    let mut set = Set::switched_on();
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
    bench.show(Some(&Set::switched_on()), &places);
    assert!(bench.names().is_empty());
}

#[test]
fn a_frame_that_cannot_be_drawn_leaves_no_old_picture() {
    let (mut set, mut bench) = (flown(), Bench::new());
    bench.show(Some(&set), &places());
    let blocked = AirData {
        static_pa: None,
        ..AIR
    };
    step_at(&mut set, 80, Some(LIES), Some(blocked));
    let [flight, _] = &mut bench.cameras;
    flight.broken = true;
    bench.show(Some(&set), &places());
    assert_eq!(bench.names(), [MULTI_FUNCTION]);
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
