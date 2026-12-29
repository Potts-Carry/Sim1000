// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Each altitude of the program, one by one, while the altimeter shows heights above a field.

use super::super::altitude_without_pfd::waits;
use super::*;
use crate::minimum_altitude::Stage as Minimum;
use crate::selected_altitude::Stage;
use crate::setup::TransitionAlert;

/// A flight that is set to the pressure of this field, with the mode for it or without.
fn set_to((elevation_ft, pressure): (i16, AltimeterSetting), is_on: bool, flight: &mut Flight) {
    flight.work(&[select(pressure)]);
    if is_on {
        switch_on(flight, elevation_ft);
    }
}

/// The altitude that is shown is that of the setting, and so is all that the crew compares with it: neither the
/// selected altitude nor a minimum altitude is converted.
///
/// [2: PFD-274]
#[test]
fn what_the_crew_reads_from_the_tape_is_the_same_with_it_and_without() {
    for field in [HIGH, LOW] {
        let [with, without] = [true, false].map(|is_on| {
            let mut flight = Flight::new(&[]);
            set_to(field, is_on, &mut flight);
            assert_eq!(left(&flight).settings.qfe.is_some(), is_on);
            // A selected altitude and a minimum altitude of 500 feet.
            flight.work(&[
                Act::SelectAltitude(500),
                Act::Softkey(10),
                Act::LargeFms(8),
                Act::SmallFms(1),
                Act::Enter,
                Act::SmallFms(50),
                Act::Enter,
            ]);
            let mut all = Vec::new();
            for height in [2_000.0, 1_400.0, 620.0, 560.0, 490.0] {
                flight.says.altitude_ft = Some(f64::from(field.0) + height);
                flight.step();
                let shown = left(&flight);
                all.push((
                    shown.altitude,
                    shown.selected_altitude.feet,
                    shown.selected_altitude.stage,
                    shown.settings.minimum,
                ));
            }
            all
        });
        assert_eq!(with, without);
        let stages: Vec<_> = with.iter().map(|(_, _, stage, _)| *stage).collect();
        assert!(stages.contains(&Stage::Approaching) && stages.contains(&Stage::Reached));
        let (_, feet, _, minimum) = with.last().unwrap();
        let minimum = minimum.unwrap();
        assert_eq!((*feet, minimum.feet), (Some(500), 500));
        assert_eq!(minimum.stage, Minimum::Reached);
    }
}

/// The air is as much colder above the sea as it was, whatever the altimeter shows: 545 feet above a field of 655
/// feet are 1,200 above the sea, which become 1,295.
///
/// [2: PFD-275]
#[test]
fn cold_air_is_reckoned_with_by_the_height_above_the_sea() {
    let field = |ident, east| {
        let there = LatLon::new(0.0, east);
        let mut airport = NavPoint::new(Ident::new(ident).unwrap(), PointKind::Airport, there);
        airport.elevation_ft = Some(655.4);
        airport
    };
    let there = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.add(field("KAAA", 0.0), numbers)?;
        plan.add(field("KBBB", 0.5), numbers)
    };
    let compensated = |is_on, tens| {
        let mut flight = Flight::new(&[&there]);
        set_to((655, inches(2_922)), is_on, &mut flight);
        flight.work(&[
            Act::Softkey(10),
            Act::LargeFms(8),
            Act::SmallFms(2),
            Act::Enter,
            Act::SmallFms(tens),
            Act::Enter,
            Act::SmallFms(-29),
        ]);
        let minimum = left(&flight).settings.minimum.unwrap();
        (minimum.feet, minimum.compensated.unwrap().feet.unwrap())
    };
    assert_eq!(compensated(false, 120), (1_200, 1_295));
    let (feet, corrected) = compensated(true, 55);
    assert_eq!(feet, 550);
    // By the height above the field it would be next to nothing.
    assert!((640..650).contains(&corrected), "{corrected}");
}

