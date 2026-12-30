// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A leg that ends at an altitude goes by the altimeter setting of the deck, also while the flight display is
//! dark.

use avionics_base::readings::{Display as Supply, Volts};

use super::*;

/// What the flight display and the other one get, volts.
pub(super) const BOTH: [f64; 2] = [28.0, 28.0];
pub(super) const DARK: [f64; 2] = [0.0, 28.0];
pub(super) const OTHER_DARK: [f64; 2] = [28.0, 0.0];
pub(super) const NEITHER: [f64; 2] = [0.0, 0.0];

const HIGH: AltimeterSetting = inches(3_042);
const LOW: AltimeterSetting = inches(2_942);

pub(super) const fn inches(hundredths: u16) -> AltimeterSetting {
    AltimeterSetting::InchesOfMercury { hundredths }
}

pub(super) const fn hand(on: Display, act: Act) -> Hand {
    Hand { on, act }
}

/// Sets the altimeter on the flight display, or as a host does for a dial of its simulator.
const fn set(setting: AltimeterSetting) -> Hand {
    hand(Display::Flight, Act::SelectAltimeter(setting))
}

/// A step at this pressure altitude in feet, with this power, in which these hands do something.
pub(super) fn step(flight: &mut Flight, feet: Option<f64>, power: [f64; 2], hands: &[Hand]) {
    flight.says.altitude_ft = feet;
    flight.now = flight.now.after(STEP);
    let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
    let lent = lent(&mut flight.stored, &mut flight.layers);
    let [left, right] = power;
    let displays = [(1, left), (2, right)].map(|(number, volts)| {
        let report = Supply {
            supply: Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap()),
            ..Supply::default()
        };
        Message::measured(now, UnitKind::Display, number, report)
    });
    flight.says.hand(flight.at, now, |base| {
        let readings = Readings {
            displays: &displays,
            ..*base
        };
        let handed = HandedOver::new(last, &readings);
        deck.step_with(now, handed, hands, &EmptyNavDb, lent)
            .unwrap();
    });
}

/// On the leg that ends at 3,000 feet.
fn climbs() -> Flight {
    let mut flight = departs(Code::Fa);
    flight.activate(2);
    flight
}

/// The same with this setting made while both displays have power, at 2,000 feet of pressure altitude.
fn climbs_with(setting: AltimeterSetting) -> Flight {
    let mut flight = climbs();
    step(&mut flight, Some(2_000.0), BOTH, &[set(setting)]);
    step(&mut flight, Some(2_000.0), BOTH, &[]);
    assert!(waits(&flight));
    flight
}

/// Whether the leg to the altitude is still flown.
pub(super) fn waits(flight: &Flight) -> bool {
    let navigation = flight.deck.navigation();
    let is_there = navigation.active_place() == Some(2);
    assert_eq!(navigation.waits() == Some(Waits::ForAltitude), is_there);
    is_there
}

fn shown(flight: &Flight) -> AltimeterSetting {
    let running = flight.deck.flight_display().unwrap();
    running.unit.shown().altimeter
}

/// 2,600 feet of pressure altitude are some 3,060 at 30.42 inches, and 2,500 are 2,960.
#[test]
fn in_the_dark_the_leg_ends_by_the_setting_that_was_made() {
    let mut flight = climbs_with(HIGH);
    for feet in [2_000.0, 2_500.0] {
        step(&mut flight, Some(feet), DARK, &[]);
        assert!(flight.deck.flight_display().is_none());
        assert!(waits(&flight), "{feet}");
    }
    // It goes by the altitude of the step before, as with the flight display.
    step(&mut flight, Some(2_600.0), DARK, &[]);
    assert!(waits(&flight));
    step(&mut flight, Some(2_600.0), DARK, &[]);
    assert!(!waits(&flight));
    assert_eq!(flight.goal(), "DEPB");
}

/// 3,200 feet of pressure altitude are some 2,740 at 29.42 inches. Either way of setting it counts at once,
/// and the knob of the dark display does nothing.
///
/// [2: SYS-027 failure]
#[test]
fn in_the_dark_the_knob_of_the_other_display_sets_the_altimeter() {
    let right = Display::MultiFunction;
    for (hand, setting) in [
        (hand(right, Act::AltimeterSetting(-50)), LOW),
        (hand(right, Act::SelectAltimeter(LOW)), LOW),
        (set(LOW), LOW),
        (
            hand(Display::Flight, Act::AltimeterSetting(-50)),
            inches(2_992),
        ),
    ] {
        let mut flight = climbs_with(inches(2_992));
        step(&mut flight, Some(2_000.0), DARK, &[]);
        step(&mut flight, Some(3_200.0), DARK, &[hand]);
        for _ in 0..2 {
            step(&mut flight, Some(3_200.0), DARK, &[]);
            assert_eq!(waits(&flight), setting == LOW, "{hand:?}");
        }
        step(&mut flight, Some(3_200.0), BOTH, &[]);
        assert_eq!(shown(&flight), setting, "{hand:?}");
    }
}

