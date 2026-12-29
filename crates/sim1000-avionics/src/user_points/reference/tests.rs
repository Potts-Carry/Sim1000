// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::earth::wrap_180;

use super::*;

const EVERYWHERE: Variation = Variation(|_| Some(10.0));
const NOWHERE: Variation = Variation(|_| None);

/// A radial of a VOR there.
fn radial(at: [f64; 2], tenths: u16) -> Radial {
    let [north, east] = at;
    Radial {
        ident: Ident::new("TOP").unwrap(),
        kind: PointKind::Vor,
        at: LatLon::new(north, east),
        tenths,
    }
}

fn along(at: [f64; 2], tenths: u16, far: u16) -> LatLon {
    let reference = Reference::Distance(Some((radial(at, tenths), far)));
    reference.place(EVERYWHERE).unwrap().unwrap()
}

fn cross(one: Radial, other: Radial) -> Result<Option<LatLon>, NoPlace> {
    Reference::Radials([one, other]).place(EVERYWHERE)
}

/// How far two courses lie apart, degrees.
fn apart(one: f64, other: f64) -> f64 {
    wrap_180(one - other).abs()
}

/// Measured back from the station, and also close to a pole and over the date line.
#[test]
fn a_radial_and_a_distance_lead_there() {
    for at in [
        [0.0, 0.0],
        [39.1, -95.5],
        [-45.0, 179.9],
        [51.0, -179.9],
        [89.5, 20.0],
        [-89.9, 0.0],
    ] {
        for (tenths, far) in [(0, 1), (0, 9_999), (900, 600), (1_827, 261), (3_599, 9_999)] {
            let from = radial(at, tenths).at;
            let there = along(at, tenths, far);
            assert!(there.is_on_earth(), "{there:?}");
            assert!((from.distance_nm(there) - f64::from(far) / 10.0).abs() < 1e-6);
            let magnetic = from.course_deg(there) - 10.0;
            assert!(apart(magnetic, f64::from(tenths) / 10.0) < 1e-6, "{at:?}");
        }
        // Without a distance it is the station itself.
        assert!(along(at, 1_234, 0).distance_nm(radial(at, 0).at) < 1e-6);
    }
}

#[test]
fn two_radials_lead_to_where_they_meet() {
    for [at, other] in [
        [[39.0, -95.0], [40.0, -94.0]],
        [[10.0, 179.5], [10.5, -179.8]],
        [[88.0, 0.0], [88.0, 120.0]],
    ] {
        let there = along(at, 450, 900);
        let [one, other] = [radial(at, 450), radial(other, 0)];
        let magnetic = wrap_360(other.at.course_deg(there) - 10.0);
        let other = other.turned_to(tenths(magnetic).unwrap()).unwrap();
        let met = cross(one, other).unwrap().unwrap();
        // The second one is rounded to a tenth of a degree.
        assert!(met.distance_nm(there) < 0.5, "{met:?} {there:?}");
        for from in [one, other] {
            let magnetic = from.at.course_deg(met) - 10.0;
            assert!(apart(magnetic, f64::from(from.tenths) / 10.0) < 1e-6);
        }
    }
}

/// Behind a station there is no place: a radial leads one way only.
#[test]
fn radials_that_do_not_meet_make_no_place() {
    let (west, east) = ([0.0, 0.0], [0.0, 1.0]);
    // True north and somewhat to the east of it, which comes from the magnetic 350 degrees.
    let north = 3_500;
    let meets = |one, other| cross(radial(west, one), radial(east, other));
    assert!(meets(north + 50, north - 50).is_ok());
    for (one, other) in [
        // Away from each other, along each other, and both from one station.
        (north - 50, north + 50),
        (800, 800),
        (800, 2_600),
        (2_600, 800),
    ] {
        assert_eq!(meets(one, other), Err(NoPlace::NoCrossing), "{one} {other}");
    }
    let same = cross(radial(west, 100), radial(west, 200));
    assert_eq!(same, Err(NoPlace::NoCrossing));
}

#[test]
fn a_small_angle_and_a_long_way_make_no_place() {
    // Sixty miles apart, both to the north, the one from the east turned to the other by so many tenths.
    let meets = |tenths: u16| {
        cross(
            radial([0.0, 0.0], 3_500),
            radial([0.0, 1.0], 3_500 - tenths),
        )
    };
    assert!(meets(100).unwrap().is_some());
    let far = |tenths| meets(tenths).map(|at| at.unwrap().distance_nm(LatLon::new(0.0, 0.0)));
    assert!((970.0..1_000.0).contains(&far(34).unwrap()));
    assert_eq!(far(33), Err(NoPlace::NoCrossing));
    // Six miles apart it is near enough, and the angle decides.
    let meets = |tenths: u16| {
        cross(
            radial([0.0, 0.0], 3_500),
            radial([0.0, 0.1], 3_500 - tenths),
        )
    };
    assert!(meets(10).is_ok());
    assert_eq!(meets(9), Err(NoPlace::NoCrossing));
}

/// The box for the distance could not say how far the place is, whichever of the two is the far one.
///
/// [2: WPT-121 limit]
#[test]
fn a_place_that_is_far_from_either_station_is_none() {
    for (east, meets) in [(16.5, true), (16.8, false)] {
        let there = LatLon::new(1.0, east);
        let [far, near] = [[0.0, 0.0], [0.0, east]].map(|at| {
            let magnetic = LatLon::new(at[0], at[1]).course_deg(there) - 10.0;
            radial(at, (magnetic.rem_euclid(360.0) * 10.0).round() as u16)
        });
        for [one, other] in [[far, near], [near, far]] {
            assert_eq!(cross(one, other).is_ok(), meets, "{east}");
        }
    }
}

#[test]
fn where_magnetic_north_is_not_known_no_place_follows() {
    let from = radial([0.0, 0.0], 0);
    for reference in [
        Reference::Distance(Some((from, 10))),
        Reference::Radials([from, radial([0.0, 1.0], 2_700)]),
    ] {
        assert_eq!(reference.place(NOWHERE), Err(NoPlace::NoVariation));
    }
    for nothing in [Reference::Place, Reference::Distance(None)] {
        assert_eq!(nothing.place(NOWHERE), Ok(None));
    }
}

#[test]
fn a_radial_has_the_tenths_of_one_circle() {
    let from = radial([0.0, 0.0], 5);
    let turned = |tenths| from.turned_to(tenths).map(|from| from.tenths);
    let all = [0, 3_599, 3_600, 3_601].map(turned);
    assert_eq!(all, [Some(0), Some(3_599), Some(0), None]);
    let written = [0, 1, 3_599].map(|tenths| radial([0.0, 0.0], tenths).written_tenths());
    assert_eq!(written, [3_600, 1, 3_599]);

    // A hair to the west of magnetic north is north, and not 360.0 beside a radial of 0.0.
    let station = Waypoint::of_the_database(
        &avionics_base::navdata::NavPoint::new(from.ident, from.kind, from.at),
        &avionics_base::navdata::EmptyNavDb,
    );
    let there = from.at.moved(9.99, 60.0);
    let through = Radial::through(&station, there, EVERYWHERE).unwrap();
    assert_eq!(through.tenths, 0);
    assert_eq!(Radial::through(&station, there, NOWHERE), None);
}
