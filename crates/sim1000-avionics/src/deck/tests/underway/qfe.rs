// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altimeter for heights above a field: how it is set, and by what each altitude goes then. The fields here
//! lie far from the height of the sea, above and below it.

mod altitudes;

use avionics_plan::{EndRunway, PlanCommand};

use super::altitude_without_pfd::{BOTH, DARK, NEITHER, hand, inches, step};
use super::*;
use crate::flight_display::FlightDisplay;
use crate::flight_plan::tests::with_a_runway;
use crate::setup::{Qfe, QfeMode, QfeReference, Setup};
use crate::setup_page::Field;

/// A field 2,000 feet above the sea and one 1,000 feet below it, with the pressure there on a day like the standard
/// atmosphere.
const HIGH: (i16, AltimeterSetting) = (2_000, inches(2_782));
const LOW: (i16, AltimeterSetting) = (-1_000, inches(3_102));
const SEA: AltimeterSetting = inches(2_992);

const fn select(setting: AltimeterSetting) -> Act {
    Act::SelectAltimeter(setting)
}

fn left(flight: &Flight) -> FlightDisplay {
    *flight.deck.flight_display().unwrap().unit.shown()
}

fn set(flight: &Flight) -> Qfe {
    flight.deck.setup().qfe
}

/// Enters this elevation on the page, which has none yet. The cursor goes on to the switch by itself.
fn enter(flight: &mut Flight, feet: i16) {
    if flight.right().title != "System Setup 1" {
        flight.open_setup();
    }
    flight.go_to(Field::QfeReference);
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.field(), Some(Field::QfeElevation));
    // Two clicks begin with noughts. Before the first figure is the sign.
    flight.set_up(&[Act::SmallFms(1), Act::SmallFms(-1), Act::LargeFms(-1)]);
    flight.set_up(&[Act::SmallFms(i8::from(feet < 0))]);
    for figure in std::format!("{:04}", feet.unsigned_abs()).chars() {
        let figure = i8::try_from(figure.to_digit(10).unwrap()).unwrap();
        flight.set_up(&[Act::LargeFms(1), Act::SmallFms(figure)]);
    }
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.field(), Some(Field::Qfe));
}

/// The same, and switches it on.
pub(super) fn switch_on(flight: &mut Flight, feet: i16) {
    enter(flight, feet);
    flight.set_up(&[Act::SmallFms(1)]);
    assert!(set(flight).is_on);
}

/// Chooses this reference, so many clicks further, and confirms it.
fn refer(flight: &mut Flight, clicks: i8) {
    flight.go_to(Field::QfeReference);
    flight.set_up(&[Act::SmallFms(clicks), Act::Enter]);
}

/// [2: PFD-047]
#[test]
fn by_the_pressure_of_a_field_the_altimeter_shows_heights_above_it() {
    for (elevation_ft, pressure) in [HIGH, LOW] {
        let mut flight = Flight::new(&[]);
        flight.work(&[select(pressure)]);
        switch_on(&mut flight, elevation_ft);
        assert_eq!(left(&flight).settings.qfe, Some(QfeMode::Active));
        for height in [0.0, 150.0, 1_500.0, 3_000.0] {
            let at = f64::from(elevation_ft) + height;
            flight.says.altitude_ft = Some(at);
            flight.step();
            let shown = left(&flight).altitude.valid().unwrap().0;
            // The law for altimeter settings is not exact far from the standard pressure.
            assert!((shown - height).abs() < 30.0, "{at}: {shown}");
        }
    }
}

/// [2: PFD-048, PFD-054]
#[test]
fn it_is_armed_by_the_standard_setting_and_active_with_another_one() {
    let mode = |flight: &Flight| left(flight).settings.qfe;
    let mut flight = Flight::new(&[]);
    flight.work(&[select(AltimeterSetting::Standard)]);
    assert_eq!(mode(&flight), None);
    switch_on(&mut flight, HIGH.0);
    assert_eq!(mode(&flight), Some(QfeMode::Armed));
    // The same key again changes no setting.
    flight.work(&[select(AltimeterSetting::Standard)]);
    assert_eq!(mode(&flight), Some(QfeMode::Armed));
    // One click of the knob is another setting, on either display.
    for on in Display::ALL {
        let mut deck = copy_of(&flight.deck);
        core::mem::swap(&mut flight.deck, &mut deck);
        flight.work_on(on, &[Act::AltimeterSetting(1)]);
        assert_eq!(mode(&flight), Some(QfeMode::Active), "{on:?}");
        flight.deck = deck;
    }
    // With another setting it is active as soon as it is switched on.
    let mut flight = Flight::new(&[]);
    flight.work(&[select(HIGH.1)]);
    enter(&mut flight, HIGH.0);
    assert_eq!(mode(&flight), None);
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(mode(&flight), Some(QfeMode::Active));
    flight.set_up(&[Act::SmallFms(-1)]);
    assert_eq!(mode(&flight), None);
}

