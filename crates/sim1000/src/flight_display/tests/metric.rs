// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! End-to-end checks for installation height units driven through `Deck::step` and rendered by `FlightFace`.

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    self, AirData, Feet, FeetPerMinute, Message, Range, Reading, Readings, UnitKind, Volts,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use crate::colours::{self, CYAN, WHITE};
use crate::seen::{Seen, areas, instrument, lines, words};

const FEET_PER_METER: f64 = 1.0 / 0.3048;
const FEET_PER_MPS: f64 = 60.0 / 0.3048;

struct Rig {
    deck: Box<Deck>,
    now: Time,
}

impl Rig {
    fn new(unit: HeightUnit) -> Self {
        let mut deck = Box::<Deck>::default();
        deck.set_height_unit(unit);
        Self {
            deck,
            now: Time::START,
        }
    }

    fn step(&mut self, altitude_ft: f64, vs_fpm: f64, supply_v: f64, acts: &[Act]) {
        self.now = self.now.after(STEP);
        let air = [Message::measured(
            self.now,
            UnitKind::AirData,
            1,
            AirData {
                pressure_altitude: Reading::measured(
                    altitude_ft,
                    Range::new(-2_000.0, 50_000.0).unwrap(),
                ),
                vertical_speed: Reading::measured(vs_fpm, Range::new(-20_000.0, 20_000.0).unwrap()),
                ..AirData::default()
            },
        )];
        let displays = [Message::measured(
            self.now,
            UnitKind::Display,
            Display::Flight.number(),
            readings::Display {
                supply: Reading::measured(supply_v, Range::<Volts>::new(0.0, 60.0).unwrap()),
                ..readings::Display::default()
            },
        )];
        let readings = Readings {
            air: &air,
            displays: &displays,
            ..Readings::NONE
        };
        let hands: Vec<_> = acts
            .iter()
            .map(|&act| Hand {
                on: Display::Flight,
                act,
            })
            .collect();
        let handed = HandedOver::new(Events::new().last(), &readings);
        self.deck
            .step(self.now, handed, &hands, &EmptyNavDb)
            .unwrap();
    }

    fn shown(&self) -> FlightDisplay {
        *self.deck.flight_display().unwrap().unit.shown()
    }
}

fn alt_ticks(seen: &[Seen], long: f32, now: f32, view: f32) -> Vec<f32> {
    let mut out: Vec<f32> = lines(seen, WHITE, 2.0)
        .into_iter()
        .filter(|[a, b]| ((a[0] - b[0]).abs() - long).abs() < 0.1)
        .map(|[a, _]| (now + (285.0 - a[1]) * view / 340.0).round())
        .collect();
    out.sort_by(f32::total_cmp);
    out
}

fn vs_ticks(seen: &[Seen], long: f32) -> Vec<f32> {
    let mut out: Vec<f32> = lines(seen, WHITE, 1.6)
        .into_iter()
        .filter(|[a, b]| (b[0] - a[0] - long).abs() < 0.1)
        .map(|[a, _]| ((285.0 - a[1]) * 2_000.0 / 134.6).round())
        .collect();
    out.sort_by(f32::total_cmp);
    out
}

fn vs_figures(seen: &[Seen]) -> (Option<String>, Vec<String>) {
    let mut all = words(seen, WHITE);
    all.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
    let (inside, scale): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, [x, _])| *x > 850.0);
    (
        inside.into_iter().next().map(|(word, _)| word),
        scale.into_iter().map(|(word, _)| word).collect(),
    )
}

fn vs_tip(seen: &[Seen]) -> f32 {
    let pointers = areas(seen, colours::POINTER);
    assert_eq!(pointers.len(), 1);
    285.0 - pointers[0][0][1]
}

/// [2: PFD-031, PFD-033, PFD-034 normal]
#[test]
fn deck_height_unit_drives_altimeter_tape_and_persists_across_power_cycle() {
    for (unit, altitude_ft, name, view, want_long) in [
        (
            HeightUnit::Feet,
            10_000.0,
            "FEET",
            600.0,
            vec![
                9_700.0, 9_800.0, 9_900.0, 10_000.0, 10_100.0, 10_200.0, 10_300.0,
            ],
        ),
        (
            HeightUnit::Meters,
            1_620.0 * FEET_PER_METER,
            "METERS",
            180.0,
            vec![1_550.0, 1_600.0, 1_650.0, 1_700.0],
        ),
    ] {
        let mut rig = Rig::new(unit);
        rig.step(altitude_ft, 0.0, 28.0, &[]);
        rig.step(altitude_ft, 0.0, 0.0, &[]);
        assert!(rig.deck.flight_display().is_none());
        rig.step(altitude_ft, 0.0, 28.0, &[]);
        let shown = rig.shown();
        assert_eq!(shown.height_unit, unit);
        let seen = instrument(&shown, 3);
        let now = if unit == HeightUnit::Meters {
            1_620.0
        } else {
            10_000.0
        };
        assert_eq!(alt_ticks(&seen, 15.0, now, view), want_long);
        let unit_words = words(&seen, CYAN);
        let (_, [_, y]) = unit_words.iter().find(|(word, _)| word == name).unwrap();
        assert!((430.0..455.0).contains(y), "{name}: {y}");
        if unit == HeightUnit::Meters {
            let short = alt_ticks(&seen, 8.0, 1_620.0, 180.0);
            assert_eq!(short.first(), Some(&1_530.0));
            assert_eq!(short.last(), Some(&1_710.0));
            assert!(short.iter().all(|v| v % 10.0 == 0.0 && v % 50.0 != 0.0));
        }
    }
}

