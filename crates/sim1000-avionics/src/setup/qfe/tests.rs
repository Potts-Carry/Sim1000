// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const INCHES: AltimeterSetting = AltimeterSetting::InchesOfMercury { hundredths: 2_992 };
const HECTOPASCALS: AltimeterSetting = AltimeterSetting::Hectopascals { whole: 1_013 };
const STANDARD: AltimeterSetting = AltimeterSetting::Standard;

#[test]
fn an_elevation_is_told_to_the_nearest_foot() {
    for (feet, wanted) in [
        (655.4, Some(655)),
        (655.6, Some(656)),
        (0.0, Some(0)),
        (-10.6, Some(-11)),
        (-0.4, Some(0)),
        (-2_000.0, Some(-2_000)),
        (20_000.0, Some(20_000)),
        (-2_001.0, None),
        (20_001.0, None),
        (f64::NAN, None),
        (f64::INFINITY, None),
    ] {
        assert_eq!(elevation(feet), wanted, "{feet}");
    }
}

#[test]
fn it_is_active_with_every_setting_but_the_standard_one() {
    let on = Qfe {
        elevation_ft: Some(-500),
        is_on: true,
        ..Qfe::NONE
    };
    for (setting, mode, zero_ft) in [
        (INCHES, QfeMode::Active, -500),
        (HECTOPASCALS, QfeMode::Active, -500),
        (STANDARD, QfeMode::Armed, 0),
    ] {
        assert_eq!(
            (on.mode(setting), on.zero_ft(setting)),
            (Some(mode), zero_ft)
        );
        for off in [
            Qfe { is_on: false, ..on },
            Qfe {
                elevation_ft: None,
                ..on
            },
        ] {
            assert_eq!((off.mode(setting), off.zero_ft(setting)), (None, 0));
        }
    }
}

#[test]
fn only_going_over_to_the_standard_setting_ends_it() {
    let all = [INCHES, HECTOPASCALS, STANDARD];
    for before in all {
        for now in all {
            let mut on = Qfe {
                elevation_ft: Some(100),
                is_on: true,
                ..Qfe::NONE
            };
            on.hear(before, now);
            let goes_over = before != STANDARD && now == STANDARD;
            assert_eq!(on.is_on, !goes_over, "{before:?} {now:?}");
            assert_eq!(on.elevation_ft, Some(100));
        }
    }
}
