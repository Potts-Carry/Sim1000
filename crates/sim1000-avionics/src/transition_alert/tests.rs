// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::setup::TransitionAlert;

const LOCAL: AltimeterSetting = AltimeterSetting::InchesOfMercury { hundredths: 3_020 };
const OTHER: AltimeterSetting = AltimeterSetting::InchesOfMercury { hundredths: 3_021 };
const STANDARD: AltimeterSetting = AltimeterSetting::Standard;

/// By the local setting the altitude is this much higher than by the standard pressure.
const HIGHER_FT: f64 = 260.0;

fn at(pressure_ft: f64) -> Option<Height> {
    Some(Height {
        altitude_ft: pressure_ft + HIGHER_FT,
        pressure_ft,
    })
}

/// By the altitude that is shown with the local setting.
fn shown(altitude_ft: f64) -> Option<Height> {
    at(altitude_ft - HIGHER_FT)
}

/// The altimeter shows altitudes above the sea.
const fn by(setting: AltimeterSetting) -> By {
    By {
        setting,
        zero_ft: 0,
    }
}

/// Whether it flashes after each of these steps.
fn flown<const STEPS: usize>(
    wanted: Transition,
    steps: [(Option<Height>, AltimeterSetting); STEPS],
) -> [bool; STEPS] {
    let mut watch = Watch::default();
    steps.map(|(height, setting)| {
        watch.step(height, by(setting), wanted);
        watch.flashes()
    })
}

/// [2: PFD-269]
#[test]
fn it_flashes_on_the_way_up_from_two_hundred_feet_below() {
    let climb = [17_700.0, 17_799.0, 17_800.0, 18_500.0, 17_000.0];
    let climb = climb.map(|feet| (shown(feet), LOCAL));
    let flashes = flown(Transition::default(), climb);
    assert_eq!(flashes, [false, false, true, true, true]);
    // On the way down nothing flashes with this setting.
    let descent = [18_900.0, 18_200.0, 17_000.0].map(|feet| (shown(feet), LOCAL));
    assert_eq!(flown(Transition::default(), descent), [false; 3]);
}

/// [2: PFD-269]
#[test]
fn it_flashes_on_the_way_down_from_two_hundred_feet_above() {
    let descent = [18_300.0, 18_201.0, 18_200.0, 17_000.0, 18_500.0];
    let descent = descent.map(|feet| (at(feet), STANDARD));
    let flashes = flown(Transition::default(), descent);
    assert_eq!(flashes, [false, false, true, true, true]);
    let climb = [17_000.0, 17_800.0, 18_500.0].map(|feet| (at(feet), STANDARD));
    assert_eq!(flown(Transition::default(), climb), [false; 3]);
}

#[test]
fn any_change_of_the_setting_ends_it() {
    for changed in [OTHER, STANDARD] {
        let steps = [
            (shown(17_700.0), LOCAL),
            (shown(17_900.0), LOCAL),
            (shown(17_950.0), changed),
            (shown(18_050.0), changed),
        ];
        let flashes = flown(Transition::default(), steps);
        assert_eq!(flashes, [false, true, false, false], "{changed:?}");
    }
}

/// The altitude that is shown jumps with the setting, and nobody has climbed.
#[test]
fn a_setting_that_moves_the_altitude_past_it_is_no_climb() {
    let steps = [(at(17_600.0), STANDARD), (at(17_600.0), LOCAL)];
    assert_eq!(flown(Transition::default(), steps), [false; 2]);
}

#[test]
fn an_alert_that_is_not_wanted_does_not_flash() {
    let off = |at| TransitionAlert { is_on: false, at };
    let usual = Transition::default();
    let up = [17_700.0, 17_900.0].map(|feet| (shown(feet), LOCAL));
    let down = [18_300.0, 18_100.0].map(|feet| (at(feet), STANDARD));
    let no_altitude = Transition {
        altitude: off(18_000),
        ..usual
    };
    assert_eq!(flown(no_altitude, up), [false; 2]);
    assert_eq!(flown(no_altitude, down), [false, true]);
    let no_level = Transition {
        level: off(180),
        ..usual
    };
    assert_eq!(flown(no_level, up), [false, true]);
    assert_eq!(flown(no_level, down), [false; 2]);
    // One that is switched off while it flashes stops.
    let mut watch = Watch::default();
    for (height, setting) in up {
        watch.step(height, by(setting), usual);
    }
    watch.step(shown(17_900.0), by(LOCAL), no_altitude);
    assert!(!watch.flashes());
}

/// [2: PFD-270 invalid]
#[test]
fn a_transition_that_is_passed_while_the_height_is_lost_is_not_missed() {
    let steps = [
        (shown(17_700.0), LOCAL),
        (None, LOCAL),
        (shown(18_100.0), LOCAL),
        (None, LOCAL),
    ];
    let flashes = flown(Transition::default(), steps);
    assert_eq!(flashes, [false, false, true, true]);
    // With its first height an aircraft has not climbed.
    let begins = [(None, LOCAL), (shown(18_100.0), LOCAL)];
    assert_eq!(flown(Transition::default(), begins), [false; 2]);
}

/// The same height is told from another zero. That is no climb, and what flashes goes on until the setting is
/// changed.
#[test]
fn another_zero_is_neither_a_climb_nor_a_new_setting() {
    let from = |zero_ft| By {
        zero_ft,
        ..by(LOCAL)
    };
    let mut watch = Watch::default();
    let mut step = |feet, zero_ft| {
        watch.step(shown(feet), from(zero_ft), Transition::default());
        watch.flashes()
    };
    assert!(!step(17_000.0, 0));
    assert!(!step(18_500.0, 1_500));
    assert!(!step(17_000.0, 0));
    assert!(step(17_900.0, 0));
    assert!(step(19_400.0, 1_500));
}