/// [2: PFD-039]
#[test]
fn metric_deck_steps_selected_altitude_by_five_hundred_and_fifty_meters() {
    let mut rig = Rig::new(HeightUnit::Meters);
    rig.step(1_000.0 * FEET_PER_METER, 0.0, 28.0, &[]);
    rig.step(
        1_000.0 * FEET_PER_METER,
        0.0,
        28.0,
        &[Act::LargeAltitude(1)],
    );
    let meters = |rig: &Rig| {
        let Feet(feet) = Feet(f64::from(rig.shown().selected_altitude.feet.unwrap()));
        (feet * 0.3048).round() as i32
    };
    assert_eq!(meters(&rig), 1_500);
    rig.step(
        1_000.0 * FEET_PER_METER,
        0.0,
        28.0,
        &[Act::SmallAltitude(1)],
    );
    assert_eq!(meters(&rig), 1_550);
}

/// [2: PFD-055 normal]
#[test]
fn deck_height_unit_drives_vertical_speed_scale() {
    for (unit, want_labels) in [
        (HeightUnit::Feet, ["2", "1", "1", "2"]),
        (HeightUnit::Meters, ["10", "5", "5", "10"]),
    ] {
        let mut rig = Rig::new(unit);
        rig.step(5_000.0, 0.0, 28.0, &[]);
        let seen = instrument(&rig.shown(), 4);
        assert_eq!(
            vs_ticks(&seen, 14.5),
            [-2_000.0, -1_000.0, 1_000.0, 2_000.0]
        );
        assert_eq!(vs_ticks(&seen, 9.5), [-1_500.0, -500.0, 500.0, 1_500.0]);
        assert_eq!(vs_figures(&seen).1, want_labels);
    }
}

/// [2: PFD-056 limit]
#[test]
fn deck_vertical_speed_shows_figures_only_above_threshold() {
    let mut feet = Rig::new(HeightUnit::Feet);
    feet.step(5_000.0, 100.0, 28.0, &[]);
    assert_eq!(vs_figures(&instrument(&feet.shown(), 4)).0, None);
    feet.step(5_000.0, 100.5, 28.0, &[]);
    assert_eq!(
        vs_figures(&instrument(&feet.shown(), 4)).0.as_deref(),
        Some("100")
    );
    let mut meters = Rig::new(HeightUnit::Meters);
    meters.step(5_000.0, 0.49 * FEET_PER_MPS, 28.0, &[]);
    assert_eq!(vs_figures(&instrument(&meters.shown(), 4)).0, None);
    meters.step(5_000.0, -0.61 * FEET_PER_MPS, 28.0, &[]);
    assert_eq!(
        vs_figures(&instrument(&meters.shown(), 4)).0.as_deref(),
        Some("-0.6")
    );
    let _: Reading<FeetPerMinute> = meters.shown().vertical_speed;
}

/// [2: PFD-057 limit]
#[test]
fn deck_vertical_speed_clamps_pointer_beyond_scale_and_keeps_figure() {
    let mut feet = Rig::new(HeightUnit::Feet);
    feet.step(5_000.0, 3_400.0, 28.0, &[]);
    let seen = instrument(&feet.shown(), 4);
    assert!((vs_tip(&seen) - 134.6).abs() < 0.1);
    assert_eq!(vs_figures(&seen).0.as_deref(), Some("3400"));

    let mut meters = Rig::new(HeightUnit::Meters);
    meters.step(5_000.0, 12.5 * FEET_PER_MPS, 28.0, &[]);
    let seen = instrument(&meters.shown(), 4);
    assert!((vs_tip(&seen) - 134.6).abs() < 0.1);
    assert_eq!(vs_figures(&seen).0.as_deref(), Some("12.5"));
}
