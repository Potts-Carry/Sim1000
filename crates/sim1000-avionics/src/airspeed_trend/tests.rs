// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Range, Reading, Readings};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use std::vec::Vec;

use super::*;
use crate::deck::Deck;

fn at(millis: u64) -> Time {
    Time::from_micros(millis.saturating_mul(1_000))
}

/// What an air data unit says at that time.
fn air(kind: UnitKind, number: u8, millis: u64, knots: Option<f64>) -> Message<AirData> {
    let range = Range::new(0.0, 400.0).unwrap();
    let airspeed = knots.map_or(Reading::no_data(), |knots| Reading::measured(knots, range));
    let air = AirData {
        airspeed,
        ..AirData::default()
    };
    Message::measured(at(millis), kind, number, air)
}

/// What the display shows after each step of 20 ms at which `said` speaks.
fn shown(steps: u64, said: impl Fn(u64) -> Vec<Message<AirData>>) -> Vec<Option<f64>> {
    let mut deck = Deck::default();
    let events = Events::new();
    let mut out = Vec::new();
    for step in 0..=steps {
        let millis = step.saturating_mul(20);
        let air = said(millis);
        let readings = Readings {
            air: &air,
            ..Readings::NONE
        };
        let handed = HandedOver::new(events.last(), &readings);
        deck.step(at(millis), handed, &[], &EmptyNavDb).unwrap();
        let flight = deck.flight_display().unwrap();
        out.push(flight.unit.shown().airspeed_trend.map(|knots| knots.0));
    }
    out
}

/// A speed that changes by so much in a second, from 100 kt.
fn changing(by: f64) -> impl Fn(u64) -> Option<f64> {
    move |millis| Some(100.0 + by * millis as f64 / 1_000.0)
}

/// [2: PFD-018 normal]
#[test]
fn it_tells_the_airspeed_of_six_seconds_later() {
    for by in [2.0, -1.5] {
        let speed = changing(by);
        let told = shown(100, |millis| {
            let others = [
                air(UnitKind::Standby, 1, millis, Some(50.0)),
                air(
                    UnitKind::AirData,
                    2,
                    millis,
                    Some(300.0 - millis as f64 / 50.0),
                ),
            ];
            let its = air(UnitKind::AirData, 1, millis, speed(millis));
            others.into_iter().chain([its]).collect()
        });
        // Smoothed over a second it is known after one.
        assert!(told[..50].iter().all(Option::is_none));
        for trend in &told[50..] {
            assert!((trend.unwrap() - by * 6.0).abs() < 1e-6, "{trend:?}");
        }
    }
}

/// [2: PFD-020 normal] [2: PFD-250]
#[test]
fn there_is_none_at_a_constant_speed() {
    let last = |by: f64| {
        let speed = changing(by);
        let told = shown(100, |millis| {
            std::vec![air(UnitKind::AirData, 1, millis, speed(millis))]
        });
        told[100]
    };
    assert_eq!(last(0.0), None);
    // A knot in six seconds is the least.
    for sign in [-1.0, 1.0] {
        assert_eq!(last(sign * 0.99 / 6.0), None);
        assert!(last(sign * 1.01 / 6.0).is_some());
    }
}

/// [2: PFD-020 invalid] [2: PFD-020 failure]
#[test]
fn without_the_airspeed_it_goes_and_begins_anew() {
    let speed = changing(2.0);
    for lost in [
        Vec::new(),
        std::vec![air(UnitKind::AirData, 1, 2_020, None)],
    ] {
        let told = shown(160, |millis| {
            if millis == 2_020 {
                return lost.clone();
            }
            std::vec![air(UnitKind::AirData, 1, millis, speed(millis))]
        });
        assert!(told[100].is_some());
        // It is heard again from 2040 ms on, and known a second after that.
        assert!(told[101..152].iter().all(Option::is_none));
        assert!(told[152].is_some());
    }
}