/// The leg ends at 3,000 feet above the sea. With or without power the flight display has no part in that.
///
/// [2: PFD-276]
#[test]
fn a_leg_ends_at_its_altitude_above_the_sea() {
    for power in [BOTH, DARK] {
        for field in [HIGH, LOW] {
            let mut flight = departs(Code::Fa);
            set_to(field, true, &mut flight);
            for _ in 0..2 {
                stands(&mut flight, 2_900.0, power);
            }
            flight.activate(2);
            // Both are far from 3,000 on the tape: some 900 feet above the one, and 3,900 above the other field.
            for _ in 0..3 {
                step(&mut flight, Some(2_900.0), power, &[]);
                assert!(waits(&flight), "{power:?} {field:?}");
            }
            for _ in 0..2 {
                step(&mut flight, Some(3_050.0), power, &[]);
            }
            assert!(!waits(&flight), "{power:?} {field:?}");
        }
        // Without the mode the leg goes by what is shown.
        let mut flight = departs(Code::Fa);
        set_to(HIGH, false, &mut flight);
        flight.activate(2);
        for _ in 0..3 {
            step(&mut flight, Some(3_050.0), power, &[]);
        }
        assert!(waits(&flight), "{power:?}");
    }
}

/// Armed it changes nothing: the altimeter shows the altitude by the standard pressure.
///
/// [2: PFD-276]
#[test]
fn while_it_is_armed_a_leg_ends_by_what_is_shown() {
    for power in [BOTH, DARK] {
        let mut flight = departs(Code::Fa);
        set_to((HIGH.0, AltimeterSetting::Standard), true, &mut flight);
        assert_eq!(left(&flight).settings.qfe, Some(QfeMode::Armed));
        flight.activate(2);
        for _ in 0..3 {
            step(&mut flight, Some(2_900.0), power, &[]);
            assert!(waits(&flight), "{power:?}");
        }
        for _ in 0..2 {
            step(&mut flight, Some(3_050.0), power, &[]);
        }
        assert!(!waits(&flight), "{power:?}");
    }
}

/// What is shown and what is added to it change in one step: neither the old height with the new elevation nor
/// the other way round is ever an altitude.
///
/// [2: PFD-276 limit]
#[test]
fn no_leg_ends_while_it_becomes_active_or_goes_off() {
    let standard = AltimeterSetting::Standard;
    for power in [BOTH, DARK] {
        for (first, next) in [(standard, HIGH.1), (HIGH.1, standard), (HIGH.1, SEA)] {
            let mut flight = departs(Code::Fa);
            set_to((HIGH.0, first), true, &mut flight);
            flight.activate(2);
            // By the other setting of the last case the aircraft is 2,000 feet higher.
            let feet = if next == SEA { 900.0 } else { 2_900.0 };
            step(&mut flight, Some(feet), power, &[]);
            for on in Display::ALL {
                step(&mut flight, Some(feet), power, &[hand(on, select(next))]);
                assert!(waits(&flight), "{power:?} {first:?} {next:?}");
            }
            stands(&mut flight, feet, power);
            assert!(waits(&flight), "{power:?} {first:?} {next:?}");
        }
    }
}

/// Lets it stand for as long as an elevation needs to count, less the last step.
fn stands(flight: &mut Flight, feet: f64, power: [f64; 2]) {
    let begins = flight.now;
    while flight.now.after(STEP).since(begins).unwrap() < Duration::from_secs(5) {
        step(flight, Some(feet), power, &[]);
    }
}

/// With the first click from the standard setting the elevation is there, and the altimeter shows a height above
/// that field after the last one only.
///
/// [2: PFD-276 limit]
#[test]
fn no_leg_ends_while_the_crew_turns_to_the_pressure_of_the_field() {
    let hundredths = |setting| match setting {
        AltimeterSetting::InchesOfMercury { hundredths } => i32::from(hundredths),
        other => panic!("{other:?}"),
    };
    // One click a step, and ten in a second, which takes much longer than a setting has to stand.
    for (power, field, feet, steps) in [
        (BOTH, HIGH, 2_100.0, 1),
        (BOTH, HIGH, 2_900.0, 5),
        (BOTH, LOW, 2_900.0, 1),
        (DARK, HIGH, 2_100.0, 5),
        (DARK, HIGH, 2_900.0, 1),
        (DARK, LOW, 2_900.0, 5),
    ] {
        {
            let armed = || {
                let mut flight = departs(Code::Fa);
                set_to((field.0, AltimeterSetting::Standard), true, &mut flight);
                flight.activate(2);
                step(&mut flight, Some(feet), power, &[]);
                flight
            };
            let clicks = hundredths(field.1) - hundredths(SEA);
            let act = Act::AltimeterSetting(i8::try_from(clicks.signum()).unwrap());
            let mut flight = armed();
            for click in 0..clicks.abs() {
                step(
                    &mut flight,
                    Some(feet),
                    power,
                    &[hand(Display::MultiFunction, act)],
                );
                for _ in 1..steps {
                    step(&mut flight, Some(feet), power, &[]);
                }
                assert!(waits(&flight), "{power:?} {field:?} {click}");
            }
            for _ in 0..2 {
                stands(&mut flight, feet, power);
                assert!(waits(&flight), "{power:?} {field:?}");
            }
            for _ in 0..2 {
                step(&mut flight, Some(3_050.0), power, &[]);
            }
            assert!(!waits(&flight), "{power:?} {field:?}");
            // An aircraft that climbs meanwhile comes to the end of the leg as before.
            let mut flight = armed();
            for _ in 0..3 {
                let hands = [hand(Display::MultiFunction, act)];
                step(&mut flight, Some(3_050.0), power, &hands);
            }
            assert!(!waits(&flight), "{power:?} {field:?}");
        }
    }
}

