// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Coalescing and lifecycle of simulator dial changes in `Beside`.

use super::*;

fn push_changes(beside: &mut Beside<Seen>, clock_set: bool, changes: Vec<Act>) {
    let turn = |pacer: &mut Pacer, events: &mut Events| Turn {
        clock_set: clock_set.then(|| pacer.set_clock(0, events)),
        is_new_flight: false,
        steps: pacer.frame(Duration::ZERO),
        seen: None,
        changes,
    };
    beside.go_on(turn).unwrap();
}

#[test]
fn paused_dial_changes_coalesce_per_dial_and_preserve_final_values() {
    let (mut beside, micros) = flying();
    for deg in 1..=120_u16 {
        push_changes(&mut beside, false, vec![Act::SelectHeading(deg)]);
    }
    push_changes(
        &mut beside,
        false,
        vec![
            Act::SelectAltimeter(AltimeterSetting::InchesOfMercury { hundredths: 3_015 }),
            Act::SelectAltitude(8_500),
            Act::SelectCourse {
                nav: 1,
                degrees: 222,
            },
            Act::SelectCourse { nav: 2, degrees: 0 },
        ],
    );
    assert!(!beside.has_acted());
    hear(&mut beside, micros + 20_000, 20_000);
    assert!(!beside.has_acted());
    let shown = *beside.left().unwrap().unit.shown();
    assert_eq!(shown.selected_heading, Some(120));
    assert_eq!(
        shown.altimeter,
        AltimeterSetting::InchesOfMercury { hundredths: 3_015 }
    );
    assert_eq!(shown.selected_altitude.feet, Some(8_500));

    beside.take(softkey(6));
    hear(&mut beside, micros + 40_000, 20_000);
    let course = beside.left().unwrap().unit.shown().course;
    assert_eq!(course.measured().unwrap().degrees, Some(222));
    beside.take(softkey(6));
    hear(&mut beside, micros + 60_000, 20_000);
    let course = beside.left().unwrap().unit.shown().course;
    assert_eq!(course.measured().unwrap().degrees, Some(360));
}

/// The simulator tells a dial once. Where it stands does not depend on the clock.
#[test]
fn a_dial_that_was_turned_before_the_clock_was_set_still_counts() {
    let (mut beside, micros) = flying();
    push_changes(&mut beside, false, vec![Act::SelectHeading(250)]);
    push_changes(&mut beside, true, Vec::new());
    hear(&mut beside, micros + 20_000, 20_000);
    assert_eq!(
        beside.left().unwrap().unit.shown().selected_heading,
        Some(250)
    );
}

/// What a dial told before the flight display went dark stays, and what it tells meanwhile counts.
#[test]
fn a_flight_display_that_gets_power_begins_as_the_cockpit_is_set() {
    let (mut beside, mut micros) = flying();
    push_changes(
        &mut beside,
        false,
        vec![Act::SelectHeading(250), Act::SelectAltitude(8_500)],
    );
    let mut go_on = |beside: &mut Beside<Seen>| {
        micros += 20_000;
        hear(beside, micros, 20_000);
    };
    go_on(&mut beside);
    beside.supply(Display::Flight, Power::Switched(false));
    go_on(&mut beside);
    assert!(beside.left().is_none());
    push_changes(&mut beside, false, vec![Act::SelectHeading(90)]);
    go_on(&mut beside);
    beside.supply(Display::Flight, Power::Switched(true));
    go_on(&mut beside);
    let shown = *beside.left().unwrap().unit.shown();
    assert_eq!(shown.selected_heading, Some(90));
    assert_eq!(shown.selected_altitude.feet, Some(8_500));
}

/// What the crew turns on the display itself is not turned back.
#[test]
fn a_dial_that_rests_does_not_take_the_setting_of_the_display_back() {
    let (mut beside, micros) = flying();
    push_changes(&mut beside, false, vec![Act::SelectHeading(250)]);
    hear(&mut beside, micros + 20_000, 20_000);
    beside.take(Hand {
        on: Display::Flight,
        act: Act::SelectedHeading(1),
    });
    for step in 2..5 {
        hear(&mut beside, micros + step * 20_000, 20_000);
    }
    assert_eq!(
        beside.left().unwrap().unit.shown().selected_heading,
        Some(251)
    );
}

/// The deck keeps what the crew has selected while either display has power, and the knobs of the other one turn it.
#[test]
fn a_dial_that_rests_takes_nothing_back_in_the_dark() {
    let (mut beside, mut micros) = flying();
    let turned = |hundredths| {
        let setting = AltimeterSetting::InchesOfMercury { hundredths };
        vec![
            Act::SelectAltimeter(setting),
            Act::SelectHeading(hundredths - 2_900),
            Act::SelectAltitude(i32::from(hundredths) * 10),
        ]
    };
    let set = |beside: &Beside<Seen>| {
        let shown = beside.left().unwrap().unit.shown();
        let heading = shown.selected_heading.unwrap();
        (
            hundredths(beside),
            heading,
            shown.selected_altitude.feet.unwrap(),
        )
    };
    let mut go_on = |beside: &mut Beside<Seen>, [left, right]: [bool; 2]| {
        beside.supply(Display::Flight, Power::Switched(left));
        beside.supply(Display::MultiFunction, Power::Switched(right));
        for _ in 0..3 {
            micros += 20_000;
            hear(beside, micros, 20_000);
        }
    };
    push_changes(&mut beside, false, turned(3_000));
    go_on(&mut beside, [true, true]);
    go_on(&mut beside, [false, true]);
    for act in [
        Act::AltimeterSetting(5),
        Act::SelectedHeading(5),
        Act::SmallAltitude(5),
    ] {
        let on = Display::MultiFunction;
        beside.take(Hand { on, act });
    }
    go_on(&mut beside, [false, true]);
    go_on(&mut beside, [true, true]);
    assert_eq!(set(&beside), (3_005, 105, 30_500));
    // One that is turned in the dark counts.
    go_on(&mut beside, [false, true]);
    push_changes(&mut beside, false, turned(2_950));
    go_on(&mut beside, [false, true]);
    beside.take(Hand {
        on: Display::MultiFunction,
        act: Act::AltimeterSetting(1),
    });
    go_on(&mut beside, [true, true]);
    assert_eq!(set(&beside), (2_951, 50, 29_500));
    // With both dark the deck forgets all of it and begins as the cockpit is set.
    go_on(&mut beside, [false, false]);
    go_on(&mut beside, [false, true]);
    go_on(&mut beside, [true, true]);
    assert_eq!(set(&beside), (2_950, 50, 29_500));
}

/// The display keeps its power from one flight to the next, and with it what the crew has set on it.
#[test]
fn a_new_flight_does_not_turn_the_settings_of_the_crew_back() {
    let (mut beside, micros) = flying();
    push_changes(&mut beside, false, vec![Act::SelectHeading(250)]);
    beside.take(Hand {
        on: Display::Flight,
        act: Act::SelectedHeading(1),
    });
    hear(&mut beside, micros + 20_000, 20_000);
    let begin = |pacer: &mut Pacer, _: &mut Events| Turn {
        clock_set: None,
        is_new_flight: true,
        steps: pacer.frame(Duration::ZERO),
        seen: None,
        changes: Vec::new(),
    };
    beside.go_on(begin).unwrap();
    hear(&mut beside, micros + 40_000, 20_000);
    assert_eq!(
        beside.left().unwrap().unit.shown().selected_heading,
        Some(251)
    );
}
