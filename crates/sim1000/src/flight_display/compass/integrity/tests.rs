// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::navigation_status::NavigationStatus;

use super::*;
use crate::seen::{Seen, areas, instrument, texts};

/// The compass and what is beside it with this to say of the position.
fn told(integrity: Integrity, is_unusual: bool) -> Vec<Seen> {
    let display = FlightDisplay {
        is_unusual,
        navigation: NavigationStatus {
            integrity,
            ..NavigationStatus::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 5)
}

/// The areas of this colour at the right of the compass card. The boxes above it have the same ground.
fn beside(seen: &[Seen], colour: Rgba8) -> Vec<Vec<[f32; 2]>> {
    let mut all = areas(seen, colour);
    all.retain(|area| {
        area.iter()
            .all(|[x, _]| *x > CENTRE.x + crate::flight_display::compass::form::RADIUS)
    });
    all
}

/// The left, upper, right and lower edge of the only area of this colour there.
fn edges(seen: &[Seen], colour: Rgba8) -> [f32; 4] {
    let areas = beside(seen, colour);
    let [area] = &areas[..] else {
        panic!("{areas:?}");
    };
    let xs = area.iter().map(|[x, _]| *x);
    let ys = area.iter().map(|[_, y]| *y);
    [
        xs.clone().fold(f32::INFINITY, f32::min),
        ys.clone().fold(f32::INFINITY, f32::min),
        xs.fold(f32::NEG_INFINITY, f32::max),
        ys.fold(f32::NEG_INFINITY, f32::max),
    ]
}

fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = texts(seen, colour).into_iter();
    all.map(|(text, _)| text)
        .filter(|text| ["GPS LOI", "GPS", "INTEG OK"].contains(&text.as_str()))
        .collect()
}

/// [2: SYS-086 failure] [2: PFD-199]
#[test]
fn the_sign_stands_at_the_right_of_the_compass() {
    for is_unusual in [false, true] {
        let lost = told(Integrity::Lost, is_unusual);
        assert_eq!(words(&lost, BLACK), ["GPS LOI"]);
        let [left, top, right, bottom] = edges(&lost, AMBER);
        assert!(right < 720.0);
        assert!((right - left - 84.0).abs() < 0.1 && (bottom - top - 23.0).abs() < 0.1);

        let restored = told(Integrity::Restored, is_unusual);
        assert_eq!(words(&restored, WHITE), ["GPS", "INTEG OK"]);
        let [left, top, right, bottom] = edges(&restored, SIGN);
        assert!(right < 720.0);
        assert!((right - left - 101.0).abs() < 0.1 && (bottom - top - 43.0).abs() < 0.1);
    }
}

/// [2: SYS-086, PFD-199]
#[test]
fn there_is_no_sign_while_all_is_well() {
    let seen = told(Integrity::Normal, false);
    assert!(words(&seen, BLACK).is_empty() && words(&seen, WHITE).is_empty());
    assert!(beside(&seen, SIGN).is_empty());
}
