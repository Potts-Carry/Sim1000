// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::String;

use super::*;
use crate::setup::TimeFormat;

const BY_PLAN: [Field; 2] = [Field::Plan, Field::Legs];
const BY_WAYPOINTS: [Field; 2] = [Field::From, Field::To];

/// [2: TRP-030] [2: TRP-031]
#[test]
fn the_numbers_can_be_reached_in_the_manual_mode_alone() {
    let all = |first, is_manual| {
        let mut field = Field::Plan;
        let mut all = std::vec![];
        for _ in 0..20 {
            all.push(field);
            field = field.after(1, first, is_manual);
        }
        all.dedup();
        all
    };
    assert_eq!(all(BY_PLAN, false), BY_PLAN);
    let numbered: std::vec::Vec<_> = BY_PLAN.into_iter().chain(NUMBERS).collect();
    assert_eq!(all(BY_PLAN, true), numbered);
    let after = |field: Field, clicks| field.after(clicks, BY_WAYPOINTS, true);
    assert_eq!(after(Field::To, 1), Field::Departure);
    assert_eq!(after(Field::Departure, -1), Field::To);
    assert_eq!(after(Field::Temperature, -99), Field::From);
    assert_eq!(after(Field::From, 99), Field::Temperature);
}

fn by(temperature: TemperatureUnit, pressure: PressureUnit) -> Entered {
    let time = TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min: -5 * 60,
    };
    Entered {
        time,
        temperature,
        pressure,
    }
}

const USUAL: (TemperatureUnit, PressureUnit) = (TemperatureUnit::Celsius, PressureUnit::Inches);
const OTHER: (TemperatureUnit, PressureUnit) =
    (TemperatureUnit::Fahrenheit, PressureUnit::Hectopascals);

/// What is entered comes back as it was entered, in the units that the crew has chosen.
///
/// [2: TRP-003] [2: TRP-031]
#[test]
fn a_number_that_was_entered_stands_in_its_field() {
    for ((temperature, pressure), numbers) in [
        (
            USUAL,
            ["0505", "140", "100", "053", "110", "+10000", "2992", "-012"],
        ),
        (
            OTHER,
            ["2359", "999", "999", "000", "001", "-00500", "1013", "+104"],
        ),
    ] {
        let by = by(temperature, pressure);
        let mut inputs = Inputs::default();
        for (field, number) in NUMBERS.into_iter().zip(numbers) {
            // Without a value it begins with noughts.
            let begun = field.entry(&inputs, by).unwrap();
            assert_eq!(begun.number(), 0, "{field:?}");
            assert_eq!(begun.letters().count(), number.len());
            assert!(
                field.accept(number.parse().unwrap(), &mut inputs, by),
                "{field:?}"
            );
            let stands: String = field.entry(&inputs, by).unwrap().letters().collect();
            assert_eq!(stands, number, "{field:?}");
        }
        assert_eq!(
            inputs.fuel_flow,
            Some(numbers[2].parse::<f64>().unwrap() / 10.0)
        );
    }
}

/// [2: TRP-031]
#[test]
fn the_time_is_entered_in_that_of_the_crew_and_the_temperature_in_its_unit() {
    let (temperature, pressure) = OTHER;
    let by = by(temperature, pressure);
    let mut inputs = Inputs::default();
    assert!(Field::Departure.accept(2_200, &mut inputs, by));
    // Five hours behind universal time it is the next day there.
    assert_eq!(inputs.departure, Some(Duration::from_secs(3 * 3_600)));
    assert!(Field::Temperature.accept(50, &mut inputs, by));
    assert!((inputs.temperature.unwrap() - 10.0).abs() < 1e-9);
    assert!(Field::Setting.accept(1_013, &mut inputs, by));
    assert_eq!(
        inputs.setting,
        Some(AltimeterSetting::Hectopascals { whole: 1_013 })
    );
}

/// [2: TRP-031 limit]
#[test]
fn what_no_clock_and_no_altimeter_can_show_is_refused() {
    let (temperature, pressure) = USUAL;
    let by = by(temperature, pressure);
    let mut inputs = Inputs::default();
    for time in [2_400, 2_959] {
        assert!(!Field::Departure.accept(time, &mut inputs, by), "{time}");
    }
    for setting in [0, 1_000, 3_999] {
        assert!(
            !Field::Setting.accept(setting, &mut inputs, by),
            "{setting}"
        );
    }
    for field in [Field::Plan, Field::Legs, Field::From, Field::To] {
        assert!(!field.accept(1, &mut inputs, by));
        assert_eq!(field.entry(&inputs, by), None);
    }
    assert_eq!(inputs, Inputs::default());
}
