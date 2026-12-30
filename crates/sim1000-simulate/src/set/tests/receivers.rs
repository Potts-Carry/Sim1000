// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The receivers to navigate by, at stations that the simulator has.

use avionics_base::readings::{Dme, Heard, Kilohertz, Message, NavSignal, Reading};
use avionics_simulate::Sensed;
use sim_core::{AirframeArticulation, SimInstant, TICKS_PER_SECOND};
use sim_geo::Geodetic;
use sim1000_avionics::radios::Frequencies;
use sim1000_avionics::tuning::{self, Kind};

use super::*;
use crate::sensed::read_with;
use crate::sensed::tests::senses;

/// A range that measures distances too, its frequency and its letters.
const RANGE: [f64; 2] = [39.231_65, -75.515_97];
const RANGE_KHZ: u32 = 111_400;
const LETTERS: &str = "ENO";
/// An outer marker.
const MARKER: [f64; 2] = [39.581_21, -75.613_89];
/// Degrees of latitude that are about 330 metres.
const BESIDE: f64 = 0.002_97;

/// Does this with the knob and the key of the radios to navigate by, all for the next step.
fn work(set: &mut Set, hands: &[tuning::Hand]) {
    set.hands.extend(hands.iter().map(|hand| Hand {
        on: Display::Flight,
        act: Act::Radios(*hand),
    }));
}

/// From the first channel to that of the range, in the standby field.
const TO_THE_RANGE: [tuning::Hand; 2] = [
    tuning::Hand::Large(Kind::Nav, 3),
    tuning::Hand::Small(Kind::Nav, 8),
];
const TRANSFER: tuning::Hand = tuning::Hand::Press(Kind::Nav);
const OTHER_RADIO: tuning::Hand = tuning::Hand::Push(Kind::Nav);

/// 1,000 metres over a place 0.1 degrees south of the range.
fn beside_the_range() -> Geodetic {
    let [lat, lon] = RANGE;
    Geodetic::from_degrees(lat - 0.1, lon, 1_000.0)
}

/// What the units say there at the next step.
fn near_the_range(set: &Set) -> Sensed {
    senses(set, next(set), beside_the_range())
}

fn next(set: &Set) -> u64 {
    set.now.after(STEP).micros() / 1_000
}

fn whole(khz: Reading<Kilohertz>) -> Option<u32> {
    khz.valid().map(|khz| khz.0 as u32)
}

/// Active and standby of each radio to navigate by.
fn tuned(sensed: &Sensed) -> Vec<[Option<u32>; 2]> {
    let radios = sensed
        .readings()
        .radios
        .iter()
        .filter(|radio| radio.from().unit().kind == UnitKind::Nav);
    let radios = radios.map(|radio| radio.read_at(Message::at(radio)));
    radios
        .map(|radio| [radio.active, radio.standby].map(whole))
        .collect()
}

fn signals(sensed: &Sensed) -> [NavSignal; 2] {
    let [first, second] = sensed.readings().signals else {
        panic!("two are fitted");
    };
    [first, second].map(|signal| signal.read_at(Message::at(signal)))
}

fn distance(sensed: &Sensed) -> Dme {
    let [dme] = sensed.readings().dmes else {
        panic!("one is fitted");
    };
    dme.read_at(Message::at(dme))
}

/// What the flight display shows of the two.
fn shows(set: &Set) -> [Option<[u32; 2]>; 2] {
    let radios = shown(set).navigation_radios;
    let both = |it: Frequencies| Some([it.active?, it.standby?]);
    [radios.first, radios.second].map(|radio| radio.frequencies.and_then(both))
}

#[test]
fn a_set_has_two_radios_a_unit_for_distances_and_one_for_markers() {
    let sensed = near_the_range(&Set::switched_on(Rc::default()));
    let readings = sensed.readings();
    let units = |kind, numbers: &[u8]| -> Vec<Unit> {
        let unit = |number| Unit { kind, number };
        numbers.iter().copied().map(unit).collect()
    };
    let radios: Vec<Unit> = (readings.radios.iter())
        .map(|radio| radio.from().unit())
        .collect();
    let mut expected = units(UnitKind::Com, &[1, 2]);
    expected.extend(units(UnitKind::Nav, &[1, 2]));
    assert_eq!(radios, expected);
    let signals: Vec<Unit> = (readings.signals.iter())
        .map(|signal| signal.from().unit())
        .collect();
    assert_eq!(signals, units(UnitKind::Nav, &[1, 2]));
    assert_eq!((readings.dmes.len(), readings.markers.len()), (1, 1));
    assert_eq!(tuned(&sensed), [[Some(108_000); 2]; 2]);
    assert_eq!(whole(distance(&sensed).khz), Some(108_000));
}

