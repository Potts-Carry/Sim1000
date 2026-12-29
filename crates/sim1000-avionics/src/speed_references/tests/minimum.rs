// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude in the window.

use avionics_base::readings::{AirData, Airframe, Message, Range, Reading, UnitKind};
use core::time::Duration;

use super::*;
use crate::minimum_altitude::{MinimumAltitude, Stage};
use crate::selected_altitude;

/// The window with the cursor on the minimum altitude, which is switched on, and then on its figures.
const FIGURES: [Act; 4] = [PRESS, Act::LargeFms(8), Act::SmallFms(1), Act::Enter];

/// [2: PFD-195] [2: PFD-196 normal] [2: PFD-259]
#[test]
fn it_is_switched_on_and_its_figures_come_into_the_window() {
    let shown = |acts: &[Act]| after(acts).settings.minimum.map(|minimum| minimum.feet);
    let to_it = [PRESS, Act::LargeFms(8)];
    assert_eq!((field(&to_it), shown(&to_it)), (Some(Field::Minimum), None));
    // Its figures cannot be reached while it is off.
    assert_eq!(
        field(&[&to_it[..], &[Act::Enter]].concat()),
        Some(Field::FlightId)
    );
    assert_eq!(shown(&[&to_it[..], &[Act::SmallFms(0)]].concat()), None);
    assert_eq!(
        (field(&FIGURES), shown(&FIGURES)),
        (Some(Field::MinimumFeet), Some(0))
    );
    let still_on = [&to_it[..], &[Act::SmallFms(1), Act::SmallFms(0)]].concat();
    assert_eq!(shown(&still_on), Some(0));
    let set = [&FIGURES[..], &[Act::SmallFms(118)]].concat();
    assert_eq!(shown(&set), Some(1_180));
    assert_eq!(speeds(&set), FIRST);
    let closed = [&set[..], &[PRESS]].concat();
    assert_eq!((field(&closed), shown(&closed)), (None, Some(1_180)));
    let off = [&set[..], &[Act::LargeFms(-1), Act::SmallFms(-1)]].concat();
    assert_eq!((field(&off), shown(&off)), (Some(Field::Minimum), None));
}

/// [2: PFD-040] [2: PFD-189, PFD-191, PFD-193]
#[test]
fn it_goes_by_the_altitude_and_the_altitude_knob_finds_it() {
    let mut unit = FlightUnit::new(Time::START);
    let mut counted = Counted::default();
    let mut now = Time::START;
    let mut at = |feet: f64, on_ground: bool, act: Option<Act>| {
        now = now.after(Duration::from_millis(100));
        let air = [Message::measured(
            now,
            UnitKind::AirData,
            1,
            AirData {
                pressure_altitude: Reading::measured(feet, Range::new(-1e5, 1e5).unwrap()),
                ..AirData::default()
            },
        )];
        let airframe = Message::measured(
            now,
            UnitKind::Airframe,
            1,
            Airframe {
                on_ground: Reading::told(on_ground),
                ..Airframe::default()
            },
        );
        let readings = Readings {
            air: &air,
            airframe: Some(airframe),
            ..Readings::NONE
        };
        unit.step(now, &readings, &mut counted, act).unwrap();
        *unit.shown()
    };
    at(0.0, true, None);
    for act in FIGURES {
        at(0.0, true, Some(act));
    }
    let stage = |shown: &FlightDisplay| shown.settings.minimum.map(|minimum| minimum.stage);
    assert_eq!(
        stage(&at(0.0, true, Some(Act::SmallFms(118)))),
        Some(Stage::Set)
    );
    // What the aircraft is above it on the ground does not count.
    assert_eq!(stage(&at(2_000.0, true, None)), Some(Stage::Set));
    assert_eq!(stage(&at(500.0, false, None)), Some(Stage::Set));
    assert_eq!(stage(&at(2_000.0, false, None)), Some(Stage::Set));
    let reached = MinimumAltitude {
        feet: 1_180,
        stage: Stage::Reached,
        ..MinimumAltitude::default()
    };
    assert_eq!(at(1_100.0, false, None).settings.minimum, Some(reached));
    // The first click counts from the hundred next to the altitude.
    let shown = at(1_100.0, false, Some(Act::SmallAltitude(1)));
    let is = selected_altitude::SelectedAltitude {
        feet: Some(1_180),
        stage: selected_altitude::Stage::Reached,
        is_dark: false,
    };
    assert_eq!(shown.selected_altitude, is);
}
