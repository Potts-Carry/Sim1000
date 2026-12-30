// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::navigation_status::NavigationStatus;
use sim1000_avionics::vertical_navigation::{Line, VerticalPath};

use super::*;
use crate::colours::GREEN;
use crate::seen::{At, Seen, Shape, areas, instrument, near, texts};

/// A path so many feet above the aircraft, with 300 feet at the second dot.
const fn lies(above_ft: f64, has_limits: bool) -> Lies {
    Lies {
        is_by_air: false,
        above: above_ft / 300.0,
        above_ft,
        limits: if has_limits { Some(0.25) } else { None },
        slope: 0.0,
    }
}

/// A display with this path, and with a way down of the plan so far above the aircraft.
fn with(glidepath: Glidepath, way_down: Option<f64>) -> FlightDisplay {
    FlightDisplay {
        navigation: NavigationStatus {
            glidepath: Some(glidepath),
            way_down: way_down.map(|above| VerticalPath {
                target: CrossingAltitude::Feet(3_000.0),
                line: Some(Line {
                    above,
                    required_fpm: None,
                }),
            }),
            ..NavigationStatus::default()
        },
        ..FlightDisplay::default()
    }
}

fn told(glidepath: Glidepath) -> Vec<Seen> {
    instrument(&with(glidepath, None), 3)
}

/// The middles of the areas with four corners that have this colour, without the lines of the limits.
fn diamonds(seen: &[Seen], colour: Rgba8) -> Vec<At> {
    let all = areas(seen, colour).into_iter();
    let all = all.filter(|corners| corners.len() == 4 && corners[0][0] == corners[2][0]);
    all.map(|corners| [corners[0][0], corners[1][1]]).collect()
}

/// The middles of the hollow ones.
fn hollow(seen: &[Seen]) -> Vec<At> {
    let middle = |seen: &Seen| match &seen.shape {
        Shape::Line(corners, 2.0) if seen.colour == FIGURES && corners.len() == 4 => {
            Some([corners[0][0], corners[1][1]])
        }
        _ => None,
    };
    seen.iter().filter_map(middle).collect()
}

/// The top and the foot of the lines of the limits in this colour, from above.
fn limit_lines(seen: &[Seen], colour: Rgba8) -> Vec<[f32; 2]> {
    let all = areas(seen, colour).into_iter();
    let all = all.filter_map(|corners| {
        let across = |of: fn(f32, f32) -> f32, from| {
            let xs = corners.iter().map(|[x, _]| *x);
            xs.fold(from, of)
        };
        let [left, right] = [across(f32::min, f32::MAX), across(f32::max, f32::MIN)];
        let is_one = (left - 680.0).abs() < 0.05 && (right - 683.0).abs() < 0.05;
        let ys = corners.iter().map(|[_, y]| *y);
        let [top, foot] = [
            ys.clone().fold(f32::MAX, f32::min),
            ys.fold(f32::MIN, f32::max),
        ];
        is_one.then_some([top, foot])
    });
    let mut all: Vec<_> = all.collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    all
}

fn letter(seen: &[Seen]) -> Option<(String, Rgba8)> {
    let colours = [MAGENTA, GREEN, FIGURES];
    colours.into_iter().find_map(|colour| {
        let all = texts(seen, colour).into_iter();
        let mut all = all.filter(|(text, [x, _])| {
            ["G", "V"].contains(&text.as_str()) && (x - MIDDLE.x).abs() < 10.0
        });
        all.next().map(|(text, _)| (text, colour))
    })
}

/// [2: PFD-063] [2: PFD-064]
#[test]
fn the_diamond_stands_where_the_path_is() {
    for (above_ft, y) in [
        (0.0, 285.0),
        (300.0, 198.5),
        (-150.0, 328.25),
        (2_100.0, 190.0),
        (-1e300, 380.0),
    ] {
        let seen = told(Glidepath::Guides(lies(above_ft, false)));
        let [[x, at]] = diamonds(&seen, MAGENTA)[..] else {
            panic!("{above_ft}");
        };
        assert!((x - 691.6).abs() < 0.05 && (at - y).abs() < 0.05, "{at}");
        assert_eq!(letter(&seen), Some(("G".to_owned(), MAGENTA)));
        assert!(limit_lines(&seen, WHITE).is_empty());
    }
}

/// [2: PFD-068]
#[test]
fn a_preview_is_a_hollow_diamond() {
    let seen = told(Glidepath::Preview(lies(-150.0, false)));
    assert_eq!(letter(&seen), Some(("G".to_owned(), FIGURES)));
    assert!(diamonds(&seen, MAGENTA).is_empty());
    let [at] = hollow(&seen)[..] else { panic!() };
    assert!(near(at, [691.6, 328.25]), "{at:?}");
}

