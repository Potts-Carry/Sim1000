// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

extern crate std;

use std::vec::Vec;

use super::*;

/// A map of 100 nautical miles about this place.
fn view(lat_deg: f64, lon_deg: f64) -> View {
    let range = (0..4).fold(MapRange::FIRST, |range, _| range.turned(1));
    assert_eq!(range.figure(), 100.0);
    View {
        now: Time::START,
        at: LatLon::new(lat_deg, lon_deg),
        range,
        detail: Detail::All,
    }
}

/// What is near is told by its way over the ground: a degree to the east is short far to the north, and the date line is
/// no border.
#[test]
fn places_are_compared_by_the_way_between_them() {
    for (middle, near, farther) in [
        ([60.0, 10.0], [60.0, 11.0], [60.6, 10.0]),
        ([0.0, 10.0], [0.6, 10.0], [0.0, 11.0]),
        ([10.0, 179.9], [10.0, -179.9], [10.0, 179.0]),
        ([10.0, -179.9], [10.0, 179.9], [10.0, -179.0]),
    ] {
        let far = |[north, east]: [f64; 2]| {
            let far = view(middle[0], middle[1]).far(LatLon::new(north, east));
            far.unwrap()
        };
        assert!(far(near) < far(farther), "{near:?}");
    }
}

/// Every place that is on the map lies in one of the fields. Those at the date line are on both of its sides, and none is
/// wider than it has to be.
#[test]
fn the_fields_hold_all_of_the_region() {
    for (north, east, many) in [
        (0.0, 0.0, 1),
        (50.0, 0.0, 1),
        (-50.0, 0.0, 1),
        (10.0, 179.0, 2),
        (10.0, -179.0, 2),
        (84.9, 0.0, 1),
        (-84.9, 170.0, 2),
    ] {
        let view = view(north, east);
        let fields: Vec<_> = view.fields().collect();
        assert_eq!(fields.len(), many, "{north} {east}");
        let wide: f64 = fields
            .iter()
            .map(|[from, to]| to.lon_deg - from.lon_deg)
            .sum();
        assert!((wide - 2.0 * view.reach()).abs() < 1e-6, "{wide}");
        for [from, to] in &fields {
            assert!(is_on_maps(*from) && is_on_maps(*to), "{from:?} {to:?}");
        }
        for course in 0..36 {
            let at = view.at.moved(f64::from(course) * 10.0, 300.0);
            let is_in = |[from, to]: &[LatLon; 2]| {
                (from.lat_deg..=to.lat_deg).contains(&at.lat_deg)
                    && (from.lon_deg..=to.lon_deg).contains(&at.lon_deg)
            };
            let is_there = view.far(at).is_some();
            assert!(
                !is_there || fields.iter().any(is_in),
                "{north} {east} {at:?}"
            );
            assert!(is_there || at.lat_deg.abs() > 60.0, "{north} {east} {at:?}");
        }
    }
    // Round the whole earth it is one again.
    assert_eq!(view(84.9, 170.0).fields().count(), 2);
    let mut wide = view(80.0, 170.0);
    wide.range = wide.range.turned(20);
    let whole = wide.fields().map(|[from, to]| [from.lon_deg, to.lon_deg]);
    assert_eq!(whole.collect::<Vec<_>>(), [[-180.0, 180.0]]);
}

/// A long leg over the middle of the map is nearer than a short one beside it.
#[test]
fn a_leg_is_as_near_as_its_nearest_place() {
    let view = view(40.0, 179.9);
    let far =
        |ends: [[f64; 2]; 2]| view.far_from_leg(ends.map(|[north, east]| LatLon::new(north, east)));
    let over = far([[36.0, -176.0], [44.0, 176.0]]).unwrap();
    let beside = far([[41.0, 179.0], [41.0, 178.0]]).unwrap();
    assert!(over < beside, "{over} {beside}");
    assert_eq!(far([[40.0, 179.9]; 2]), Some(0.0));
    assert_eq!(far([[70.0, 179.0], [71.0, 170.0]]), None);
    // It is in the circle in which a database is asked.
    let south = view.at.moved(180.0, view.farthest_nm());
    assert!(view.far(south).is_none());
}

/// It is asked anew before a corner of the map is outside the region, also where the scale grows on the way.
#[test]
fn the_region_is_left_before_a_corner_is_empty() {
    for (north, course, first, last) in [
        (0.0, 90.0, 24.9, 25.1),
        (0.0, 0.0, 24.0, 25.1),
        (70.0, 0.0, 10.0, 22.0),
        (70.0, 180.0, 30.0, 60.0),
    ] {
        let asked = view(north, 0.0);
        let is_in = |far_nm| {
            let at = asked.at.moved(course, far_nm);
            View { at, ..asked }.is_in(&asked)
        };
        assert!(is_in(0.0) && is_in(first), "{north} {course}");
        assert!(!is_in(last), "{north} {course}");
    }
}
