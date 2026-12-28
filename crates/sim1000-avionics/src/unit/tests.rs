// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::vec::Vec;

use avionics_base::readings::{
    AirData, Bearing, Celsius, Degrees, Failure, Feet, FeetPerMinute, Heading, Knots, Mach,
    Markers, Message, Part, Quantity, Range, Reading, State, Track, Unit, Utc, Variation,
};
use avionics_base::step::Clock;
use avionics_base::time::STEP;

use super::*;
use crate::flight_display::Marker;
use crate::selected_altitude::{SelectedAltitude, Stage};
use crate::softkeys::levels::Look;

fn at(millis: u64) -> Time {
    Time::START.after(Duration::from_millis(millis))
}

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

/// Air data of this unit at a second: 100 kt, 4 000 ft at the pressure of the standard atmosphere,
/// climbing.
fn air(kind: UnitKind, number: u8) -> Message<AirData> {
    let air = AirData {
        airspeed: is::<Knots>(100.0 * f64::from(number)),
        pressure_altitude: is::<Feet>(4_000.0),
        vertical_speed: is::<FeetPerMinute>(500.0),
        ..AirData::default()
    };
    Message::measured(at(1_000), kind, number, air)
}

/// Goes on to `now` with the same air data.
fn fly(unit: &mut FlightUnit, now: Time, acts: &[Act]) {
    let air = [air(UnitKind::AirData, 1)];
    let readings = Readings {
        air: &air,
        ..Readings::NONE
    };
    unit.step(
        now,
        &readings,
        &mut Counted::default(),
        acts.iter().copied(),
    )
    .unwrap();
}

/// A unit that has done `acts` in its step at a second.
fn after(acts: &[Act]) -> FlightUnit {
    let mut unit = FlightUnit::new(at(980));
    fly(&mut unit, at(1_000), acts);
    unit
}

fn keys(slots: &[u8]) -> Vec<Act> {
    slots.iter().copied().map(Act::Softkey).collect()
}

fn altitude_of(unit: &FlightUnit) -> f64 {
    unit.shown().altitude.valid().unwrap().0
}

const fn inches(hundredths: u16) -> AltimeterSetting {
    AltimeterSetting::InchesOfMercury { hundredths }
}

const fn hectopascals(whole: u16) -> AltimeterSetting {
    AltimeterSetting::Hectopascals { whole }
}

#[test]
fn what_is_too_old_is_not_shown() {
    let mut unit = FlightUnit::new(at(0));
    fly(&mut unit, at(1_400), &[]);
    assert_eq!(unit.shown().airspeed.valid(), Some(Knots(100.0)));
    fly(&mut unit, at(1_600), &[]);
    assert_eq!(unit.shown().airspeed.state(), State::NoData);
    fly(&mut unit, at(2_100), &[]);
    let silent = State::Failed(Failure::Silent);
    assert_eq!(unit.shown().airspeed.state(), silent);
    assert_eq!(unit.shown().altitude.state(), silent);
    // What nobody has said has not failed.
    assert_eq!(unit.shown().heading.state(), State::NoData);
}

/// [2: SYS-027]
#[test]
fn the_knob_turns_the_setting_and_the_altitude_goes_with_it() {
    let unit = after(&[]);
    assert_eq!(unit.shown().altimeter, inches(2_992));
    assert!((altitude_of(&unit) - 4_000.0).abs() < 0.01);
    let unit = after(&[Act::AltimeterSetting(10), Act::AltimeterSetting(-2)]);
    assert_eq!(unit.shown().altimeter, inches(3_000));
    // Near the ground an inch is a little less than a thousand feet.
    assert!((altitude_of(&unit) - 4_074.0).abs() < 1.0);
    let ends = [(127, 3_200), (-128, 2_600)];
    for (clicks, end) in ends {
        let unit = after(&[Act::AltimeterSetting(clicks); 9]);
        assert_eq!(unit.shown().altimeter, inches(end));
    }
}

