// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const AT: LatLon = LatLon::new(39.1, -94.6);

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

fn names(points: &UserPoints) -> Vec<&str> {
    points.all().iter().map(|one| one.ident.as_str()).collect()
}

/// [2: WPT-059 limit]
#[test]
fn there_is_room_for_a_thousand() {
    let mut points = UserPoints::default();
    for number in (0..MOST).rev() {
        assert!(points.make(ident(&format!("P{number:03}")), AT));
    }
    assert_eq!(points.all().len(), 1_000);
    assert!(!points.make(ident("NEXT"), AT));
    assert!(points.get(ident("NEXT")).is_none());
    // In the order of their names, though the last was made first.
    assert_eq!(names(&points)[..2], ["P000", "P001"]);
}

#[test]
fn a_name_is_there_once_and_every_point_is_on_the_earth() {
    let mut points = UserPoints::default();
    assert!(points.make(ident("HOME"), AT));
    assert!(!points.make(ident("HOME"), LatLon::new(0.0, 0.0)));
    assert_eq!(points.get(ident("HOME")).unwrap().at, AT);
    assert!(!points.make(Ident::EMPTY, AT));
    for nowhere in [LatLon::new(91.0, 0.0), LatLon::new(f64::NAN, 0.0)] {
        assert!(!points.make(ident("LOST"), nowhere));
    }
    assert_eq!(names(&points), ["HOME"]);
}

/// [2: WPT-062] [2: WPT-063]
#[test]
fn the_temporary_ones_go_with_the_power() {
    let mut points = UserPoints::default();
    for name in ["BBB", "AAA", "CCC"] {
        assert!(points.make(ident(name), AT));
    }
    for name in ["AAA", "BBB", "BBB", "NONE"] {
        points.turn_temporary(ident(name));
    }
    assert_eq!(names(&points), ["AAA", "BBB", "CCC"]);
    points.lose_power();
    assert_eq!(names(&points), ["BBB", "CCC"]);
    points.delete(ident("BBB"));
    points.delete(ident("NONE"));
    assert_eq!(names(&points), ["CCC"]);
}
