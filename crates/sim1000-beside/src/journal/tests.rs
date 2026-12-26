// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Readings;
use avionics_base::time::Time;
use sim1000_avionics::engine_strip::{Counted, Pointer};
use sim1000_avionics::multi_function_unit::MultiFunctionUnit;
use sim1000_avionics::unit::{Act, FlightUnit};
use sim1000_avionics::utility::Scheduler;

use super::*;

fn running(unit: &FlightUnit) -> Option<Running<'_>> {
    Some(Running { unit, steps: 1 })
}

fn right(unit: &MultiFunctionUnit) -> Option<Running<'_, MultiFunctionUnit>> {
    Some(Running { unit, steps: 1 })
}

#[test]
fn only_what_changes_is_told() {
    let now = Time::from_micros(0);
    let nothing = Readings::NONE;
    let mut new = Counted::default();
    let mut unit = FlightUnit::new(now);
    let mut other = MultiFunctionUnit::new(now);
    let mut journal = Journal::default();
    assert_eq!(journal.note(None, None), [true, true]);
    assert_eq!(journal.note(None, None), [false, false]);
    assert_eq!(journal.note(running(&unit), None), [true, false]);
    assert_eq!(journal.note(running(&unit), right(&other)), [false, true]);
    unit.step(
        now,
        &nothing,
        &mut Scheduler::default(),
        [Act::AltimeterSetting(1)],
    )
    .unwrap();
    assert_eq!(journal.note(running(&unit), right(&other)), [true, false]);
    other
        .step(now, &nothing, &mut new, [Act::SmallFms(2)])
        .unwrap();
    assert_eq!(journal.note(running(&unit), right(&other)), [false, true]);
    assert_eq!(journal.note(None, None), [true, true]);
}

#[test]
fn the_log_names_what_the_strip_has_crossed_out() {
    let known = Pointer {
        at: Some(1.0),
        is_dark: true,
    };
    let strip = EngineStrip {
        speed: known,
        fuel: [known, Pointer::default()],
        volts: [None, Some(28.0)],
        amperes: [Some(0.0); 2],
        ..EngineStrip::default()
    };
    let names = "fuel flow, oil pressure, oil temperature, exhaust, right tank, main bus";
    assert_eq!(lost(&strip), names);
}