/// The keys choose how the setting is displayed, and nothing else.
///
/// [2: SYS-196, SYS-197]
#[test]
fn the_unit_of_the_setting_does_not_move_the_altitude() {
    for clicks in [0, 5, 7] {
        let mut acts = Vec::from([Act::AltimeterSetting(clicks)]);
        let altitude = altitude_of(&after(&acts));
        for slot in [4, 6, 3, 2] {
            acts.push(Act::Softkey(slot));
            assert_eq!(altitude_of(&after(&acts)), altitude, "{clicks} {slot}");
        }
    }
    // A click in the other unit is a setting of its own.
    let mut acts = keys(&[4, 6, 3]);
    acts.push(Act::AltimeterSetting(-3));
    // By the law of the standard atmosphere, with 29.92 inches for its pressure.
    let ratio = 1_010.0 / (29.92 * 33.8639_f64);
    let lower = 145_366.45 * (ratio.powf(0.190_284) - 1.0);
    let altitude = altitude_of(&after(&acts));
    assert!((altitude - 4_000.0 - lower).abs() < 0.1, "{altitude}");
}

/// [2: SYS-196, SYS-197]
#[test]
fn the_setting_goes_over_to_the_unit_that_is_chosen() {
    let bars = |unit: &FlightUnit| {
        let [_, inches, hectopascals, ..] = unit.shown().softkeys;
        [inches, hectopascals].map(|key| key.unwrap().bar)
    };
    let mut acts = keys(&[4, 6]);
    assert_eq!(bars(&after(&acts)), [Some(true), Some(false)]);
    acts.extend(keys(&[3]));
    let unit = after(&acts);
    assert_eq!(unit.shown().altimeter, hectopascals(1_013));
    assert_eq!(bars(&unit), [Some(false), Some(true)]);
    acts.push(Act::AltimeterSetting(-3));
    assert_eq!(after(&acts).shown().altimeter, hectopascals(1_010));
    acts.extend(keys(&[2]));
    assert_eq!(after(&acts).shown().altimeter, inches(2_983));
    // The scale of the altitude stays as it is.
    assert_eq!(after(&acts).shown().height_unit, Default::default());
}

#[test]
fn toggling_pressure_units_preserves_canonical_setting() {
    for (clicks, expected) in [(0, 2_992), (-128, 2_600)] {
        let mut acts = Vec::from([Act::AltimeterSetting(clicks); 9]);
        // PFD Opt/Baro -> Baro -> HPA -> IN -> HPA -> IN.
        acts.extend(keys(&[4, 6, 3, 2, 3, 2]));
        assert_eq!(after(&acts).shown().altimeter, inches(expected), "{clicks}");
    }
}

/// [2: SYS-198, PFD-044]
#[test]
fn the_standard_setting_goes_back_to_the_first_level() {
    let mut acts = keys(&[4, 7]);
    let unit = after(&acts);
    assert_eq!(unit.shown().altimeter, AltimeterSetting::Standard);
    let [first, ..] = unit.shown().softkeys;
    assert_eq!(first.unwrap().label, "CAS");
    // The knob goes on from there, in the unit that was chosen before.
    acts.push(Act::AltimeterSetting(1));
    assert_eq!(after(&acts).shown().altimeter, inches(2_993));
    let mut acts = keys(&[4, 6, 3, 11, 7]);
    acts.push(Act::AltimeterSetting(1));
    assert_eq!(after(&acts).shown().altimeter, hectopascals(1_014));
}

/// [2: SYS-151, SYS-152, SYS-153]
#[test]
fn a_key_opens_its_level_and_one_without_work_does_nothing() {
    let first = |unit: &FlightUnit| {
        let [first, ..] = unit.shown().softkeys;
        first.unwrap().label
    };
    let mut unit = after(&keys(&[2]));
    assert_eq!(first(&unit), "Layout");
    fly(&mut unit, at(45_000), &[]);
    assert_eq!(first(&unit), "Layout");
    fly(&mut unit, at(46_000), &[]);
    assert_eq!(first(&unit), "CAS");
    // CAS, OBS, Ident and a blank slot.
    let unit = after(&keys(&[1, 5, 9, 7]));
    let idle = after(&[]);
    assert_eq!(unit, idle);
    let [cas, map, .., nearest, _] = idle.shown().softkeys;
    assert_eq!(cas.unwrap().look, Look::Subdued);
    assert_eq!(map.unwrap().look, Look::Plain);
    assert_eq!(nearest.unwrap().look, Look::Subdued);
}

