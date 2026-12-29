// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec;
use std::vec::Vec;

use avionics_base::readings::{
    AirData, Heading, Message, Part, Quantity, Range, Readings, Track, Unit, UnitKind, Variation,
};
use avionics_base::time::{STEP, Time};

use super::*;
use crate::engine_strip::Counted;
use crate::unit::{Act, FlightUnit};

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

const NORTH: fn() -> Flown = || Flown {
    heading: is(0.0),
    true_airspeed: is(100.0),
    track: is(0.0),
    ground_speed: is(80.0),
};

fn wind(flown: Flown) -> Option<Wind> {
    let shown = Choice(Some(Form::Whole)).shown(Some(Placed::Measured(flown)));
    shown.unwrap().wind.and_then(Placed::measured)
}

/// Presses softkeys one after the other.
fn after(labels: &[&str], readings: &Readings<'_>) -> FlightUnit {
    let mut unit = FlightUnit::new(Time::START);
    let mut counted = Counted::default();
    let mut now = Time::START;
    unit.step(now, readings, &mut counted, []).unwrap();
    for label in labels {
        now = now.after(STEP);
        let keys = unit.shown().softkeys;
        let slot = keys.iter().zip(1..).find_map(|(key, slot)| {
            let key = key.as_ref()?;
            (key.label == *label).then_some(slot)
        });
        let act = Act::Softkey(slot.unwrap());
        unit.step(now, readings, &mut counted, [act]).unwrap();
    }
    unit
}

/// The form after these presses, and which softkeys of the level have a green bar.
fn pressed(labels: &[&str]) -> (Option<Form>, Vec<&'static str>) {
    let unit = after(labels, &Readings::NONE);
    let keys = unit.shown().softkeys;
    let on = keys.iter().flatten().filter(|key| key.bar == Some(true));
    let form = unit.shown().outside.wind.map(|its| its.form);
    (form, on.map(|key| key.label).collect())
}

/// [2: SYS-187, SYS-188, SYS-189, SYS-190] [2: PFD-262]
#[test]
fn each_key_chooses_its_form_and_off_takes_the_box_away() {
    let level = ["PFD Opt", "Wind"];
    let with = |keys: &[&str]| pressed(&[&level, keys].concat());
    assert_eq!(pressed(&[]).0, None);
    assert_eq!(with(&[]), (None, vec!["Off"]));
    for (key, form) in FORMS {
        assert_eq!(with(&[key]), (Some(form), vec![key]));
        assert_eq!(with(&[key, "Off"]), (None, vec!["Off"]));
        // It stays when the level is left.
        assert_eq!(with(&[key, "Back"]).0, Some(form));
    }
    assert_eq!(
        with(&["Option 1", "Option 3"]),
        (Some(Form::Whole), vec!["Option 3"])
    );
}

/// [2: SYS-187]
#[test]
fn a_key_of_the_same_name_in_another_level_is_not_meant() {
    let mut choice = Choice(Some(Form::Speed));
    choice.press("Inset", OFF);
    assert_eq!(choice, Choice(Some(Form::Speed)));
    assert_eq!(choice.state("Inset", OFF), None);
    assert_eq!(choice.state(LEVEL, "Back"), None);
}

/// [2: PFD-168 normal] [2: PFD-262]
#[test]
fn the_wind_is_what_the_way_over_the_ground_has_more() {
    let its = wind(NORTH()).unwrap();
    let near = |value: f64, wanted: f64| assert!((value - wanted).abs() < 1e-6, "{value}");
    near(its.speed.0, 20.0);
    near(its.ahead.0, -20.0);
    near(its.right.0, 0.0);
    let its = wind(Flown {
        track: is(90.0),
        ground_speed: is(100.0),
        ..NORTH()
    });
    // To the north through the air and to the east over the ground.
    let its = its.unwrap();
    near(its.from.0, 315.0);
    near(its.ahead.0, -100.0);
    near(its.right.0, 100.0);
}

/// It is the true airspeed that counts, not what the indicator says.
///
/// [2: PFD-262]
#[test]
fn the_unit_hands_over_what_it_shows_of_the_flight() {
    let now = Time::START;
    let air = AirData {
        airspeed: is(100.0),
        mach: is(0.2),
        outside_temperature: is(15.0),
        ..AirData::default()
    };
    let air = [Message::measured(now, UnitKind::AirData, 1, air)];
    let heading = Heading {
        magnetic: is(30.0),
        ..Heading::default()
    };
    let heading = [Message::measured(now, UnitKind::Attitude, 1, heading)];
    let track = Track {
        true_track: is(30.0),
        ground_speed: is(120.0),
    };
    let receiver = Unit {
        kind: UnitKind::SatelliteReceiver,
        number: 1,
    };
    let track = [Message::measured(now, receiver.kind, 1, track)];
    let field = Variation { east: is(0.0) };
    let readings = Readings {
        air: &air,
        heading: &heading,
        track: &track,
        variation: Some(Message::worked_out(
            Part::FieldModel,
            receiver,
            now,
            [],
            field,
        )),
        ..Readings::NONE
    };
    let unit = after(&["PFD Opt", "Wind", "Option 3"], &readings);
    let its = unit.shown().outside.wind.unwrap().wind.unwrap();
    let its = its.measured().unwrap();
    // A fifth of the speed of sound is 132.3 knots.
    assert!(
        (its.speed.0 - 12.3).abs() < 0.1 && (its.from.0 - 30.0).abs() < 1e-6,
        "{its:?}"
    );
}

/// One that taxies slower than the wind behind it has an airspeed of zero, and its own way is not the wind.
///
/// [2: PFD-262] [2: PFD-172]
#[test]
fn an_airspeed_of_zero_tells_no_wind() {
    let at = |knots: f64| {
        wind(Flown {
            true_airspeed: is(knots),
            ground_speed: is(8.0),
            ..NORTH()
        })
    };
    assert_eq!(at(0.0), None);
    // Into the wind it is known, however slow.
    let its = at(20.0).unwrap();
    assert!((its.speed.0 - 12.0).abs() < 1e-6, "{its:?}");
}

/// [2: PFD-172 invalid] [2: SYS-411]
#[test]
fn without_one_of_the_four_there_is_no_wind() {
    let mut without = [NORTH(); 4];
    without[0].heading = Reading::no_data();
    without[1].true_airspeed = Reading::no_data();
    without[2].track = Reading::no_data();
    without[3].ground_speed = Reading::no_data();
    for flown in without {
        assert_eq!(wind(flown), None);
        let flown = Placed::Measured(flown);
        assert!(Choice(Some(Form::Parts)).shown(Some(flown)).is_some());
        assert_eq!(Choice(None).shown(Some(flown)), None);
    }
}
