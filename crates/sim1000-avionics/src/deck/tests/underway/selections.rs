// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has selected belongs to the deck: it is the same on both displays and outlives the loss of one.

use super::altitude_without_pfd::{BOTH, DARK, NEITHER, hand, step};
use super::*;
use crate::navigation_source::Source;
use crate::radios::Which;
use crate::selected_altitude::{SelectedAltitude, Stage};
use crate::voices::Saying;

const LEFT: Display = Display::Flight;
const RIGHT: Display = Display::MultiFunction;

/// Opens the window and sets the minimum altitude to 1200 feet.
const A_MINIMUM: [Act; 5] = [
    Act::Softkey(10),
    Act::LargeFms(8),
    Act::SmallFms(1),
    Act::Enter,
    Act::SmallFms(120),
];

fn shown(flight: &Flight) -> &FlightDisplay {
    flight.deck.flight_display().unwrap().unit.shown()
}

/// Presses these softkeys of the flight display, one a step, at 2,000 feet.
fn press(flight: &mut Flight, labels: &[&str]) {
    for label in labels {
        let mut keys = shown(flight).softkeys.into_iter().zip(1..);
        let its = keys.find(|(key, _)| key.is_some_and(|key| key.label == *label));
        let (_, slot) = its.unwrap_or_else(|| panic!("no key {label}"));
        let presses = hand(LEFT, Act::Softkey(slot));
        step(flight, Some(2_000.0), BOTH, &[presses]);
    }
}

/// All that a crew can select for the instruments, as a display shows it.
pub(super) fn selected(shown: &FlightDisplay) -> String {
    let settings = shown.settings;
    let all = (
        (shown.altimeter, shown.settings.has_other_unit),
        (shown.selected_heading, shown.selected_altitude.feet),
        shown
            .course
            .measured()
            .map(|course| (course.source, course.degrees)),
        shown
            .stations
            .pointers
            .map(|pointer| pointer.map(|pointer| pointer.source)),
        (settings.speeds, settings.flight_id),
        (settings.minimum.map(|minimum| minimum.feet), settings.qfe),
        shown.outside.wind.map(|wind| wind.form),
    );
    std::format!("{all:?}")
}

/// A deck in which nothing is as at first.
pub(super) fn with_everything_selected() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    step(&mut flight, Some(2_000.0), BOTH, &[]);
    press(
        &mut flight,
        &["CDI", "PFD Opt", "ALT Units", "Meters", "HPA"],
    );
    press(
        &mut flight,
        &["Back", "Bearing 2", "Wind", "Option 2", "Back", "Back"],
    );
    let window = [
        // The first speed, the minimum altitude and the first letter of the identification.
        &[Act::Softkey(10), Act::SmallFms(3), Act::LargeFms(8)][..],
        &[Act::SmallFms(1), Act::Enter, Act::SmallFms(120)],
        &[Act::LargeFms(1), Act::SmallFms(5), Act::Enter],
        &[Act::Softkey(10), Act::AltimeterSetting(-4)],
        &[Act::SelectedHeading(-90), Act::SelectedCourse(35)],
        &[Act::LargeAltitude(3)],
    ];
    let hands: Vec<_> = window.concat().iter().map(|act| hand(LEFT, *act)).collect();
    step(&mut flight, Some(2_000.0), BOTH, &hands);
    // Heights above a field, from the page of the other display, which goes back to its map.
    qfe::switch_on(&mut flight, 500);
    flight.set_up(&[Act::PushFms]);
    flight.set_up(&[Act::LargeFms(-3)]);
    flight
}

/// [2: PFD-292]
#[test]
fn what_is_selected_outlives_the_flight_display_and_not_both() {
    let mut flight = with_everything_selected();
    let before = selected(shown(&flight));
    let first = Flight::new(&[&two_points]);
    let first = {
        let mut flight = first;
        step(&mut flight, Some(2_000.0), BOTH, &[]);
        selected(shown(&flight))
    };
    assert!(before != first);
    for power in [DARK, DARK, BOTH] {
        step(&mut flight, Some(2_000.0), power, &[]);
    }
    assert_eq!(selected(shown(&flight)), before);
    for power in [DARK, NEITHER, DARK, BOTH] {
        step(&mut flight, Some(2_000.0), power, &[]);
    }
    assert_eq!(selected(shown(&flight)), first);
}

