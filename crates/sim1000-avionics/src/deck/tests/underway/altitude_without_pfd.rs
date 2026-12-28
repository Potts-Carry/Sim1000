// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An altitude-terminating leg continues to sequence using the last baro setting when the PFD is dark.

use avionics_base::readings::{AltimeterSetting, Display as Supply, Volts};

use super::*;

fn step_with_power(flight: &mut Flight, pfd_volts: f64, mfd_volts: f64, acts: &[Act]) {
    flight.now = flight.now.after(STEP);
    let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
    let supply = |number, volts| {
        Message::measured(
            now,
            UnitKind::Display,
            number,
            Supply {
                supply: Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap()),
                ..Supply::default()
            },
        )
    };
    let displays = [supply(1, pfd_volts), supply(2, mfd_volts)];
    let hands: Vec<_> = acts
        .iter()
        .map(|act| Hand {
            on: Display::Flight,
            act: *act,
        })
        .collect();
    flight.says.hand(flight.at, now, |base| {
        let readings = Readings {
            displays: &displays,
            ..*base
        };
        let handed = HandedOver::new(last, &readings);
        deck.step(now, handed, &hands).unwrap();
    });
}

#[test]
fn altitude_leg_sequences_without_pfd_using_retained_altimeter_setting() {
    let mut flight = departs(Code::Fa);
    flight.says.altitude_ft = Some(2_000.0);
    // Set 30.42 inHg (+0.50 inHg ~= +460 ft above pressure altitude).
    let high_baro = AltimeterSetting::InchesOfMercury { hundredths: 3_042 };
    step_with_power(&mut flight, 28.0, 28.0, &[Act::SelectAltimeter(high_baro)]);
    flight.fly(20.0);
    assert_eq!(
        (
            flight.deck.navigation().active_place(),
            flight.deck.navigation().waits()
        ),
        (Some(2), Some(Waits::ForAltitude))
    );

    // Cut PFD power while MFD stays on.
    step_with_power(&mut flight, 0.0, 28.0, &[]);
    assert!(flight.deck.flight_display().is_none());
    assert!(flight.deck.multi_function_display().is_some());

    // 2,600 ft pressure altitude is below 3,000 ft at 29.92, above 3,000 ft at 30.42.
    flight.says.altitude_ft = Some(2_600.0);
    step_with_power(&mut flight, 0.0, 28.0, &[]);
    assert_eq!(flight.goal(), "DEPB");
}

#[test]
fn pfd_recovery_and_first_step_do_not_use_stale_or_unseen_baro_setting() {
    let mut flight = departs(Code::Fa);
    flight.activate(2);
    // Step 1 with a lower baro setting must not evaluate 3,100 ft pressure altitude at 29.92.
    flight.says.altitude_ft = Some(3_100.0);
    let low_baro = AltimeterSetting::InchesOfMercury { hundredths: 2_900 };
    step_with_power(&mut flight, 28.0, 28.0, &[Act::SelectAltimeter(low_baro)]);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    assert_eq!(flight.deck.navigation().waits(), Some(Waits::ForAltitude));

    // Set 30.42 inHg, fly at 2,000 ft, cut PFD power, then restore PFD at 2,600 ft.
    // On recovery, FlightUnit boots at 29.92, so 2,600 ft must not sequence using old 30.42.
    flight.says.altitude_ft = Some(2_000.0);
    let high_baro = AltimeterSetting::InchesOfMercury { hundredths: 3_042 };
    step_with_power(&mut flight, 28.0, 28.0, &[Act::SelectAltimeter(high_baro)]);
    step_with_power(&mut flight, 0.0, 28.0, &[]);
    flight.says.altitude_ft = Some(2_600.0);
    step_with_power(&mut flight, 28.0, 28.0, &[]);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    assert_eq!(
        flight.deck.flight_display().unwrap().unit.shown().altimeter,
        AltimeterSetting::InchesOfMercury { hundredths: 2_992 }
    );
    step_with_power(&mut flight, 28.0, 28.0, &[]);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
}

#[test]
fn total_power_loss_clears_retained_altimeter_setting() {
    let mut flight = departs(Code::Fa);
    flight.says.altitude_ft = Some(2_000.0);
    let high_baro = AltimeterSetting::InchesOfMercury { hundredths: 3_042 };
    step_with_power(&mut flight, 28.0, 28.0, &[Act::SelectAltimeter(high_baro)]);
    // Losing both displays clears the plan and retained altimeter setting.
    step_with_power(&mut flight, 0.0, 0.0, &[]);
    assert!(flight.deck.navigation().active_place().is_none());

    let mut reload = departs(Code::Fa);
    reload.activate(2);
    flight
        .deck
        .counted
        .plan
        .clone_from(&reload.deck.counted.plan);
    // MFD alone after total loss defaults to 29.92, so 2,600 ft stays on the altitude leg.
    flight.says.altitude_ft = Some(2_600.0);
    step_with_power(&mut flight, 0.0, 28.0, &[]);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
}
