// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const HERE: LatLon = LatLon {
    lat_deg: 50.0,
    lon_deg: 8.0,
};

fn is(degrees: f64) -> Reading<Degrees> {
    Reading::measured(degrees, EITHER_SIDE.unwrap())
}

fn heading(degrees: f64) -> Reading<Bearing> {
    Reading::measured(degrees, Range::new(0.0, 360.0).unwrap())
}

#[test]
fn a_magnetic_direction_is_turned_by_how_far_the_norths_are_apart() {
    for (magnetic, east, turned) in [
        (100.0, 4.0, 104.0),
        (100.0, -10.0, 90.0),
        (358.0, 4.0, 2.0),
        (3.0, -10.0, 353.0),
    ] {
        let near = |is: Option<f64>| (is.unwrap() - turned).abs() < 1e-9;
        assert!(near(North::True.turned(magnetic, Some(Degrees(east)))));
        let measured = North::True.measured(heading(magnetic), is(east));
        assert!(near(measured.valid().map(|to| to.0)), "{measured:?}");
        let whole = North::True.whole(magnetic as u16, Some(Degrees(east)));
        assert_eq!(whole, Some(turned as u16));
        // Magnetic ones stay.
        assert_eq!(
            North::Magnetic.turned(magnetic, Some(Degrees(east))),
            Some(magnetic)
        );
        assert_eq!(
            North::Magnetic.measured(heading(magnetic), is(east)),
            heading(magnetic)
        );
    }
    // North has 360 degrees and not none.
    assert_eq!(North::True.whole(10, Some(Degrees(-10.0))), Some(360));
}

#[test]
fn true_north_is_nowhere_off_and_known_everywhere() {
    let nobody = Variation(|_| None);
    assert_eq!((North::True.everywhere(nobody).0)(HERE), Some(0.0));
    assert_eq!((North::Magnetic.everywhere(nobody).0)(HERE), None);
    assert_eq!(North::True.east(Reading::no_data()).valid().unwrap().0, 0.0);
    assert_eq!(North::Magnetic.east(is(4.0)), is(4.0));
    assert!(North::Magnetic.east(Reading::no_data()).valid().is_none());
}

/// Nothing magnetic is passed off as a direction from true north.
#[test]
fn a_magnetic_direction_is_not_known_from_true_north_without_the_variation() {
    assert_eq!(North::True.turned(100.0, None), None);
    assert_eq!(North::True.whole(100, None), None);
    let lost = North::True.measured(heading(100.0), Reading::no_data());
    assert!(lost.valid().is_none());
    assert_eq!(North::Magnetic.whole(100, None), Some(100));
}
