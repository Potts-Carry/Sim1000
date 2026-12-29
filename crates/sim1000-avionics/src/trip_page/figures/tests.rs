// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::setup::TimeFormat;

/// The entries of 02177-03b#fig-5-80.
const FIGURE: Inputs = Inputs {
    departure: Some(Duration::from_secs(5 * 3_600 + 5 * 60)),
    ground_speed: Some(140.0),
    fuel_flow: Some(10.0),
    fuel: Some(53.0),
    airspeed: None,
    altitude: Some(10_000.0),
    setting: Some(AltimeterSetting::InchesOfMercury { hundredths: 2_992 }),
    temperature: Some(0.0),
};
const UTC: TimeSetting = TimeSetting {
    format: TimeFormat::Utc,
    offset_min: 0,
};

fn way(nm: f64) -> Way {
    Way {
        nm: Some(nm),
        before_nm: Some(0.0),
        ..Way::default()
    }
}

fn minutes(time: Option<Duration>) -> Option<u64> {
    time.map(|time| time.as_secs() / 60)
}

fn near(value: Option<f64>, want: f64, within: f64) {
    let value = value.unwrap();
    assert!((value - want).abs() < within, "{value} is not {want}");
}

/// Its distance has no tenths, and its time is one minute less than five hours. What it says of the fuel for the way
/// does not go with that: 46.7 gallons at ten an hour last 4 hours and 40 minutes.
///
/// [2: TRP-022] [2: TRP-023] [2: TRP-024] [2: TRP-025] [2: TRP-026] [2: TRP-027]
#[test]
fn the_entries_of_the_picture_in_the_guide_give_its_figures() {
    let way = way(699.8);
    let trip = FIGURE.trip(&way, None, UTC);
    assert_eq!(minutes(trip.enroute), Some(4 * 60 + 59));
    assert_eq!(trip.distance, Some(699.8));
    let arrives = trip.arrival.unwrap().as_secs_f64() / 60.0;
    assert!((arrives - f64::from(10 * 60 + 5)).abs() < 0.5, "{arrives}");
    let fuel = FIGURE.fuel(&way);
    assert_eq!(fuel.efficiency, Some(14.0));
    assert_eq!(minutes(fuel.endurance), Some(5 * 60 + 18));
    near(fuel.required, 50.0, 0.05);
    near(fuel.remaining, 3.0, 0.05);
    assert_eq!(minutes(fuel.remaining_endurance), Some(18));
    near(fuel.range, 742.0, 1e-9);
}

/// What needs a value that is not there is not there either, and the rest is.
///
/// [2: TRP-015 invalid] [2: TRP-022 invalid] [2: TRP-023 invalid] [2: TRP-024 invalid] [2: TRP-027 invalid]
#[test]
fn a_missing_value_takes_with_it_only_what_needs_it() {
    let has = |inputs: Inputs, way: Way| {
        let (trip, fuel) = (inputs.trip(&way, None, UTC), inputs.fuel(&way));
        let of_trip = [
            trip.distance.is_some(),
            trip.enroute.is_some(),
            trip.arrival.is_some(),
        ];
        let of_fuel = [
            fuel.efficiency.is_some(),
            fuel.endurance.is_some(),
            fuel.required.is_some(),
            fuel.remaining.is_some(),
            fuel.remaining_endurance.is_some(),
            fuel.range.is_some(),
        ];
        (of_trip, of_fuel)
    };
    let all = way(100.0);
    assert_eq!(has(FIGURE, all), ([true; 3], [true; 6]));
    // An aircraft that stands never arrives.
    for ground_speed in [None, Some(0.0)] {
        let stands = Inputs {
            ground_speed,
            ..FIGURE
        };
        let is_told = ground_speed.is_some();
        assert_eq!(
            has(stands, all),
            (
                [true, false, false],
                [is_told, true, false, false, false, is_told]
            )
        );
    }
    let has_no_flow = Inputs {
        fuel_flow: None,
        ..FIGURE
    };
    assert_eq!(has(has_no_flow, all), ([true; 3], [false; 6]));
    let has_no_fuel = Inputs {
        fuel: None,
        ..FIGURE
    };
    assert_eq!(
        has(has_no_fuel, all),
        ([true; 3], [true, false, true, false, false, false])
    );
    let has_no_time = Inputs {
        departure: None,
        ..FIGURE
    };
    assert_eq!(has(has_no_time, all), ([true, true, false], [true; 6]));
    let leads_nowhere = Way::default();
    assert_eq!(
        has(FIGURE, leads_nowhere),
        ([false; 3], [true, true, false, false, false, true])
    );
}