/// [2: PFD-049]
#[test]
fn whoever_goes_over_to_the_standard_setting_switches_it_off() {
    let standard = select(AltimeterSetting::Standard);
    let by_key = [Act::Softkey(4), Act::Softkey(7)];
    let [flight_display, other] = Display::ALL;
    for (power, on, acts) in [
        (BOTH, flight_display, &by_key[..]),
        (BOTH, flight_display, &[standard]),
        (BOTH, other, &[standard]),
        (DARK, other, &[standard]),
        (DARK, flight_display, &[standard]),
    ] {
        let mut flight = Flight::new(&[]);
        flight.work(&[select(HIGH.1)]);
        switch_on(&mut flight, HIGH.0);
        step(&mut flight, Some(3_000.0), power, &[]);
        assert!(set(&flight).is_on);
        for act in acts {
            step(&mut flight, Some(3_000.0), power, &[hand(on, *act)]);
        }
        assert!(!set(&flight).is_on, "{power:?} {on:?}");
        // The next setting is one like any other. The elevation stays for another time.
        step(&mut flight, Some(3_000.0), BOTH, &[hand(on, select(SEA))]);
        assert_eq!(left(&flight).settings.qfe, None);
        assert_eq!(left(&flight).altimeter, SEA);
        assert_eq!(set(&flight).elevation_ft, Some(HIGH.0));
    }
}

/// From AAAA to BBBB, which lie so high.
fn between(elevations: [Option<f64>; 2]) -> Flight {
    let ends = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let [from, to] = [("AAAA", 0.0), ("BBBB", 4.0)].map(|(ident, north)| airport(ident, north));
        let with = |end: Option<PlanEnd>, feet| {
            end.map(|mut end| {
                end.airport.elevation_ft = feet;
                end
            })
        };
        plan.set_origin(with(from, elevations[0]), numbers)?;
        plan.set_destination(with(to, elevations[1]), numbers)
    };
    let mut flight = Flight::new(&[&ends]);
    flight.open_setup();
    flight
}

/// [2: PFD-052, PFD-053] [2: PFD-279]
#[test]
fn the_elevation_comes_from_the_crew_or_from_an_end_of_the_plan() {
    let mut flight = between([Some(655.4), Some(-10.6)]);
    let read = |flight: &Flight| {
        let qfe = set(flight);
        assert_eq!(flight.setup_page().setup.qfe, qfe);
        (qfe.reference, qfe.elevation_ft, flight.field())
    };
    let (switch, entry) = (Some(Field::Qfe), Some(Field::QfeElevation));
    refer(&mut flight, 1);
    let origin = (QfeReference::Origin, Some(655), switch);
    assert_eq!(read(&flight), origin);
    flight.set_up(&[Act::SmallFms(1)]);
    refer(&mut flight, 1);
    let destination = (QfeReference::Destination, Some(-11), switch);
    assert_eq!(read(&flight), destination);
    assert!(set(&flight).is_on, "with another elevation");
    // Another plan does not change what was taken, until the crew takes it again.
    let turned = PlanCommand::Invert;
    let here = Here { at: flight.at };
    flight.deck.counted.plan.carry_out(&turned, here).unwrap();
    flight.step();
    assert_eq!(read(&flight), destination);
    refer(&mut flight, 0);
    assert_eq!(read(&flight).1, Some(655));
    // What the crew is to enter is blank at first, and that switches it off.
    refer(&mut flight, -2);
    assert_eq!(read(&flight), (QfeReference::Manual, None, entry));
    assert!(!set(&flight).is_on);
    enter(&mut flight, -123);
    assert_eq!(read(&flight), (QfeReference::Manual, Some(-123), switch));
    // Confirmed once more it stays.
    refer(&mut flight, 0);
    assert_eq!(read(&flight), (QfeReference::Manual, Some(-123), entry));
}

/// [2: PFD-053]
#[test]
fn a_runway_that_is_chosen_has_its_own_elevation() {
    let ends = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        with_a_runway(plan, numbers)?;
        let runway = plan.origin().and_then(|end| end.runway);
        let end = |ident, north, field_ft, elevation_ft| {
            let runway = runway.map(|runway| EndRunway {
                elevation_ft,
                ..runway
            });
            airport(ident, north).map(|mut end| {
                end.airport.elevation_ft = Some(field_ft);
                PlanEnd { runway, ..end }
            })
        };
        plan.set_origin(end("AAAA", 0.0, 700.0, 750.0), numbers)?;
        plan.set_destination(end("BBBB", 4.0, 300.0, 290.0), numbers)
    };
    let mut flight = Flight::new(&[&ends]);
    flight.open_setup();
    for runway_ft in [750, 290] {
        refer(&mut flight, 1);
        assert_eq!(set(&flight).elevation_ft, Some(runway_ft));
    }
}