/// The way down of the plan guides, and the preview stands on its scale.
///
/// [2: PFD-302]
#[test]
fn a_preview_leaves_the_scale_to_the_way_down_of_the_plan() {
    let count = |seen: &[Seen], what: &str| {
        let all = [MAGENTA, FIGURES].map(|colour| texts(seen, colour));
        all.iter()
            .flatten()
            .filter(|(text, _)| text == what)
            .count()
    };
    let preview = Glidepath::Preview(lies(-150.0, false));
    let seen = instrument(&with(preview, Some(0.0)), 3);
    assert_eq!((count(&seen, "V"), count(&seen, "G")), (1, 0));
    assert_eq!(areas(&seen, MAGENTA).len(), 2, "the arms of its mark");
    assert_eq!(hollow(&seen).len(), 1);
    // One that guides takes the scale over.
    let guides = Glidepath::Guides(lies(-150.0, false));
    let seen = instrument(&with(guides, Some(0.0)), 3);
    assert_eq!((count(&seen, "V"), count(&seen, "G")), (0, 1));
    assert_eq!(areas(&seen, MAGENTA).len(), 1);
    assert!(hollow(&seen).is_empty());
}

/// The window is a quarter of the way to the second dot on both sides, here for 75 feet of 300.
///
/// [2: PFD-069] [2: PFD-070 limit]
#[test]
fn too_far_off_the_path_the_diamond_and_the_lines_are_amber() {
    let places = [[175.5, 263.375], [306.625, 391.0]];
    for (above_ft, is_beyond) in [(0.0, false), (74.9, false), (-75.1, true), (75.1, true)] {
        let seen = told(Glidepath::Guides(lies(above_ft, true)));
        let [colour, other] = if is_beyond {
            [AMBER, WHITE]
        } else {
            [WHITE, AMBER]
        };
        let found = limit_lines(&seen, colour);
        assert_eq!(found.len(), 2, "{above_ft}");
        for (is, wanted) in found.iter().flatten().zip(places.iter().flatten()) {
            assert!((is - wanted).abs() < 0.05, "{above_ft}: {is}, not {wanted}");
        }
        assert!(limit_lines(&seen, other).is_empty(), "{above_ft}");
        let mark = if is_beyond { AMBER } else { MAGENTA };
        assert_eq!(diamonds(&seen, mark).len(), 1, "{above_ft}");
    }
}

/// The altimeter leads with a pentagon that points to the scale of the altitude's other side, and with the letter of
/// the way down.
///
/// [2: PFD-076] [2: PFD-077] [2: PFD-076 normal]
#[test]
fn a_path_by_the_altimeter_has_a_pentagon() {
    for (above_ft, has_limits, colour, y) in [
        (0.0, false, MAGENTA, 285.0),
        (-150.0, false, MAGENTA, 328.25),
        (60.0, true, MAGENTA, 267.7),
        (90.0, true, AMBER, 259.05),
    ] {
        let by_air = Lies {
            is_by_air: true,
            ..lies(above_ft, has_limits)
        };
        let seen = told(Glidepath::Guides(by_air));
        let its = areas(&seen, colour).into_iter();
        let its: Vec<_> = its.filter(|corners| corners.len() == 5).collect();
        let [corners] = &its[..] else {
            panic!("{above_ft} {its:?}");
        };
        // The point, the two shoulders and the right side.
        let wanted = [
            [684.3, y],
            [690.5, y - 9.7],
            [699.3, y - 9.7],
            [699.3, y + 9.7],
            [690.5, y + 9.7],
        ];
        for (is, wanted) in corners.iter().zip(wanted) {
            assert!(near(*is, wanted), "{is:?}, not {wanted:?}");
        }
        assert!(diamonds(&seen, colour).is_empty());
        assert_eq!(letter(&seen), Some(("V".to_owned(), MAGENTA)));
    }
}

/// Without lines nothing is too far off.
///
/// [2: PFD-070 normal]
#[test]
fn an_approach_without_limits_has_a_magenta_diamond_everywhere() {
    let seen = told(Glidepath::Guides(lies(290.0, false)));
    assert_eq!(diamonds(&seen, MAGENTA).len(), 1);
    assert!(diamonds(&seen, AMBER).is_empty());
}

/// [2: PFD-067] [2: PFD-062 failure]
#[test]
fn words_say_that_the_path_is_lost() {
    let seen = told(Glidepath::Missing);
    assert!(diamonds(&seen, MAGENTA).is_empty());
    let mut words: Vec<_> = texts(&seen, WHITE)
        .into_iter()
        .filter(|(text, _)| ["NO", "GP", "GS"].contains(&text.as_str()))
        .collect();
    words.sort_by(|(_, [_, a]), (_, [_, b])| a.total_cmp(b));
    let words: Vec<_> = words.into_iter().map(|(text, _)| text).collect();
    assert_eq!(words, ["NO", "GP"], "from above");
    assert_eq!(letter(&seen), Some(("G".to_owned(), MAGENTA)));
}

/// [2: PFD-222]
#[test]
fn at_an_unusual_attitude_there_is_no_path() {
    for glidepath in [
        Glidepath::Preview(lies(0.0, false)),
        Glidepath::Guides(lies(0.0, true)),
        Glidepath::Missing,
    ] {
        let unusual = FlightDisplay {
            is_unusual: true,
            ..with(glidepath, None)
        };
        assert_eq!(letter(&instrument(&unusual, 3)), None);
    }
}