/// The standby instrument measures the same, and the second unit is that of the other display.
#[test]
fn only_the_first_unit_of_its_kind_is_shown() {
    let mut unit = FlightUnit::new(at(980));
    let others = [air(UnitKind::Standby, 1), air(UnitKind::AirData, 2)];
    let readings = Readings {
        air: &others,
        ..Readings::NONE
    };
    unit.step(at(1_000), &readings, &mut Counted::default(), [])
        .unwrap();
    assert_eq!(unit.shown().airspeed.state(), State::NoData);
    let all = [others[0], others[1], air(UnitKind::AirData, 1)];
    let readings = Readings {
        air: &all,
        ..Readings::NONE
    };
    unit.step(at(1_020), &readings, &mut Counted::default(), [])
        .unwrap();
    assert_eq!(unit.shown().airspeed.valid(), Some(Knots(100.0)));
}

/// The track that is shown when the receiver has this one from true north.
fn track(from_true: f64, east: Reading<Degrees>) -> Reading<Bearing> {
    let track = Track {
        true_track: is(from_true),
        ..Track::default()
    };
    let receiver = Unit {
        kind: UnitKind::SatelliteReceiver,
        number: 1,
    };
    let track = [Message::measured(at(1_000), receiver.kind, 1, track)];
    let field = Variation { east };
    let field = Message::worked_out(Part::FieldModel, receiver, at(1_000), [], field);
    let readings = Readings {
        track: &track,
        variation: Some(field),
        ..Readings::NONE
    };
    let mut unit = FlightUnit::new(at(980));
    unit.step(at(1_000), &readings, &mut Counted::default(), [])
        .unwrap();
    unit.shown().track.measured().unwrap()
}

#[test]
fn the_track_is_shown_from_magnetic_north() {
    for (from_true, east, shown) in [
        (90.0, 12.0, 78.0),
        (5.0, 12.0, 353.0),
        (355.0, -12.0, 7.0),
        (12.0, 12.0, 0.0),
        (0.0, 1e-20, 0.0),
    ] {
        let there = track(from_true, is(east)).valid().unwrap().0;
        assert!((there - shown).abs() < 1e-9, "{from_true} {east}: {there}");
    }
    assert_eq!(track(90.0, Reading::no_data()).state(), State::NoData);
}

/// Numbers that are none do not get past the unit.
#[test]
fn what_is_no_number_is_not_shown() {
    fn wrong<Q: Quantity>(value: f64) -> Reading<Q> {
        Reading::measured(value, Range::new(-1e9, 1e9).unwrap())
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let air = AirData {
            airspeed: wrong(value),
            pressure_altitude: wrong(value),
            vertical_speed: wrong(value),
            ..AirData::default()
        };
        let air = [Message::measured(at(1_000), UnitKind::AirData, 1, air)];
        let readings = Readings {
            air: &air,
            ..Readings::NONE
        };
        let mut unit = FlightUnit::new(at(980));
        unit.step(at(1_000), &readings, &mut Counted::default(), [])
            .unwrap();
        let shown = unit.shown();
        assert_eq!(shown.airspeed.valid(), None, "{value}");
        assert_eq!(shown.altitude.valid(), None, "{value}");
        assert_eq!(shown.vertical_speed.valid(), None, "{value}");
        assert_eq!(track(90.0, wrong(value)).valid(), None, "{value}");
    }
}