/// [2: TRP-025 limit] [2: TRP-026 limit]
#[test]
fn where_the_fuel_is_not_enough_nothing_is_left() {
    let fuel = FIGURE.fuel(&way(2_000.0));
    near(fuel.required, 142.857, 1e-3);
    assert_eq!(fuel.remaining, Some(0.0));
    assert_eq!(fuel.remaining_endurance, None);
}

/// The time and the fuel at the end count what is flown before the way begins. How long the way takes does not.
///
/// [2: TRP-018] [2: TRP-024] [2: TRP-025] [2: TRP-026] [2: TRP-044]
#[test]
fn what_is_told_of_the_end_counts_the_way_before() {
    let leg = Way {
        before_nm: Some(280.0),
        ..way(70.0)
    };
    let trip = FIGURE.trip(&leg, None, UTC);
    assert_eq!(minutes(trip.enroute), Some(30));
    assert_eq!(minutes(trip.arrival), Some((5 + 2) * 60 + 5 + 30));
    let fuel = FIGURE.fuel(&leg);
    near(fuel.required, 25.0, 1e-9);
    near(fuel.remaining, 28.0, 1e-9);
    assert_eq!(minutes(fuel.remaining_endurance), Some(2 * 60 + 48));
    // Of a way that is not known whole nobody can say how long it takes.
    let has_a_gap = Way {
        before_nm: None,
        ..leg
    };
    let trip = FIGURE.trip(&has_a_gap, None, UTC);
    assert_eq!((minutes(trip.enroute), trip.arrival), (Some(30), None));
    let fuel = FIGURE.fuel(&has_a_gap);
    assert_eq!((fuel.required, fuel.remaining), (None, None));
}

/// The day at the end may be another one, by the clock of the crew too.
///
/// [2: TRP-016] [2: TRP-021]
#[test]
fn the_times_at_the_end_are_those_of_the_clock_that_is_set() {
    let late = Inputs {
        departure: Some(Duration::from_secs(22 * 3_600)),
        ..FIGURE
    };
    // On the equator on 21 March 2026 the sun rises about six and sets twelve hours later.
    let day_s = 1_774_051_200.0;
    let there = Way {
        to: Some(LatLon::new(0.0, 0.0)),
        ..way(560.0)
    };
    let zone = TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min: -6 * 60,
    };
    for (clock, arrives, [rises, sets]) in [(UTC, 2, [6, 18]), (zone, 20, [0, 12])] {
        let trip = late.trip(&there, Some(day_s), clock);
        assert_eq!(minutes(trip.arrival), Some(arrives * 60));
        for (told, hour) in trip.sun.into_iter().zip([rises, sets]) {
            let minutes = minutes(told).unwrap();
            assert!(
                minutes.abs_diff(hour * 60) < 15,
                "{minutes} is not {hour} h"
            );
        }
    }
    // Without a date nobody knows where the sun is.
    assert_eq!(late.trip(&there, None, UTC).sun, [None; 2]);
}

/// In the standard atmosphere the density altitude is the altitude, and a warm day adds about 120 feet for each degree.
///
/// [2: TRP-029]
#[test]
fn thin_air_and_the_speed_through_it() {
    let at = |still_c: f64| {
        let begun = Inputs {
            airspeed: Some(110.0),
            ..FIGURE
        };
        let temperature = begun.at_the_probe(Celsius(still_c));
        Inputs {
            temperature,
            ..begun
        }
    };
    let standard = at(-4.812).other();
    near(standard.density_altitude, 10_000.0, 5.0);
    // By the usual rule of 2 percent for each thousand feet it would be 132.
    near(standard.airspeed, 127.8, 0.3);
    let warm = at(15.188).other();
    near(warm.density_altitude, 12_250.0, 100.0);
    assert!(warm.airspeed > standard.airspeed);
    // At a lower pressure at sea level an altimeter that is not set again shows more than there is.
    let set = Inputs {
        setting: Some(AltimeterSetting::InchesOfMercury { hundredths: 2_892 }),
        ..at(-4.812)
    };
    let thin = set.other().density_altitude.unwrap() - 10_000.0;
    assert!((900.0..1_300.0).contains(&thin), "{thin}");
}