/// The crew switches the mode on and leaves the standard pressure, or has hardly begun to turn. With the elevation
/// that would be a pressure at the sea above all that an altimeter can be set to.
///
/// [2: PFD-276 limit]
#[test]
fn an_elevation_far_from_its_setting_ends_no_leg_however_long_it_stands() {
    for power in [BOTH, DARK] {
        for setting in [SEA, inches(2_991), inches(2_982)] {
            let mut flight = departs(Code::Fa);
            set_to((HIGH.0, AltimeterSetting::Standard), true, &mut flight);
            flight.activate(2);
            step(&mut flight, Some(2_100.0), power, &[]);
            let turned = [hand(Display::MultiFunction, select(setting))];
            step(&mut flight, Some(2_100.0), power, &turned);
            for _ in 0..3 {
                stands(&mut flight, 2_100.0, power);
            }
            assert!(waits(&flight), "{power:?} {setting:?}");
            // The leg still ends there, by the setting before.
            for _ in 0..2 {
                step(&mut flight, Some(3_050.0), power, &[]);
            }
            assert!(!waits(&flight), "{power:?} {setting:?}");
        }
    }
}

/// The clock is set back while the new elevation stands. It counts five seconds after that and not when the clock
/// comes again to where it was.
///
/// [2: PFD-276]
#[test]
fn an_elevation_counts_also_after_the_clock_was_set_back() {
    let mut flight = departs(Code::Fa);
    set_to(HIGH, true, &mut flight);
    flight.activate(2);
    for _ in 0..6 {
        stands(&mut flight, 2_100.0, BOTH);
    }
    flight.go_to(Field::QfeElevation);
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    // It has been standing since before the clock goes back.
    step(&mut flight, Some(2_100.0), BOTH, &[]);
    let set_back = flight
        .events
        .happen(Time::START, Of::Deck, Happening::ClockSet);
    flight.deck.hear(&set_back).unwrap();
    flight.now = Time::START;
    stands(&mut flight, 2_100.0, BOTH);
    assert!(waits(&flight));
    for _ in 0..3 {
        step(&mut flight, Some(2_100.0), BOTH, &[]);
    }
    assert!(!waits(&flight));
}

/// At 2,100 feet over a field that lies 3,000 and not 2,000 feet high the aircraft is some 3,100 feet high. The
/// crew may have the setting of that field still to make, by which it is 2,100 again.
///
/// [2: PFD-276 limit]
#[test]
fn another_elevation_counts_after_it_has_stood_with_its_setting() {
    let corrected = || {
        let mut flight = departs(Code::Fa);
        set_to(HIGH, true, &mut flight);
        flight.activate(2);
        for _ in 0..3 {
            step(&mut flight, Some(2_100.0), BOTH, &[]);
        }
        flight.go_to(Field::QfeElevation);
        flight.set_up(&[Act::SmallFms(1), Act::Enter]);
        assert_eq!(set(&flight).elevation_ft, Some(3_000));
        flight
    };
    for power in [BOTH, DARK] {
        let mut flight = corrected();
        stands(&mut flight, 2_100.0, power);
        assert!(waits(&flight), "{power:?}");
        for _ in 0..2 {
            step(&mut flight, Some(2_100.0), power, &[]);
        }
        assert!(!waits(&flight), "{power:?}");
        let mut flight = corrected();
        stands(&mut flight, 2_100.0, power);
        let there = [hand(Display::MultiFunction, select(inches(2_682)))];
        step(&mut flight, Some(2_100.0), power, &there);
        for _ in 0..2 {
            stands(&mut flight, 2_100.0, power);
        }
        assert!(waits(&flight), "{power:?}");
    }
}