/// [2: SYS-023, SYS-024, AFC-132, PFD-239]
#[test]
fn the_selected_heading_goes_round_and_a_push_takes_the_present_one() {
    let turned = |clicks: &[i8]| {
        let acts: Vec<_> = clicks.iter().copied().map(Act::SelectedHeading).collect();
        after(&acts).shown().selected_heading
    };
    assert_eq!([turned(&[]), turned(&[1]), turned(&[-1])], [360, 1, 359]);
    assert_eq!([turned(&[120; 4]), turned(&[-120; 7])], [120, 240]);
    for (heading, selected) in [(143.6, 144), (359.7, 360), (0.4, 360), (0.6, 1)] {
        let heading = Heading {
            magnetic: Reading::measured(heading, Range::new(0.0, 360.0).unwrap()),
            ..Heading::default()
        };
        let heading = [Message::measured(at(1_000), UnitKind::Attitude, 1, heading)];
        let readings = Readings {
            heading: &heading,
            ..Readings::NONE
        };
        let mut unit = after(&[Act::SelectedHeading(77)]);
        let mut counted = Counted::default();
        // Nobody knows the heading yet.
        unit.step(at(1_010), &Readings::NONE, &mut counted, [Act::PushHeading])
            .unwrap();
        assert_eq!(unit.shown().selected_heading, 77);
        unit.step(at(1_020), &readings, &mut counted, [Act::PushHeading])
            .unwrap();
        assert_eq!(unit.shown().selected_heading, selected);
    }
}

#[test]
fn the_ground_speed_is_that_of_the_receiver() {
    let track = Track {
        ground_speed: is(121.0),
        ..Track::default()
    };
    let track = [Message::measured(
        at(1_000),
        UnitKind::SatelliteReceiver,
        1,
        track,
    )];
    let readings = Readings {
        track: &track,
        ..Readings::NONE
    };
    let mut unit = FlightUnit::new(at(980));
    unit.step(at(1_000), &readings, &mut Counted::default(), [])
        .unwrap();
    assert_eq!(unit.shown().ground_speed, Placed::Measured(is(121.0)));
}

/// [2: PFD-016, SYS-411]
#[test]
fn the_true_airspeed_needs_the_temperature_of_the_air() {
    let speed = |mach, outside_temperature: Reading<Celsius>| {
        let air = AirData {
            mach,
            outside_temperature,
            ..AirData::default()
        };
        let air = [Message::measured(at(1_000), UnitKind::AirData, 1, air)];
        let readings = Readings {
            air: &air,
            ..Readings::NONE
        };
        let mut unit = FlightUnit::new(at(980));
        let mut counted = Counted::default();
        unit.step(at(1_000), &readings, &mut counted, []).unwrap();
        unit.shown().true_airspeed
    };
    let fifth = is::<Mach>(0.2);
    // A fifth of the speed of sound at sea level, 661.5 kt, and in air of a colder day.
    let warm = speed(fifth, is(15.0)).valid().unwrap().0;
    let cold = speed(fifth, is(-25.0)).valid().unwrap().0;
    assert!(
        (warm - 132.3).abs() < 0.1 && (cold - 122.8).abs() < 0.1,
        "{warm} {cold}"
    );
    assert_eq!(speed(fifth, Reading::no_data()).state(), State::NoData);
    let failed = State::Failed(Failure::Told);
    assert_eq!(speed(fifth, Reading::failed(Failure::Told)).state(), failed);
    assert_eq!(speed(Reading::no_data(), is(15.0)).state(), State::NoData);
}

/// [2: PFD-167 normal]
#[test]
fn the_temperatures_come_from_the_air_data() {
    let air = AirData {
        pressure_altitude: is(0.0),
        outside_temperature: is(5.0),
        ..AirData::default()
    };
    let air = [Message::measured(at(1_000), UnitKind::AirData, 1, air)];
    let readings = Readings {
        air: &air,
        ..Readings::NONE
    };
    let mut unit = FlightUnit::new(at(980));
    unit.step(at(1_000), &readings, &mut Counted::default(), [])
        .unwrap();
    let shown = unit.shown().outside.temperatures;
    let degrees = |reading: Reading<Celsius>| reading.valid().unwrap().0.round();
    assert_eq!(degrees(shown.outside), 5.0);
    assert_eq!(degrees(shown.above_standard), -10.0);
}

