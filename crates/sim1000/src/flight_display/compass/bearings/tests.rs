// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Bearing, Reading};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{At, Seen, Shape, instrument, is, texts};

fn told(heading: Reading<Bearing>, pointers: [Option<Pointer>; 2]) -> Vec<Seen> {
    let display = FlightDisplay {
        heading,
        stations: sim1000_avionics::bearings::Stations {
            pointers,
            dme: None,
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 5)
}

fn pointer(which: Which, name: Option<Name>, to: Option<f64>) -> Option<Pointer> {
    Some(Pointer {
        source: Source::Radio(which),
        name,
        to: to.map(Placed::Measured),
        distance_nm: None,
    })
}

/// How far each place of the pointers is from the middle, and at what angle from straight up.
fn places(seen: &[Seen]) -> Vec<(f32, f32)> {
    let its = seen.iter().filter(|seen| seen.colour == BEARING);
    let all = its.flat_map(|seen| match &seen.shape {
        Shape::Line(points, _) => points.clone(),
        other => panic!("{other:?}"),
    });
    all.map(|[x, y]: At| {
        let (right, up) = (x - 460.0, 581.0 - y);
        let angle = right.atan2(up).to_degrees();
        (right.hypot(up), (angle + 360.0) % 360.0)
    })
    .collect()
}

/// How many rings there are of the size that the figure shows.
fn rings(seen: &[Seen]) -> usize {
    let is_ring = |seen: &&Seen| matches!(seen.shape, Shape::Arc(_, radius, _) if (radius - 81.0).abs() < 0.01);
    seen.iter().filter(is_ring).count()
}

/// [2: PFD-104, PFD-105, PFD-106]
#[test]
fn a_pointer_shows_the_way_outside_of_the_ring() {
    for (heading, to, wanted) in [
        (0.0, 90.0, 90.0),
        (103.0, 254.0, 151.0),
        (350.0, 10.0, 20.0),
    ] {
        for is_second in [false, true] {
            let one = pointer(Which::First, None, Some(to));
            let both = if is_second { [None, one] } else { [one, None] };
            let seen = told(is(heading), both);
            let places = places(&seen);
            assert_eq!(rings(&seen), 1);
            // Its lines begin at the ring, which lies outside of the farthest place of the bar.
            assert!(places.iter().all(|(far, _)| *far > RING - 0.1));
            let near = |far: f32, angle: f32| {
                let hits = places.iter().filter(|(its, turned)| {
                    (its - far).abs() < 0.1 && (turned - angle).abs() < 0.2
                });
                hits.count()
            };
            assert_eq!(near(TIP, wanted), 1, "{heading} {to}");
            assert_eq!(near(TAIL, (wanted + 180.0) % 360.0), 1, "{heading} {to}");
            // The single line lies in the middle and the double one beside it.
            assert_eq!(near(RING, wanted), usize::from(!is_second));
        }
    }
}

/// [2: PFD-107, PFD-109]
#[test]
fn each_window_stands_at_its_side_with_source_name_and_bearing() {
    let letters = Name::Letters(avionics_base::memory::Ident::new("TOP").unwrap());
    let seen = told(
        is(103.0),
        [
            pointer(Which::First, Some(letters), Some(253.6)),
            pointer(Which::Second, Some(Name::Frequency(117_800)), Some(359.7)),
        ],
    );
    let has = |colour, word: &str, on_the_left: bool| {
        let all = texts(&seen, colour);
        // The selected course stands above the compass and may have the same figures.
        let mut below = all.iter().filter(|(_, [_, y])| *y > 720.0);
        below.any(|(text, [x, _])| text == word && (*x < 460.0) == on_the_left)
    };
    assert!(has(CYAN, "NAV1", true) && has(CYAN, "NAV2", false));
    assert!(has(WHITE, "TOP", true) && has(WHITE, "117.80", false));
    assert!(has(MAGENTA, "254\u{b0}", true) && has(MAGENTA, "360\u{b0}", false));
}

/// [2: PFD-111 invalid]
#[test]
fn without_a_bearing_dashes_stand_in_the_window_and_there_is_no_pointer() {
    let gps = Pointer {
        source: Source::Satellites,
        name: None,
        to: None,
        distance_nm: None,
    };
    let seen = told(is(0.0), [Some(gps), None]);
    assert!(places(&seen).is_empty());
    let has = |colour, word: &str| texts(&seen, colour).iter().any(|(text, _)| text == word);
    assert!(has(CYAN, "GPS") && has(WHITE, "---") && has(MAGENTA, "---\u{b0}"));
}

/// [2: PFD-104 failure] [2: PFD-247]
#[test]
fn without_a_heading_the_window_stays_and_the_pointer_goes() {
    let one = pointer(Which::First, Some(Name::Frequency(113_900)), Some(90.0));
    let seen = told(Reading::no_data(), [one, None]);
    assert!(places(&seen).is_empty());
    assert_eq!(rings(&seen), 0);
    assert!(texts(&seen, WHITE).iter().any(|(text, _)| text == "113.90"));
    let seen = told(is(0.0), [None; 2]);
    assert_eq!(rings(&seen), 0);
}

/// Above the bearing, at the same end of it, and only where it is known.
#[test]
fn the_distance_to_the_waypoint_stands_in_the_upper_line() {
    let to = |nm: f64| {
        Some(Pointer {
            source: Source::Satellites,
            name: None,
            to: None,
            distance_nm: Some(Placed::Measured(nm)),
        })
    };
    let above = |bearings| {
        let mut all = texts(&told(is(0.0), bearings), MAGENTA);
        all.retain(|(_, [_, y])| (690.0..712.0).contains(y));
        all
    };
    for (nm, figures) in [(22.94, "22.9"), (0.0, "0.0"), (148.2, "148")] {
        for (both, on_the_left) in [([to(nm), None], true), ([None, to(nm)], false)] {
            let seen = above(both);
            let [(its, [x, _]), (unit, [after, _])] = &seen[..] else {
                panic!("{seen:?}");
            };
            assert_eq!((its.as_str(), unit.as_str()), (figures, "NM"));
            assert!(x < after && (*after < 460.0) == on_the_left);
        }
    }
    let station = pointer(Which::First, None, Some(90.0));
    assert!(above([station, None]).is_empty());
}
