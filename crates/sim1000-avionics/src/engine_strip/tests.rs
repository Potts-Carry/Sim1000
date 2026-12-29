// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::cause::FaultKind;
use avionics_base::readings::{Bus, Range, Report};
use std::vec::Vec;

use super::*;

/// An instant in the bright half of a flash, and one in the dark half.
const BRIGHT: Time = Time::from_micros(2_100_000);
const DARK: Time = Time::from_micros(2_600_000);

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

fn number(of: u8) -> NonZeroU8 {
    NonZeroU8::new(of).unwrap()
}

fn says<T>(body: T) -> Message<T> {
    Message::measured(BRIGHT, UnitKind::EngineInterface, 1, body)
}

/// What the units say.
#[derive(Clone)]
struct Told {
    engine: Engine,
    exhausts: Vec<(u8, f64)>,
    pounds: [f64; 2],
    amperes: [f64; 2],
    faults: Vec<Message<Report>>,
}

/// An engine that turns, with every value in a green band or none.
fn normal() -> Told {
    Told {
        engine: Engine {
            speed: is(2_200.0),
            fuel_flow: is(60.0),
            oil_pressure: is(70.0),
            oil_temperature: is(80.0),
            ..Engine::of(FIRST)
        },
        exhausts: [(1, 700.0), (2, 710.0), (3, 720.0), (4, 690.0)].to_vec(),
        pounds: [90.0, 60.0],
        amperes: [11.0, -3.0],
        faults: Vec::new(),
    }
}

/// What `strip` shows of a new engine with a totalizer that was reset.
fn read(strip: &mut EngineStrip, now: Time, readings: &Readings<'_>) {
    let new = (Duration::ZERO, &Totalizer::default());
    strip.read(now, readings, new).unwrap();
}

impl Told {
    fn at(&self, now: Time) -> EngineStrip {
        let mut strip = EngineStrip::default();
        self.with(|readings| read(&mut strip, now, readings));
        strip
    }

