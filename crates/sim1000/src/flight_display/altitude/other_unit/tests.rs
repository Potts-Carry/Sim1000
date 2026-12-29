// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Feet, Reading};
use sim1000_avionics::flight_display::{FlightDisplay, Settings};
use sim1000_avionics::selected_altitude::SelectedAltitude;

use super::*;
use crate::seen::{Seen, areas, instrument, is, words as words_of};

fn told(unit: HeightUnit, altitude: Reading<Feet>, selected: Option<i32>, on: bool) -> Vec<Seen> {
    let display = FlightDisplay {
        altitude,
        height_unit: unit,
        settings: Settings {
            has_other_unit: on,
            ..Settings::default()
        },
        selected_altitude: SelectedAltitude {
            feet: selected,
            ..SelectedAltitude::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 3)
}

/// What stands in one of the two boxes.
fn within(seen: &[Seen], field: Rect, colour: Rgba8) -> String {
    let inside = |y: f32| (field.y..field.bottom()).contains(&y);
    let all = words_of(seen, colour).into_iter();
    all.filter(|(_, [x, y])| *x > field.x && inside(*y))
        .map(|(text, _)| text)
        .collect()
}

/// [2: PFD-041]
#[test]
fn both_altitudes_stand_in_the_other_unit_too_and_the_scale_stays() {
    for (unit, feet, selected, wanted) in [
        (HeightUnit::Feet, 5_000.0, 5_000, ["1524M", "1524M"]),
        (HeightUnit::Feet, 1_120.0, 1_000, ["305M", "341M"]),
        (HeightUnit::Feet, -100.0, -200, ["-61M", "-30M"]),
        (HeightUnit::Meters, 5_249.0, 5_249, ["5249FT", "5249FT"]),
    ] {
        let with = told(unit, is(feet), Some(selected), true);
        let [above, over_pointer] = wanted;
        assert_eq!(within(&with, SELECTED, CYAN), above, "{feet}");
        assert_eq!(within(&with, PRESENT, WHITE), over_pointer, "{feet}");
        // All that is there without the boxes is there with them.
        let without = told(unit, is(feet), Some(selected), false);
        assert!(within(&without, SELECTED, CYAN).is_empty());
        assert!(without.iter().all(|one| with.contains(one)));
    }
}

/// [2: PFD-041]
#[test]
fn the_box_of_the_selected_altitude_hangs_under_the_large_one() {
    let boxes = |on| {
        let seen = told(HeightUnit::Feet, is(5_000.0), Some(5_000), on);
        areas(&seen, BOX)
    };
    let (with, without) = (boxes(true), boxes(false));
    let new: Vec<_> = with.iter().filter(|one| !without.contains(one)).collect();
    assert!(
        new.iter().any(|corners| corners[0] == [727.2, 115.0]),
        "{new:?}"
    );
}

/// [2: PFD-041 invalid] [2: PFD-248]
#[test]
fn what_is_not_there_has_no_box() {
    let seen = told(HeightUnit::Feet, Reading::no_data(), Some(5_000), true);
    assert!(within(&seen, SELECTED, CYAN).is_empty());
    assert!(within(&seen, PRESENT, WHITE).is_empty());
    let seen = told(HeightUnit::Feet, is(5_000.0), None, true);
    assert!(within(&seen, SELECTED, CYAN).is_empty());
    assert_eq!(within(&seen, PRESENT, WHITE), "1524M");
}
