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
pub(super) fn there(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.add(high("KAAA", 0.0), numbers)?;
    plan.add(high("KBBB", 0.5), numbers)
}

/// Opens the window, chooses the compensated kind with 1200 feet and goes on to the temperature.
pub(super) const TO_THE_TEMPERATURE: [Act; 6] = [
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
pub(super) fn made(flight: &Flight) -> (Option<(String, Option<i8>)>, Option<u16>) {
    let compensated = shown(flight).compensated.unwrap();
    let air = compensated.air;
    let air = air.map(|air| (air.airport.as_str().to_owned(), air.celsius));
    (air, compensated.feet)
}

/// [2: PFD-195, PFD-197] [2: PFD-265]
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

/// The airport of an arrival or an approach comes before the last point. What was entered goes with the plan.
///
/// [2: PFD-265]
#[test]
fn the_destination_of_the_plan_comes_first() {
    let mut flight = Flight::new(&[&there]);
    let to = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_destination(Some(PlanEnd::at(high("KEND", 2.0))), numbers)
    };
    flight.deck.counted.plan.change(&to).unwrap();
    flight.work(&TO_THE_TEMPERATURE);
    flight.work(&[Act::SmallFms(-29)]);
    let air = |flight: &Flight| made(flight).0.unwrap();
    assert_eq!(air(&flight), ("KEND".to_owned(), Some(-29)));
    flight.deck.counted.plan.clear();
    flight.deck.counted.plan.change(&to).unwrap();
    flight.step();
    assert_eq!(air(&flight), ("KEND".to_owned(), None));
}

/// A point behind the airport changes nothing on the way down, and the warning still comes.
///
/// [2: PFD-265]
#[test]
fn a_point_behind_the_airport_takes_no_warning_away() {
    let mut flight = Flight::new(&[&there]);
    flight.says.altitude_ft = Some(3_000.0);
    flight.work(&TO_THE_TEMPERATURE);
    flight.work(&[Act::SmallFms(-29)]);
    flight.says.altitude_ft = Some(1_400.0);
    flight.step();
    let more = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(fix("FIX", 1.0), numbers);
    flight.deck.counted.plan.change(&more).unwrap();
    flight.work(&[Act::SmallFms(-1)]);
    let at = Some(("KBBB".to_owned(), Some(-30)));
    assert_eq!((made(&flight).0, shown(&flight).stage), (at, Stage::Set));
    flight.says.altitude_ft = Some(1_250.0);
    flight.step();
    assert_eq!(shown(&flight).stage, Stage::Reached);
}

/// An airport that a plan begins with is not its end.
///
/// [2: PFD-265 invalid]
#[test]
fn a_plan_that_ends_at_no_airport_has_no_temperature() {
    let to_a_fix =
        |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(fix("FIX", 1.0), numbers);
    let from = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(high("KAAA", 0.0), numbers);
    let plans: [&[Change<'_>]; 2] = [&[], &[&from, &to_a_fix]];
    for plan in plans {
        let mut flight = Flight::new(plan);
        flight.work(&TO_THE_TEMPERATURE);
        flight.work(&[Act::SmallFms(-29)]);
        assert_eq!(made(&flight), (None, None));
    }
}

/// So it is when the crew flies direct to it without a plan.
///
/// [2: PFD-265]
#[test]
fn the_one_airport_of_a_plan_is_its_end() {
    let to = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(high("KAAA", 0.5), numbers);
    let mut flight = Flight::new(&[&to]);
    flight.work(&TO_THE_TEMPERATURE);
    flight.work(&[Act::SmallFms(-29)]);
    let at = Some(("KAAA".to_owned(), Some(-29)));
    assert_eq!(made(&flight), (at, Some(1_295)));
}

/// [2: PFD-193] [2: PFD-265]
#[test]
fn a_temperature_that_is_entered_low_down_is_told_at_once() {
    let mut flight = Flight::new(&[&there]);
    flight.says.altitude_ft = Some(3_000.0);
    flight.work(&TO_THE_TEMPERATURE);
    flight.says.altitude_ft = Some(1_290.0);
    flight.step();
    assert_eq!(shown(&flight).stage, Stage::Set);
    flight.work(&[Act::SmallFms(-29)]);
    assert_eq!(made(&flight).1, Some(1_295));
    assert_eq!(shown(&flight).stage, Stage::Reached);
}