/// While another reference is only chosen, its elevation is not shown yet.
///
/// [2: PFD-053 invalid] [2: PFD-279 invalid]
#[test]
fn without_an_elevation_it_cannot_be_switched_on() {
    let mut flight = between([None, Some(300.0)]);
    refer(&mut flight, 1);
    assert_eq!(set(&flight).elevation_ft, None);
    assert_eq!(flight.field(), Some(Field::QfeReference));
    // The next field is that behind the box.
    flight.set_up(&[Act::LargeFms(1)]);
    assert_eq!(flight.field(), Some(Field::DataFirst));
    refer(&mut flight, 1);
    assert_eq!(set(&flight).elevation_ft, Some(300));
    flight.go_to(Field::QfeReference);
    flight.set_up(&[Act::SmallFms(-1)]);
    let shown = flight.setup_page().setup.qfe;
    assert_eq!(
        (shown.reference, shown.elevation_ft),
        (QfeReference::Origin, None)
    );
    assert_eq!(set(&flight).elevation_ft, Some(300));
}

/// The field has four figures, which is less than the highest elevation that there may be.
///
/// [2: PFD-053 limit] [2: PFD-280 limit]
#[test]
fn an_elevation_below_that_of_every_field_stays_to_be_corrected() {
    let mut flight = Flight::new(&[]);
    flight.open_setup();
    flight.go_to(Field::QfeReference);
    let number = |flight: &Flight| flight.setup_page().cursor.unwrap().entry.unwrap().number();
    // The first click is one of the first figure.
    flight.set_up(&[Act::Enter, Act::SmallFms(2)]);
    assert_eq!(number(&flight), 2_000);
    flight.set_up(&[Act::LargeFms(-1), Act::SmallFms(1)]);
    flight.set_up(&[Act::LargeFms(4), Act::SmallFms(1), Act::Enter]);
    assert_eq!(set(&flight).elevation_ft, None);
    assert_eq!(number(&flight), -2_001);
    flight.set_up(&[Act::SmallFms(-1), Act::Enter]);
    assert_eq!(set(&flight).elevation_ft, Some(-2_000));
    let mut flight = Flight::new(&[]);
    flight.step();
    enter(&mut flight, 9_999);
    assert_eq!(set(&flight).elevation_ft, Some(9_999));
}

/// It belongs to the altimeter setting, and that is another one without power alone.
///
/// [2: PFD-278]
#[test]
fn it_stays_as_long_as_the_setting_to_which_it_belongs() {
    let on = || {
        let mut flight = Flight::new(&[]);
        flight.work(&[select(HIGH.1)]);
        switch_on(&mut flight, HIGH.0);
        flight
    };
    let stays = |flight: &mut Flight, why: &str| {
        let is = Qfe {
            elevation_ft: Some(HIGH.0),
            is_on: true,
            ..Qfe::default()
        };
        assert_eq!(set(flight), is, "{why}");
        step(flight, Some(3_000.0), BOTH, &[]);
        assert_eq!(left(flight).altimeter, HIGH.1, "{why}");
        assert_eq!(left(flight).settings.qfe, Some(QfeMode::Active), "{why}");
    };
    // While one display has power both stay.
    let mut flight = on();
    for power in [DARK, DARK, BOTH] {
        step(&mut flight, Some(3_000.0), power, &[]);
        assert!(set(&flight).is_on, "{power:?}");
    }
    stays(&mut flight, "one display");
    flight.deck.new_flight();
    stays(&mut flight, "another flight");
    // The crew asks for the defaults of the page, which says of the rest that it is what it was at first.
    let mut other = *flight.deck.setup();
    other.units.temperature = crate::setup::TemperatureUnit::Fahrenheit;
    flight.deck.take_setup(other);
    flight.set_up(&[Act::Softkey(10), Act::Enter]);
    assert_eq!(flight.deck.setup().units, Setup::default().units);
    stays(&mut flight, "defaults");
    // A deck with another setting takes what else was set.
    let mut next = Box::<Deck>::default();
    next.take_setup(other);
    assert_eq!(next.setup().units, other.units);
    assert_eq!(next.setup().qfe, Qfe::default());
    flight.deck.take_setup(*next.setup());
    stays(&mut flight, "a setup without it");
    step(&mut flight, Some(3_000.0), NEITHER, &[]);
    assert_eq!(set(&flight), Qfe::default());
    step(&mut flight, Some(3_000.0), BOTH, &[]);
    assert_eq!(left(&flight).altimeter, SEA);
}