/// [2: SYS-336 normal]
#[test]
fn the_time_of_day_comes_from_the_deck() {
    let from = UnitKind::SatelliteReceiver;
    let utc = [Message::measured(at(1_000), from, 1, Utc::of(71_274.0))];
    let readings = Readings {
        utc: &utc,
        ..Readings::NONE
    };
    let mut counted = Counted::default();
    let tick = Clock::new().tick(at(1_000)).unwrap();
    counted.utility.step(&tick, &readings, true);
    let mut unit = FlightUnit::new(at(980));
    unit.step(at(1_000), &readings, &mut counted, []).unwrap();
    let time = unit.shown().clocks.time_of_day;
    assert_eq!(time, Some(Duration::from_secs(71_274)));
}

/// [2: PFD-036, PFD-240]
#[test]
fn an_altitude_is_selected_from_the_one_that_is_shown_and_the_alerter_watches_it() {
    let mut unit = FlightUnit::new(at(0));
    fly(&mut unit, at(1_000), &[]);
    assert_eq!(unit.shown().selected_altitude, SelectedAltitude::default());
    let shown = altitude_of(&unit);
    let next = ((shown / 100.0 + 0.5) as i32)
        .saturating_add(3)
        .saturating_mul(100);
    fly(&mut unit, at(1_020), &[Act::SmallAltitude(3)]);
    let selected = unit.shown().selected_altitude;
    assert_eq!(
        (selected.feet, selected.stage),
        (Some(next), Stage::Approaching)
    );
}

/// [2: PFD-185, PFD-186, PFD-187]
#[test]
fn the_marker_beacon_that_is_heard_is_shown() {
    let shown = |[outer, middle, inner]: [Option<bool>; 3]| {
        let told = |heard: Option<bool>| heard.map_or_else(Reading::no_data, Reading::told);
        let markers = Markers {
            outer: told(outer),
            middle: told(middle),
            inner: told(inner),
            ..Markers::default()
        };
        let markers = [Message::measured(
            at(1_000),
            UnitKind::MarkerReceiver,
            1,
            markers,
        )];
        let readings = Readings {
            markers: &markers,
            ..Readings::NONE
        };
        let mut unit = FlightUnit::new(at(980));
        unit.step(at(1_000), &readings, &mut Counted::default(), [])
            .unwrap();
        unit.shown().marker
    };
    let (yes, no) = (Some(true), Some(false));
    assert_eq!(shown([yes, no, no]), Some(Marker::Outer));
    assert_eq!(shown([None, yes, None]), Some(Marker::Middle));
    assert_eq!(shown([no, no, yes]), Some(Marker::Inner));
    assert_eq!(shown([yes, yes, no]), Some(Marker::Middle));
    assert_eq!(shown([yes, yes, yes]), Some(Marker::Inner));
    assert_eq!(shown([no; 3]), None);
    assert_eq!(shown([None; 3]), None);
}

/// [2: PFD-042] [2: SYS-195]
#[test]
fn the_key_for_meters_shows_the_other_unit_and_takes_it_away() {
    let mut unit = FlightUnit::new(at(980));
    let mut now = at(980);
    let mut press = |label: &str| {
        now = now.after(STEP);
        let find = |unit: &FlightUnit| {
            let keys = unit.shown().softkeys.iter().zip(1..);
            let mut its = keys.filter_map(|(key, slot)| Some((key.as_ref()?, slot)));
            its.find(|(key, _)| key.label == label)
                .map(|(key, slot)| (key.bar, slot))
        };
        let act = find(&unit).map(|(_, slot)| Act::Softkey(slot));
        unit.step(now, &Readings::NONE, &mut Counted::default(), act)
            .unwrap();
        (
            unit.shown().has_other_unit,
            find(&unit).and_then(|(bar, _)| bar),
        )
    };
    for label in ["", "PFD Opt", "ALT Units"] {
        assert!(!press(label).0);
    }
    assert_eq!(press("Meters"), (true, Some(true)));
    assert_eq!(press("Meters"), (false, Some(false)));
}
