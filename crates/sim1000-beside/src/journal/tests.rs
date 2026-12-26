// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::time::Time;
use sim1000_avionics::unit::{Act, FlightUnit};

use super::*;

fn running(unit: &FlightUnit) -> Option<Running<'_>> {
    Some(Running { unit, steps: 1 })
}

#[test]
fn only_what_changes_is_told() {
    let now = Time::from_micros(0);
    let mut unit = FlightUnit::new(now);
    let mut journal = Journal::default();
    assert!(journal.note(None));
    assert!(!journal.note(None));
    assert!(journal.note(running(&unit)));
    assert!(!journal.note(running(&unit)));
    let turned = [Act::AltimeterSetting(1)];
    unit.step(now, &avionics_base::readings::Readings::NONE, turned)
        .unwrap();
    assert!(journal.note(running(&unit)));
    assert!(journal.note(None));
}
