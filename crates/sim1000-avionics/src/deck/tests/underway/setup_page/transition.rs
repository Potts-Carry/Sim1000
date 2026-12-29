// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The alerts at the transition altitude and the transition level, set by hand and flown through.

use super::*;
use crate::setup::Transition;

const LOCAL: Act = Act::SelectAltimeter(AltimeterSetting::InchesOfMercury { hundredths: 2_992 });
const STANDARD: Act = Act::SelectAltimeter(AltimeterSetting::Standard);

/// Whether the altimeter setting flashes at this pressure altitude in feet, seen over the time in which what
/// flashes is dark once.
fn flashes(flight: &mut Flight, feet: f64) -> bool {
    flight.says.altitude_ft = Some(feet);
    let dark = (0..60).filter(|_| {
        flight.step();
        let left = flight.deck.flight_display().unwrap().unit.shown();
        left.settings.is_altimeter_dark
    });
    let dark = dark.count();
    assert!(dark < 60, "always dark");
    dark > 0
}

/// A flight with this setup and this altimeter setting.
fn with(transition: Transition, setting: Act) -> Flight {
    let mut flight = Flight::new(&[]);
    flight.deck.take_setup(Setup {
        transition,
        ..Setup::default()
    });
    flight.work(&[setting]);
    flight
}

/// [2: PFD-177, PFD-179]
#[test]
fn the_setting_flashes_from_two_hundred_feet_below_the_transition_altitude_until_it_is_changed() {
    let mut wanted = Transition::default();
    wanted.altitude.at = 5_000;
    let mut flight = with(wanted, LOCAL);
    for (feet, is_there) in [
        (4_000.0, false),
        (4_790.0, false),
        (4_810.0, true),
        (5_600.0, true),
    ] {
        assert_eq!(flashes(&mut flight, feet), is_there, "{feet}");
    }
    // The other alert has no part in it.
    flight.work(&[STANDARD]);
    assert!(!flashes(&mut flight, 5_600.0));
    flight.work(&[LOCAL]);
    assert!(!flashes(&mut flight, 4_000.0));
    // On the next way up it is there again. A click is a change too.
    assert!(flashes(&mut flight, 4_900.0));
    flight.set_up(&[Act::AltimeterSetting(1)]);
    assert!(!flashes(&mut flight, 4_950.0));
}

/// [2: PFD-178, PFD-179]
#[test]
fn the_setting_flashes_from_two_hundred_feet_above_the_transition_level_until_it_is_changed() {
    let mut wanted = Transition::default();
    wanted.level.at = 60;
    let mut flight = with(wanted, STANDARD);
    for (feet, is_there) in [
        (7_000.0, false),
        (6_210.0, false),
        (6_190.0, true),
        (5_000.0, true),
    ] {
        assert_eq!(flashes(&mut flight, feet), is_there, "{feet}");
    }
    flight.work(&[LOCAL]);
    assert!(!flashes(&mut flight, 5_000.0));
}

/// [2: PFD-177 invalid] [2: PFD-178 invalid]
#[test]
fn without_an_altitude_nothing_begins_to_flash_and_what_was_passed_meanwhile_does_after() {
    for (setting, from, to) in [(LOCAL, 17_000.0, 18_100.0), (STANDARD, 19_000.0, 18_100.0)] {
        let mut flight = with(Transition::default(), setting);
        assert!(!flashes(&mut flight, from));
        flight.says.altitude_ft = None;
        flight.step();
        let left = flight.deck.flight_display().unwrap().unit.shown();
        assert!(!left.settings.is_altimeter_dark);
        assert!(flashes(&mut flight, to), "{setting:?}");
    }
}

#[test]
fn a_new_flight_begins_without_the_alert_of_the_one_before() {
    let mut flight = with(Transition::default(), LOCAL);
    assert!(!flashes(&mut flight, 17_000.0));
    assert!(flashes(&mut flight, 18_000.0));
    flight.deck.new_flight();
    assert!(!flashes(&mut flight, 18_000.0));
}

/// [2: PFD-180]
#[test]
fn both_alerts_are_switched_and_their_heights_entered_on_the_page() {
    let mut flight = opened();
    let first = Transition::default();
    assert_eq!((first.altitude.is_on, first.altitude.at), (true, 18_000));
    assert_eq!((first.level.is_on, first.level.at), (true, 180));
    let set = |flight: &Flight| flight.deck.setup().transition;
    // A switch needs no key that confirms.
    flight.go_to(Field::AltitudeAlert);
    flight.set_up(&[Act::SmallFms(-1)]);
    assert!(!set(&flight).altitude.is_on && set(&flight).level.is_on);
    flight.set_up(&[Act::SmallFms(1)]);
    flight.go_to(Field::LevelAlert);
    flight.set_up(&[Act::SmallFms(-1)]);
    assert!(set(&flight).altitude.is_on && !set(&flight).level.is_on);
    flight.set_up(&[Act::SmallFms(1)]);
    // From 18,000 to 5,500 feet, and from flight level 180 to 65.
    let altitude = [
        Act::SmallFms(-1),
        Act::LargeFms(1),
        Act::SmallFms(-3),
        Act::LargeFms(1),
        Act::SmallFms(5),
    ];
    let level = [
        Act::SmallFms(-1),
        Act::LargeFms(1),
        Act::SmallFms(-2),
        Act::LargeFms(1),
        Act::SmallFms(5),
    ];
    for (field, acts, number) in [
        (Field::TransitionAltitude, altitude, 5_500),
        (Field::TransitionLevel, level, 65),
    ] {
        flight.go_to(field);
        flight.set_up(&acts);
        let entry = flight.setup_page().cursor.unwrap().entry.unwrap();
        assert_eq!(entry.number(), number);
        // The key that takes back leaves what was there before.
        flight.set_up(&[Act::Clear, Act::ClearReleased]);
        assert_eq!(flight.setup_page().cursor.unwrap().entry, None);
        assert_eq!(set(&flight), first);
        flight.set_up(&acts);
        assert_eq!(set(&flight), first);
        flight.set_up(&[Act::Enter]);
        assert_eq!(flight.field(), Some(field));
        let set = set(&flight);
        let now = if field == Field::TransitionAltitude {
            set.altitude.at
        } else {
            set.level.at
        };
        assert_eq!(i32::from(now), number);
        let mut back = *flight.deck.setup();
        back.transition = first;
        flight.deck.take_setup(back);
    }
}

/// [2: PFD-180 limit]
#[test]
fn a_height_above_what_can_be_set_stays_to_be_corrected() {
    let mut flight = opened();
    for (field, highest) in [
        (Field::TransitionAltitude, 50_000),
        (Field::TransitionLevel, 500),
    ] {
        flight.go_to(field);
        // The first figure to five, all others to zero, and then the last one a step up.
        flight.set_up(&[Act::SmallFms(4), Act::LargeFms(1), Act::SmallFms(-8)]);
        flight.set_up(&[Act::LargeFms(4), Act::SmallFms(1), Act::Enter]);
        let before = Transition::default();
        assert_eq!(flight.deck.setup().transition, before);
        let entry = flight.setup_page().cursor.unwrap().entry;
        assert_eq!(entry.unwrap().number(), highest + 1);
        flight.set_up(&[Act::SmallFms(-1), Act::Enter]);
        let now = flight.deck.setup().transition;
        let now = [i32::from(now.altitude.at), i32::from(now.level.at)];
        assert!(now.contains(&highest), "{now:?}");
        flight.deck.take_setup(Setup::default());
    }
}
