// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude that is corrected for the temperature at the airport where the plan ends.

use super::*;
use crate::minimum_altitude::{MinimumAltitude, Stage};

/// An airport 655.4 feet high on the equator.
fn high(ident: &str, east: f64) -> NavPoint {
    let there = LatLon::new(0.0, east);
    let mut airport = NavPoint::new(Ident::new(ident).unwrap(), PointKind::Airport, there);
    airport.elevation_ft = Some(655.4);
    airport
}

/// From KAAA to KBBB, both points of the way itself.
fn there(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.add(high("KAAA", 0.0), numbers)?;
    plan.add(high("KBBB", 0.5), numbers)
}

/// Opens the window, chooses the compensated kind with 1200 feet and goes on to the temperature.
const TO_THE_TEMPERATURE: [Act; 6] = [
    Act::Softkey(10),
    Act::LargeFms(8),
    Act::SmallFms(2),
    Act::Enter,
    Act::SmallFms(120),
    Act::Enter,
];

fn shown(flight: &Flight) -> MinimumAltitude {
    let settings = flight.deck.flight_display().unwrap().unit.shown().settings;
    settings.minimum.unwrap()
}

/// The airport of the temperature and that itself, and the altitude.
fn made(flight: &Flight) -> (Option<(String, Option<i8>)>, Option<u16>) {
    let compensated = shown(flight).compensated.unwrap();
    let air = compensated.air;
    let air = air.map(|air| (air.airport.as_str().to_owned(), air.celsius));
    (air, compensated.feet)
}

/// [2: PFD-195, PFD-197] [2: PFD-188] [2: PFD-265]
#[test]
fn the_crew_enters_the_temperature_at_the_destination() {
    let mut flight = Flight::new(&[&there]);
    flight.says.altitude_ft = Some(3_000.0);
    flight.work(&TO_THE_TEMPERATURE);
    let at = |ident: &str, celsius| Some((ident.to_owned(), celsius));
    assert_eq!(made(&flight), (at("KBBB", None), None));
    flight.work(&[Act::SmallFms(-29)]);
    assert_eq!(made(&flight), (at("KBBB", Some(-29)), Some(1_295)));
    assert_eq!(
        (shown(&flight).feet, shown(&flight).stage),
        (1_200, Stage::Set)
    );
    flight.says.altitude_ft = Some(1_290.0);
    flight.step();
    assert_eq!(shown(&flight).stage, Stage::Reached);
    // The knob for the selected altitude stops there too, on its way from 1300 feet down.
    flight.work(&[Act::SmallAltitude(-1)]);
    let selected = flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .selected_altitude;
    assert_eq!(selected.feet, Some(1_295));
}

/// [2: PFD-265]
#[test]
fn at_another_destination_the_temperature_is_not_known() {
    let mut flight = Flight::new(&[&there]);
    flight.work(&TO_THE_TEMPERATURE);
    flight.work(&[Act::SmallFms(-29)]);
    let further =
        |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(high("KCCC", 1.0), numbers);
    flight.deck.counted.plan.change(&further).unwrap();
    flight.step();
    let (air, feet) = made(&flight);
    assert_eq!((air, feet), (Some(("KCCC".to_owned(), None)), None));
}

/// [2: PFD-265 invalid]
#[test]
fn a_plan_that_ends_at_no_airport_has_no_temperature() {
    let to_a_fix =
        |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(fix("FIX", 1.0), numbers);
    let plans: [&[Change<'_>]; 2] = [&[], &[&there, &to_a_fix]];
    for plan in plans {
        let mut flight = Flight::new(plan);
        flight.work(&TO_THE_TEMPERATURE);
        flight.work(&[Act::SmallFms(-29)]);
        assert_eq!(made(&flight), (None, None));
    }
}