#[test]
fn the_setting_is_there_again_with_the_flight_display() {
    let mut flight = climbs_with(LOW);
    for power in [DARK, DARK, BOTH, BOTH, BOTH] {
        step(&mut flight, Some(3_200.0), power, &[]);
        assert!(waits(&flight), "{power:?}");
    }
    assert_eq!(shown(&flight), LOW);
    step(&mut flight, Some(3_600.0), BOTH, &[]);
    step(&mut flight, Some(3_600.0), BOTH, &[]);
    assert!(!waits(&flight));
}

/// The first step makes the setting, and by the one before it the leg would be over.
#[test]
fn no_leg_ends_by_a_setting_that_is_just_replaced() {
    for power in [BOTH, DARK] {
        let mut flight = climbs();
        for hands in [&[set(inches(2_900))][..], &[]] {
            step(&mut flight, Some(3_100.0), power, hands);
            assert!(waits(&flight), "{power:?}");
        }
    }
}

/// Nobody has made a setting: it is that with which a flight display begins.
#[test]
fn dark_from_the_start_it_goes_by_the_setting_of_a_new_display() {
    let mut flight = climbs();
    for feet in [2_000.0, 2_990.0] {
        step(&mut flight, Some(feet), DARK, &[]);
        assert!(waits(&flight), "{feet}");
    }
    for _ in 0..2 {
        step(&mut flight, Some(3_010.0), DARK, &[]);
    }
    assert!(!waits(&flight));
}

#[test]
fn standard_pressure_stays_and_no_altitude_ends_no_leg() {
    let mut flight = climbs_with(AltimeterSetting::Standard);
    for feet in [None, Some(f64::NAN), Some(60_000.0), Some(2_990.0)] {
        step(&mut flight, feet, DARK, &[]);
        assert!(waits(&flight), "{feet:?}");
    }
    step(&mut flight, Some(2_990.0), BOTH, &[]);
    assert_eq!(shown(&flight), AltimeterSetting::Standard);
    for _ in 0..2 {
        step(&mut flight, Some(3_010.0), DARK, &[]);
    }
    assert!(!waits(&flight));
}

#[test]
fn without_the_other_display_the_leg_goes_by_the_flight_display() {
    let mut flight = climbs_with(HIGH);
    step(&mut flight, Some(2_500.0), OTHER_DARK, &[]);
    step(&mut flight, Some(2_600.0), OTHER_DARK, &[]);
    assert!(waits(&flight));
    step(&mut flight, Some(2_600.0), OTHER_DARK, &[]);
    assert!(!waits(&flight));
}

/// The plan goes too, so another one is flown afterwards.
#[test]
fn with_both_dark_the_setting_is_forgotten() {
    let mut flight = climbs_with(HIGH);
    // No hand works in the dark, nor does a dial.
    let knob = hand(Display::MultiFunction, Act::AltimeterSetting(50));
    step(&mut flight, Some(2_000.0), NEITHER, &[set(HIGH), knob]);
    assert!(flight.deck.navigation().active_place().is_none());
    let plan = &climbs().deck.counted.plan;
    flight.deck.counted.plan.clone_from(plan);
    step(&mut flight, Some(2_600.0), DARK, &[]);
    assert!(waits(&flight));
    step(&mut flight, Some(2_600.0), BOTH, &[]);
    assert_eq!(shown(&flight), inches(2_992));
}

/// [2: ADD-286]
#[test]
fn switching_the_power_off_erases_the_active_flight_plan() {
    let mut flight = climbs();
    step(&mut flight, Some(2_000.0), BOTH, &[]);
    assert!(!flight.deck.navigation().plan().legs().is_empty());
    for power in [NEITHER, BOTH, BOTH] {
        step(&mut flight, Some(2_000.0), power, &[]);
    }
    assert!(flight.deck.navigation().plan().legs().is_empty());
    assert_eq!(flight.deck.navigation().active_place(), None);
}