/// While the flight display is dark the knobs of the other one go on, and none of its own does.
///
/// [2: PFD-292 failure]
#[test]
fn the_knobs_of_either_display_select_and_each_click_counts_once() {
    let turns = [
        Act::AltimeterSetting(2),
        Act::SelectedHeading(5),
        Act::SelectedCourse(7),
        Act::SmallAltitude(4),
    ];
    let after = |power, on| {
        let mut flight = Flight::new(&[&two_points]);
        step(&mut flight, Some(2_000.0), BOTH, &[]);
        press(&mut flight, &["CDI"]);
        step(&mut flight, Some(2_000.0), power, &[]);
        let hands = turns.map(|act| hand(on, act));
        step(&mut flight, Some(2_000.0), power, &hands);
        step(&mut flight, Some(2_000.0), BOTH, &[]);
        let shown = shown(&flight);
        let course = shown.course.measured().unwrap();
        (
            shown.altimeter,
            shown.selected_heading.unwrap(),
            (course.source, course.degrees.unwrap()),
            shown.selected_altitude.feet,
        )
    };
    let source = Source::Radio(Which::First);
    let inches = |hundredths| AltimeterSetting::InchesOfMercury { hundredths };
    let turned = (inches(2_994), 5, (source, 7), Some(2_400));
    assert_eq!(after(BOTH, LEFT), turned);
    assert_eq!(after(BOTH, RIGHT), turned);
    assert_eq!(after(DARK, RIGHT), turned);
    assert_eq!(after(DARK, LEFT), (inches(2_992), 360, (source, 360), None));
}

/// A dial of the simulator is on neither display, so it counts while one of them has power.
#[test]
fn a_dial_of_the_simulator_counts_while_either_display_has_power() {
    let dials = [
        Act::SelectHeading(120),
        Act::SelectAltitude(3_000),
        Act::SelectCourse {
            nav: 1,
            degrees: 45,
        },
    ];
    let after = |power| {
        let mut flight = Flight::new(&[&two_points]);
        step(&mut flight, Some(2_000.0), BOTH, &[]);
        press(&mut flight, &["CDI"]);
        step(
            &mut flight,
            Some(2_000.0),
            power,
            &dials.map(|act| hand(LEFT, act)),
        );
        step(&mut flight, Some(2_000.0), BOTH, &[]);
        let shown = shown(&flight);
        let course = shown.course.measured().unwrap().degrees;
        (shown.selected_heading, shown.selected_altitude.feet, course)
    };
    for power in [BOTH, DARK] {
        assert_eq!(after(power), (Some(120), Some(3_000), Some(45)));
    }
    assert_eq!(after(NEITHER), (Some(360), None, Some(360)));
}

/// [2: PFD-036, PFD-240]
#[test]
fn an_altitude_is_selected_from_the_one_that_is_shown_and_the_alerter_watches_it() {
    for on in [LEFT, RIGHT] {
        let mut flight = Flight::new(&[&two_points]);
        step(&mut flight, Some(4_020.0), BOTH, &[]);
        assert_eq!(
            shown(&flight).selected_altitude,
            SelectedAltitude::default()
        );
        let turns = hand(on, Act::SmallAltitude(3));
        step(&mut flight, Some(4_020.0), BOTH, &[turns]);
        let selected = shown(&flight).selected_altitude;
        let expected = (Some(4_300), Stage::Approaching);
        assert_eq!((selected.feet, selected.stage), expected, "{on:?}");
    }
}

/// Whether the voice says the minimum altitude on the way from 1,250 feet down.
fn is_told_on_the_way_down(flight: &mut Flight) -> bool {
    [1_250.0, 1_201.0, 1_199.0]
        .map(|feet| {
            step(flight, Some(feet), BOTH, &[]);
            flight.deck.sounds().says == Some(Saying::Minimums)
        })
        .contains(&true)
}

/// The flight display was dark while the aircraft was high, and the minimum altitude is entered when it is less
/// than 150 feet above that.
///
/// [2: PFD-259 failure]
#[test]
fn the_way_since_the_ground_outlives_the_flight_display() {
    let mut flight = Flight::new(&[&two_points]);
    for (feet, power) in [(2_000.0, BOTH), (1_250.0, DARK), (1_250.0, BOTH)] {
        step(&mut flight, Some(feet), power, &[]);
    }
    let enters = A_MINIMUM.map(|act| hand(LEFT, act));
    step(&mut flight, Some(1_250.0), BOTH, &enters);
    assert!(is_told_on_the_way_down(&mut flight));
    // Nor is one lost that was entered before.
    let mut flight = Flight::new(&[&two_points]);
    step(&mut flight, Some(2_000.0), BOTH, &enters);
    for power in [DARK, BOTH] {
        step(&mut flight, Some(1_250.0), power, &[]);
    }
    assert!(is_told_on_the_way_down(&mut flight));
}