/// That the transition altitude is one above the sea is assumed.
///
/// [2: PFD-277]
#[test]
fn the_transition_altitude_is_one_above_the_sea() {
    for (field, is_on, from, to) in [
        (HIGH, true, 4_700.0, 4_900.0),
        (LOW, true, 4_700.0, 4_900.0),
        // Without the mode what is shown is taken for the altitude.
        (HIGH, false, 6_700.0, 6_900.0),
        (LOW, false, 3_700.0, 3_900.0),
    ] {
        let mut flight = Flight::new(&[]);
        let mut setup = Setup::default();
        setup.transition.altitude.at = 5_000;
        flight.deck.take_setup(setup);
        set_to(field, is_on, &mut flight);
        let mut flashes = |feet| {
            flight.says.altitude_ft = Some(feet);
            (0..60).any(|_| {
                flight.step();
                left(&flight).settings.is_altimeter_dark
            })
        };
        assert!(!flashes(from - 1_000.0), "{field:?} {is_on}");
        assert!(!flashes(from), "{field:?} {is_on}");
        assert!(flashes(to), "{field:?} {is_on}");
    }
}

/// Nobody climbs when it is switched on, though the altitude above the sea is told anew.
///
/// [2: PFD-277]
#[test]
fn switching_it_on_is_no_climb_through_the_transition() {
    let mut flight = Flight::new(&[]);
    let mut setup = Setup::default();
    setup.transition.altitude.at = 4_000;
    flight.deck.take_setup(setup);
    flight.says.altitude_ft = Some(4_500.0);
    set_to(HIGH, true, &mut flight);
    let is_dark = (0..60).any(|_| {
        flight.step();
        left(&flight).settings.is_altimeter_dark
    });
    assert!(!is_dark);
}

/// The transition level goes by the standard pressure, with which the mode is armed at most.
///
/// [2: PFD-277]
#[test]
fn the_transition_level_is_not_moved() {
    let mut flight = Flight::new(&[]);
    let mut setup = Setup::default();
    setup.transition.level = TransitionAlert {
        is_on: true,
        at: 60,
    };
    flight.deck.take_setup(setup);
    set_to((HIGH.0, AltimeterSetting::Standard), true, &mut flight);
    for (feet, wanted) in [(7_000.0, false), (6_210.0, false), (6_190.0, true)] {
        flight.says.altitude_ft = Some(feet);
        let flashes = (0..60).any(|_| {
            flight.step();
            left(&flight).settings.is_altimeter_dark
        });
        assert_eq!(flashes, wanted, "{feet}");
    }
}

/// What the air does is told by the standard pressure.
#[test]
fn temperature_and_true_airspeed_are_the_same() {
    let [with, without] = [true, false].map(|is_on| {
        let mut flight = Flight::new(&[]);
        flight.says.mach = Some(0.2);
        flight.says.altitude_ft = Some(5_000.0);
        set_to(HIGH, is_on, &mut flight);
        let shown = left(&flight);
        assert!(shown.outside.true_airspeed.valid().is_some());
        (shown.outside.temperatures, shown.outside.true_airspeed)
    });
    assert_eq!(with, without);
}

/// Neither the setting nor the mode goes to a simulator, and it is told nothing of an altitude.
#[test]
fn a_simulator_is_asked_for_nothing() {
    let mut flight = Flight::new(&[]);
    flight.says.altitude_ft = Some(3_000.0);
    set_to(HIGH, true, &mut flight);
    for act in [
        select(AltimeterSetting::Standard),
        select(HIGH.1),
        Act::AltimeterSetting(1),
    ] {
        flight.work(&[act]);
        assert_eq!(flight.deck.asks().count(), 0);
        assert_eq!(flight.deck.squawks(), None);
    }
}
