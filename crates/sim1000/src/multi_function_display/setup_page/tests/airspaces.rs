// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box that says of which airspaces the crew hears.

use super::*;
use crate::multi_function_display::named_box::tests::boxes;

/// [2: ASP-003] [2: ASP-011]
#[test]
fn the_box_has_the_buffer_and_a_switch_for_each_kind() {
    let lines = |setup: AirspaceAlerts| {
        let mut page = page();
        page.setup.airspaces = setup;
        let seen = told(page).remove(0);
        let names: Vec<_> = texts(&seen, WHITE)
            .into_iter()
            .map(|(word, _)| word)
            .collect();
        assert!(names.contains(&AIRSPACES.name.to_owned()));
        let [_, top, _, foot] = boxes(&seen)
            .find(|[left, top, ..]| *left > 400.0 && *left < 500.0 && *top > 190.0)
            .unwrap();
        assert_eq!([top, foot], AIRSPACES.ends);
        [0, 1, 2, 3, 4, 5, 6].map(|number| line(&seen, &AIRSPACES, number))
    };
    let pair = |(all, cyan): (&str, &str)| (all.to_owned(), cyan.to_owned());
    let first = [
        ("Altitude Buffer200FT", "200FT"),
        ("CL B/TMA/AWYOff", "Off"),
        ("CL C/CTAOff", "Off"),
        ("CL A/DOff", "Off"),
        ("RestrictedOff", "Off"),
        ("MOA (Military)Off", "Off"),
        ("OtherOff", "Off"),
    ];
    assert_eq!(lines(AirspaceAlerts::default()), first.map(pair));
    // Each switch is that of its own line.
    let on = |change: fn(&mut AirspaceAlerts)| {
        let mut setup = AirspaceAlerts::default();
        change(&mut setup);
        let is = |(_, cyan): (String, String)| cyan == "On";
        lines(setup).map(is).iter().position(|is_on| *is_on)
    };
    let changes: [fn(&mut AirspaceAlerts); 6] = [
        |setup| setup.class_b = true,
        |setup| setup.class_c = true,
        |setup| setup.class_d = true,
        |setup| setup.restricted = true,
        |setup| setup.military = true,
        |setup| setup.other = true,
    ];
    assert_eq!(changes.map(on), [1, 2, 3, 4, 5, 6].map(Some));
}