#[test]
fn the_knob_and_the_key_tune_the_first_radio_and_the_distance_goes_with_it() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    work(&mut set, &TO_THE_RANGE);
    fly(&mut set, 1);
    let standby = near_the_range(&set);
    let first = [Some(108_000), Some(RANGE_KHZ)];
    let untouched = [Some(108_000); 2];
    assert_eq!(tuned(&standby), [first, untouched]);
    assert_eq!(whole(distance(&standby).khz), Some(108_000), "only standby");
    work(&mut set, &[TRANSFER]);
    fly(&mut set, 1);
    assert_eq!(whole(distance(&near_the_range(&set)).khz), Some(108_000));
    fly(&mut set, 1);
    let sensed = near_the_range(&set);
    let first = [Some(RANGE_KHZ), Some(108_000)];
    assert_eq!(tuned(&sensed), [first, untouched]);
    let [first, second] = signals(&sensed);
    assert_eq!(first.heard.known(), Some(Heard::Vor));
    assert_eq!(first.letters.known().as_deref(), Some(LETTERS));
    assert_eq!(second.heard.known(), Some(Heard::Nothing));
    let dme = distance(&sensed);
    assert_eq!(whole(dme.khz), Some(RANGE_KHZ));
    assert_eq!(dme.letters.known().as_deref(), Some(LETTERS));
    let miles = dme.distance.valid().unwrap().0;
    assert!((miles - 6.0).abs() < 0.1, "{miles}");
}

#[test]
fn the_second_radio_is_tuned_alone() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    let [large, small] = TO_THE_RANGE;
    work(&mut set, &[OTHER_RADIO, large, small, TRANSFER]);
    fly(&mut set, 1);
    let sensed = near_the_range(&set);
    let second = [Some(RANGE_KHZ), Some(108_000)];
    assert_eq!(tuned(&sensed), [[Some(108_000); 2], second]);
    let [first, second] = signals(&sensed);
    assert_eq!(first.heard.known(), Some(Heard::Nothing));
    assert_eq!(second.heard.known(), Some(Heard::Vor));
    assert_eq!(whole(distance(&sensed).khz), Some(108_000));
}

/// After the second in which the deck shows what it has asked for, only what the radios say is left.
#[test]
fn the_display_shows_what_the_radios_have() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    assert_eq!(shows(&set), [Some([108_000; 2]); 2]);
    work(&mut set, &TO_THE_RANGE);
    work(&mut set, &[TRANSFER]);
    fly(&mut set, 100);
    let first = Some([RANGE_KHZ, 108_000]);
    assert_eq!(shows(&set), [first, Some([108_000; 2])]);
}

/// [2: CNS-077]
#[test]
fn the_letters_of_the_station_come_to_the_display() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    work(&mut set, &TO_THE_RANGE);
    work(&mut set, &[TRANSFER]);
    fly(&mut set, 1);
    let ticks = u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(next(&set));
    let at = (SimInstant::from_ticks_u128(ticks), beside_the_range());
    let airframe = AirframeArticulation::default();
    read_with(at, (None, None, None), &airframe, |seen| set.step(seen));
    let radios = shown(&set).navigation_radios;
    let letters = [radios.first, radios.second].map(|radio| radio.station);
    assert_eq!(letters.each_ref().map(|letters| &**letters), [LETTERS, ""]);
}

#[test]
fn a_flight_that_is_taken_back_has_the_frequencies_of_then() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    work(&mut set, &TO_THE_RANGE);
    fly(&mut set, 1);
    let mut kept = set.clone();
    work(&mut set, &[TRANSFER]);
    fly(&mut set, 1);
    fly(&mut kept, 1);
    let of_then = [Some(108_000), Some(RANGE_KHZ)];
    assert_eq!(tuned(&near_the_range(&kept)).first(), Some(&of_then));
}

#[test]
fn a_marker_is_heard_from_near_by_and_not_from_farther() {
    let set = Set::switched_on(Rc::default());
    let [lat, lon] = MARKER;
    for (away, is_heard) in [(0.0, true), (BESIDE, false)] {
        let place = Geodetic::from_degrees(lat + away, lon, 467.0);
        let sensed = senses(&set, 1_000, place);
        let [markers] = sensed.readings().markers else {
            panic!("one is fitted");
        };
        let markers = markers.read_at(Message::at(markers));
        let heard = [markers.outer, markers.middle, markers.inner].map(Reading::known);
        assert_eq!(heard, [Some(is_heard), Some(false), Some(false)], "{away}");
    }
}