    fn with<R>(&self, then: impl FnOnce(&Readings<'_>) -> R) -> R {
        let cylinder = |&(cylinder, exhaust): &(u8, f64)| {
            let its = Cylinder::of(FIRST, number(cylinder));
            says(Cylinder {
                exhaust: is(exhaust),
                ..its
            })
        };
        let tank = |(tank, pounds)| {
            let its = Tank::of(number(tank));
            says(Tank {
                fuel: is(pounds),
                ..its
            })
        };
        let battery = |(battery, amperes)| {
            let its = Battery::of(number(battery));
            says(Battery {
                current: is(amperes),
                ..its
            })
        };
        let bus = |(number, volts)| {
            let bus = Bus {
                volts: is(volts),
                ..Bus::default()
            };
            Message::measured(BRIGHT, UnitKind::Bus, number, bus)
        };
        // Another engine and another unit speak first, and are not heard.
        let mut cylinders = Vec::from([says(Cylinder {
            exhaust: is(999.0),
            ..Cylinder::of(number(2), FIRST)
        })]);
        cylinders.extend(self.exhausts.iter().map(cylinder));
        let elsewhere = Engine {
            speed: is(1_234.0),
            ..Engine::of(FIRST)
        };
        then(&Readings {
            engines: &[
                Message::measured(BRIGHT, UnitKind::Bus, 1, elsewhere),
                says(self.engine),
            ],
            cylinders: &cylinders,
            // The second one comes first: what counts is the number that it says.
            tanks: &[(2, self.pounds[1]), (1, self.pounds[0])].map(tank),
            batteries: &[(2, self.amperes[1]), (1, self.amperes[0])].map(battery),
            buses: &[(1, 28.0), (2, 27.5)].map(bus),
            faults: &self.faults,
            ..Readings::NONE
        })
    }
}

fn near(shown: Pointer, value: f32) -> bool {
    shown.at.is_some_and(|at| (at - value).abs() < 0.01)
}

/// [2: EIS-014 normal] [2: EIS-015 normal] [2: EIS-016 normal] [2: EIS-017 normal] [2: EIS-022 normal]
#[test]
fn each_value_comes_in_the_unit_of_its_gauge() {
    let shown = normal().at(BRIGHT);
    assert!(near(shown.speed, 2_200.0));
    assert!(near(shown.fuel_flow, 10.0));
    assert!(near(shown.oil_pressure, 70.0));
    assert!(near(shown.oil_temperature, 176.0));
    let [left, right] = shown.fuel;
    assert!(near(left, 15.0) && near(right, 10.0), "{:?}", shown.fuel);
}

/// [2: EIS-024 normal] [2: EIS-025 normal]
#[test]
fn the_main_bus_and_battery_come_first() {
    let shown = normal().at(BRIGHT);
    assert_eq!(shown.volts, [Some(28.0), Some(27.5)]);
    assert_eq!(shown.amperes, [Some(11.0), Some(-3.0)]);
}

/// [2: EIS-018 normal]
#[test]
fn the_exhaust_gauge_has_the_hottest_cylinder() {
    let mut told = normal();
    let hottest = |told: &Told| told.at(BRIGHT).exhaust.map(|hot| hot.cylinder.get());
    assert_eq!(hottest(&told), Some(3));
    let hot = told.at(BRIGHT).exhaust.unwrap();
    assert!((hot.fahrenheit - 1_328.0).abs() < 0.01);
    // One without a sensor that works is passed over, and one that this engine has not, too.
    told.exhausts = [(1, 700.0), (2, 710.0), (5, 900.0)].to_vec();
    assert_eq!(hottest(&told), Some(2));
    // The first of two that are as hot.
    told.exhausts = [(4, 700.0), (2, 700.0)].to_vec();
    assert_eq!(hottest(&told), Some(2));
    told.exhausts.clear();
    assert_eq!(hottest(&told), None);
}

/// [2: EIS-004 limit]
#[test]
fn a_value_in_a_band_of_caution_or_warning_flashes() {
    let with = |change: fn(&mut Told)| {
        let mut told = normal();
        change(&mut told);
        let [bright, dark] = [BRIGHT, DARK].map(|now| told.at(now));
        let all = |strip: EngineStrip| {
            let [left, right] = strip.fuel;
            let EngineStrip {
                speed,
                fuel_flow,
                oil_pressure,
                oil_temperature,
                ..
            } = strip;
            [speed, fuel_flow, oil_pressure, oil_temperature, left, right]
        };
        assert!(all(bright).iter().all(|pointer| !pointer.is_dark));
        all(dark).map(|pointer| pointer.is_dark)
    };
    let of = |number: usize| core::array::from_fn(|index| index == number);
    assert_eq!(with(|_| {}), [false; 6]);
    // Both ends of a band belong to it.
    assert_eq!(with(|told| told.engine.speed = is(2_699.0)), [false; 6]);
    assert_eq!(with(|told| told.engine.speed = is(2_700.0)), of(0));
    // Beyond the scale as well.
    assert_eq!(with(|told| told.engine.speed = is(3_400.0)), of(0));
    // No band is no alarm: fuel flow has none above 12, oil pressure none between 20 and 50.
    assert_eq!(with(|told| told.engine.fuel_flow = is(110.0)), [false; 6]);
    assert_eq!(with(|told| told.engine.oil_pressure = is(21.0)), [false; 6]);
    assert_eq!(with(|told| told.engine.oil_pressure = is(20.0)), of(2));
    assert_eq!(with(|told| told.engine.oil_pressure = is(116.0)), of(2));
    assert_eq!(with(|told| told.engine.oil_temperature = is(120.0)), of(3));
    assert_eq!(with(|told| told.pounds[0] = 29.0), of(4));
    assert_eq!(with(|told| told.pounds[1] = 0.0), of(5));
}

/// [2: EIS-044 limit] [2: EIS-078]
#[test]
fn a_caution_or_warning_is_one_in_both_halves_of_its_flashing() {
    let alarming = |told: &Told| [BRIGHT, DARK].map(|now| told.at(now).is_alarming);
    let mut told = normal();
    assert_eq!(alarming(&told), [false; 2]);
    told.pounds[1] = 0.0;
    assert_eq!(alarming(&told), [true; 2]);
    told = normal();
    told.engine.speed = is(2_800.0);
    assert_eq!(alarming(&told), [true; 2]);
}

/// [2: EIS-041 normal] [2: EIS-073]
#[test]
fn each_cylinder_has_its_exhaust_and_its_head() {
    let [first, second, fourth] = [1, 2, 4].map(|cylinder| {
        let own = f64::from(cylinder);
        says(Cylinder {
            exhaust: is(700.0 + own),
            head: is(200.0 + own),
            ..Cylinder::of(FIRST, number(cylinder))
        })
    });
    let other = says(Cylinder {
        head: is(1.0),
        ..Cylinder::of(number(2), FIRST)
    });
    let readings = Readings {
        cylinders: &[other, fourth, second, first],
        ..Readings::NONE
    };
    let all = cylinders(&readings, BRIGHT);
    let heat = |own: f32| CylinderHeat {
        exhaust: Some((700.0 + own) * 1.8 + 32.0),
        head: Some((200.0 + own) * 1.8 + 32.0),
    };
    let wanted = [heat(1.0), heat(2.0), CylinderHeat::default(), heat(4.0)];
    for (shown, wanted) in all.iter().zip(wanted) {
        for (shown, wanted) in [(shown.exhaust, wanted.exhaust), (shown.head, wanted.head)] {
            assert_eq!(shown.is_some(), wanted.is_some());
            assert!((shown.unwrap_or_default() - wanted.unwrap_or_default()).abs() < 0.01);
        }
    }
}

/// [2: EIS-005 invalid]
#[test]
fn what_is_not_told_is_not_known() {
    let mut nothing = EngineStrip::default();
    read(&mut nothing, BRIGHT, &Readings::NONE);
    assert_eq!(nothing, EngineStrip::default());
    let mut told = normal();
    told.engine.oil_pressure = Reading::failed(Failure::Told);
    let shown = told.at(DARK);
    assert_eq!(shown.oil_pressure, Pointer::default());
    assert!(near(shown.speed, 2_200.0));
}

/// [2: EIS-024 failure]
#[test]
fn the_volts_are_lost_with_the_unit_that_hears_the_sensors() {
    let mut told = normal();
    let fault = |fault| {
        says(Report {
            fault: Reading::told(fault),
        })
    };
    told.faults = [fault(FaultKind::Temperature)].to_vec();
    assert_eq!(told.at(BRIGHT).volts, [Some(28.0), Some(27.5)]);
    told.faults = [fault(FaultKind::Hardware)].to_vec();
    assert_eq!(told.at(BRIGHT).volts, [None; 2]);
    // The bus still speaks, and the unit has been silent for long.
    let late = BRIGHT.after(Duration::from_secs(60));
    let bus = Bus {
        volts: is(28.0),
        ..Bus::default()
    };
    let buses = [1, 2].map(|number| Message::measured(late, UnitKind::Bus, number, bus));
    normal().with(|readings| {
        let readings = Readings {
            buses: &buses,
            ..*readings
        };
        assert_eq!(volts(&readings, late), [None; 2]);
    });
}

/// [2: EIS-023 normal]
#[test]
fn an_engine_ages_while_it_turns() {
    let hour = Duration::from_secs(3_600);
    let after = BRIGHT.after(Duration::from_millis(20));
    let aged = |speed| {
        let mut told = normal();
        told.engine.speed = speed;
        told.with(|readings| aged(hour, BRIGHT, after, readings))
    };
    assert_eq!(aged(is(700.0)), hour + Duration::from_millis(20));
    assert_eq!(aged(is(0.0)), hour);
    assert_eq!(aged(Reading::no_data()), hour);
}

/// [2: EIS-020, EIS-021, EIS-049] [2: EIS-070 invalid]
#[test]
fn the_totalizer_counts_the_flow_and_is_not_known_without_it() {
    let mut told = normal();
    let mut counted = Counted::default();
    counted.fuel.enter(crate::totalizer::Entry::Set(35.0));
    // 60 pounds an hour are ten gallons; readings last less than that, so the clock goes on by a little.
    let last = BRIGHT.after(Duration::from_millis(36));
    let shown = |told: &Told, counted: &mut Counted| {
        told.with(|readings| {
            counted.count(BRIGHT, last, readings);
            let mut strip = EngineStrip::default();
            let its = (Duration::ZERO, &counted.fuel);
            strip.read(last, readings, its).unwrap();
            strip.totalizer
        })
    };
    let went = 10.0 * 0.036 / 3_600.0;
    let [used, left] = shown(&told, &mut counted).unwrap();
    assert!((used - went as f32).abs() < 1e-7 && (left - 35.0).abs() < 1e-3);
    assert!((counted.fuel.remaining() - (35.0 - went)).abs() < 1e-12);
    told.engine.fuel_flow = Reading::no_data();
    let before = counted.fuel;
    assert_eq!(shown(&told, &mut counted), None);
    assert_eq!(counted.fuel, before);
}