/// The flight warms the air at the probe: by two degrees at 110 knots and ten thousand feet.
#[test]
fn the_temperature_at_the_probe_is_that_of_still_air_and_the_flight() {
    let inputs = Inputs {
        airspeed: Some(110.0),
        ..FIGURE
    };
    near(inputs.at_the_probe(Celsius(-4.812)), -4.812 + 2.15, 0.1);
    let stands = Inputs {
        airspeed: Some(0.0),
        ..FIGURE
    };
    near(stands.at_the_probe(Celsius(15.0)), 15.0, 1e-9);
}

/// [2: TRP-029 invalid]
#[test]
fn without_one_of_its_four_values_the_air_is_not_known() {
    let all = Inputs {
        airspeed: Some(110.0),
        ..FIGURE
    };
    assert!(all.other().density_altitude.is_some() && all.other().airspeed.is_some());
    for lacks in [
        Inputs {
            airspeed: None,
            ..all
        },
        Inputs {
            altitude: None,
            ..all
        },
        Inputs {
            setting: None,
            ..all
        },
        Inputs {
            temperature: None,
            ..all
        },
        // Colder than anything can be.
        Inputs {
            temperature: Some(-280.0),
            ..all
        },
        // Beyond the layer for which the law is.
        Inputs {
            altitude: Some(60_000.0),
            ..all
        },
    ] {
        assert_eq!(lacks.other().density_altitude, None, "{lacks:?}");
    }
}

/// The page has no room for a hundred hours.
///
/// [2: TRP-044 limit]
#[test]
fn a_time_of_a_hundred_hours_is_not_told() {
    for (ground_speed, is_told) in [(1.0, false), (1.01, true)] {
        let slow = Inputs {
            ground_speed: Some(ground_speed),
            fuel_flow: Some(0.53 * ground_speed),
            ..FIGURE
        };
        assert_eq!(slow.trip(&way(100.0), None, UTC).enroute.is_some(), is_told);
        assert_eq!(slow.fuel(&way(100.0)).endurance.is_some(), is_told);
    }
}

/// Far to the north the sun rises minutes earlier each day in spring.
///
/// [2: TRP-021]
#[test]
fn the_sun_is_that_of_the_day_of_the_arrival() {
    let day_s = 1_774_051_200.0;
    let place = LatLon::new(65.0, 0.0);
    let late = Inputs {
        departure: Some(Duration::from_secs(22 * 3_600)),
        ..FIGURE
    };
    let there = Way {
        to: Some(place),
        ..way(560.0)
    };
    let of_day = |utc_s: f64| {
        let both = rise_and_set(place, utc_s).unwrap();
        both.map(|utc_s| (libm::fmod(utc_s, DAY_S) / 60.0) as u64)
    };
    let (that, next) = (of_day(day_s + 22.0 * HOUR_S), of_day(day_s + 26.0 * HOUR_S));
    assert_ne!(that, next);
    let told = late.trip(&there, Some(day_s), UTC).sun;
    assert_eq!(told.map(|time| minutes(time).unwrap()), next);
}

/// 28.92 inches are 979.3 hectopascals, and the third of one is nine feet.
///
/// [2: TRP-029]
#[test]
fn a_setting_in_the_other_unit_gives_the_same_air() {
    let at = |setting| {
        let inputs = Inputs {
            airspeed: Some(110.0),
            setting: Some(setting),
            ..FIGURE
        };
        inputs.other().density_altitude
    };
    let inches = at(AltimeterSetting::InchesOfMercury { hundredths: 2_892 });
    near(
        at(AltimeterSetting::Hectopascals { whole: 979 }),
        inches.unwrap(),
        20.0,
    );
}
