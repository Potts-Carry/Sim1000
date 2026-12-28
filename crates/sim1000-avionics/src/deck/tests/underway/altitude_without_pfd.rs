// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An altitude-terminating leg continues to sequence using the last baro setting when the PFD is dark.

use avionics_base::readings::{AltimeterSetting, Display as Supply, Volts};

use super::*;

fn step_with_power(flight: &mut Flight, pfd_volts: f64, acts: &[Act]) {
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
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
    let displays = [supply(1, pfd_volts), supply(2, 28.0)];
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
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(now, handed, &hands).unwrap();
    });
}

#[test]
fn altitude_leg_sequences_without_pfd_using_retained_altimeter_setting() {
    let mut flight = departs(Code::Fa);
    flight.says.altitude_ft = Some(2_000.0);
    // Set 30.42 inHg (+0.50 inHg ~= +460 ft above pressure altitude).
    let high_baro = AltimeterSetting::InchesOfMercury { hundredths: 3_042 };
    step_with_power(&mut flight, 28.0, &[Act::SelectAltimeter(high_baro)]);
    flight.fly(20.0);
    assert_eq!(
        (
            flight.deck.navigation().active_place(),
            flight.deck.navigation().waits()
        ),
        (Some(2), Some(Waits::ForAltitude))
    );

    // Cut PFD power while MFD stays on.
    step_with_power(&mut flight, 0.0, &[]);
    assert!(flight.deck.flight_display().is_none());
    assert!(flight.deck.multi_function_display().is_some());

    // 2,600 ft pressure altitude is below 3,000 ft at 29.92, above 3,000 ft at 30.42.
    flight.says.altitude_ft = Some(2_600.0);
    step_with_power(&mut flight, 0.0, &[]);
    assert_eq!(flight.goal(), "DEPB");
}
