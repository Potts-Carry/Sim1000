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
    assert_eq!(shown.selected_heading, 120);
    assert_eq!(
        shown.altimeter,
        AltimeterSetting::InchesOfMercury { hundredths: 3_015 }
    );
    assert_eq!(shown.selected_altitude.feet, Some(8_500));

    beside.take(softkey(6));
    hear(&mut beside, micros + 40_000, 20_000);
    assert_eq!(
        beside.left().unwrap().unit.shown().course.degrees,
        Some(222)
    );
    beside.take(softkey(6));
    hear(&mut beside, micros + 60_000, 20_000);
    assert_eq!(
        beside.left().unwrap().unit.shown().course.degrees,
        Some(360)
    );
}

#[test]
fn clock_set_clears_pending_dial_changes() {
    let (mut beside, micros) = flying();
    push_changes(&mut beside, false, vec![Act::SelectHeading(250)]);
    push_changes(&mut beside, true, Vec::new());
    hear(&mut beside, micros + 20_000, 20_000);
    assert_eq!(beside.left().unwrap().unit.shown().selected_heading, 360);
}
