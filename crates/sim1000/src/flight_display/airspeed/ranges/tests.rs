// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Knots, Reading};
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::colours::{AMBER, POINTER};
use crate::seen::{At, Seen, areas, instrument, is, lines, words};

fn told(airspeed: Reading<Knots>, trend: Option<f64>) -> Vec<Seen> {
    let display = FlightDisplay {
        airspeed,
        airspeed_trend: trend.map(Knots),
        ..FlightDisplay::default()
    };
    instrument(&display, 2)
}

/// The left, upper, right and lower end of an area.
fn ends(corners: &[At]) -> [f32; 4] {
    corners.iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[left, top, right, low], [x, y]| [left.min(*x), top.min(*y), right.max(*x), low.max(*y)],
    )
}

/// The bands of a colour in the strip: how wide, up to which speed and from which.
fn bands(speed: f32, colour: Rgba8) -> Vec<[f32; 3]> {
    let seen = told(is(f64::from(speed)), None);
    let all = areas(&seen, colour).into_iter().map(|one| ends(&one));
    let strip = all.filter(|[left, _, right, _]| *left >= 231.0 && *right == 240.5);
    let knots = |y: f32| speed + (285.0 - y) * 60.0 / 340.0;
    let tenth = |value: f32| (value * 10.0).round() / 10.0;
    strip
        .map(|[left, top, right, low]| [right - left, tenth(knots(top)), tenth(knots(low))])
        .collect()
}

/// [2: PFD-017 normal] [2: PFD-251]
#[test]
fn each_range_has_its_colour_and_its_speeds() {
    assert_eq!(bands(40.0, RANGE_RED), [[9.0, 40.0, 20.0]]);
    assert_eq!(bands(60.0, WHITE), [[9.0, 85.0, 40.0]]);
    assert_eq!(
        bands(60.0, RANGE_GREEN),
        [[5.0, 85.0, 48.0], [9.0, 90.0, 85.0]]
    );
    assert_eq!(
        bands(110.0, RANGE_GREEN),
        [[5.0, 85.0, 80.0], [9.0, 129.0, 85.0]]
    );
    assert_eq!(bands(145.0, RANGE_AMBER), [[9.0, 163.0, 129.0]]);
}

/// [2: PFD-017 limit]
#[test]
fn a_range_ends_with_the_tape_and_one_out_of_view_is_not_there() {
    assert_eq!(bands(100.0, RANGE_AMBER), [[9.0, 130.0, 129.0]]);
    assert_eq!(bands(99.0, RANGE_AMBER), Vec::<[f32; 3]>::new());
    assert_eq!(bands(80.0, RANGE_RED), Vec::<[f32; 3]>::new());
    assert_eq!(bands(133.0, WHITE), Vec::<[f32; 3]>::new());
    assert_eq!(bands(133.0, RANGE_RED), Vec::<[f32; 3]>::new());
    assert_eq!(bands(250.0, RANGE_AMBER), Vec::<[f32; 3]>::new());
}

/// [2: PFD-017 normal] [2: PFD-017 limit] [2: PFD-252]
#[test]
fn red_stripes_on_white_begin_at_the_never_exceed_speed_and_move_with_the_tape() {
    let knot = 340.0 / 60.0;
    for speed in [150.0_f32, 163.0, 185.0, 193.5, 400.0, 999.0] {
        let never = 285.0 + (speed - 163.0) * knot;
        let foot = never.min(455.0);
        let seen = told(is(f64::from(speed)), None);
        let white = areas(&seen, WHITE).into_iter().map(|one| ends(&one));
        let ground: Vec<_> = white.filter(|one| one[0] == 231.5).collect();
        let [[_, top, right, low]] = ground[..] else {
            panic!("{speed}: {ground:?}");
        };
        assert_eq!([top, right], [115.0, 240.5]);
        assert!((low - foot).abs() < 0.01, "{speed}: {low}");
        // The lower left corners, from the lowest.
        let all = areas(&seen, RANGE_RED).into_iter();
        let red: Vec<f32> = all
            .filter(|one| ends(one)[0] == 231.5)
            .map(|one| one[0][1])
            .collect();
        for y in &red {
            let stripes = (never - y) / 18.0;
            assert!((stripes - stripes.round()).abs() < 0.01, "{speed}: {y}");
        }
        assert!(
            red.windows(2)
                .all(|two| (two[0] - two[1] - 18.0).abs() < 0.01)
        );
        // From the end of the ground to the end of the tape no stripe is missing. The part of one whose
        // left end is above the tape is not needed: it rises.
        let [first, .., last] = red[..] else {
            panic!("{speed}: {red:?}");
        };
        assert!(
            (foot..foot + 18.0).contains(&(first + 0.01)),
            "{speed}: {first}"
        );
        assert!((115.0..=133.01).contains(&last), "{speed}: {last}");
    }
    // Below the view of that speed there is none.
    let below = areas(&told(is(132.9), None), RANGE_RED);
    assert_eq!(below, Vec::<Vec<At>>::new());
}

/// Whether the pointer is red, and the colour of the figures in it.
fn pointer(speed: f64, trend: Option<f64>) -> (bool, Rgba8) {
    let seen = told(is(speed), trend);
    let body = |colour| {
        let all = areas(&seen, colour);
        all.iter().filter(|one| ends(one)[0] < 231.0).count()
    };
    let (black, red) = (body(POINTER), body(RANGE_RED));
    assert_eq!(black.min(red), 0);
    let inside = |colour| {
        let all = words(&seen, colour);
        all.iter().filter(|(_, [x, _])| *x < 231.0).count()
    };
    let (white, amber) = (inside(WHITE), inside(AMBER));
    assert!(white.min(amber) == 0 && white.max(amber) > 0);
    (red > 0, if amber > 0 { AMBER } else { WHITE })
}

/// [2: PFD-015 normal] [2: PFD-015 limit]
#[test]
fn the_pointer_is_red_from_the_never_exceed_speed_on() {
    assert_eq!(pointer(162.9, None), (false, WHITE));
    assert_eq!(pointer(163.0, None), (true, WHITE));
    assert_eq!(pointer(185.0, None), (true, WHITE));
}

/// [2: PFD-019 normal] [2: PFD-019 limit] [2: PFD-252]
#[test]
fn a_trend_that_reaches_that_speed_makes_the_figures_amber() {
    assert_eq!(pointer(150.0, Some(12.9)), (false, WHITE));
    assert_eq!(pointer(150.0, Some(13.0)), (false, AMBER));
    assert_eq!(pointer(120.0, Some(43.0)), (false, AMBER));
    // From that speed on the red says it, also while the aircraft gets slower.
    assert_eq!(pointer(163.0, Some(5.0)), (true, WHITE));
    assert_eq!(pointer(165.0, Some(-20.0)), (true, WHITE));
}

/// [2: PFD-017 failure]
#[test]
fn a_lost_tape_has_no_ranges() {
    let seen = told(Reading::no_data(), None);
    for colour in [RANGE_RED, RANGE_GREEN, RANGE_AMBER] {
        assert_eq!(areas(&seen, colour), Vec::<Vec<At>>::new());
    }
}

/// [2: PFD-017 normal]
#[test]
fn a_stripe_is_half_as_high_as_their_distance_and_rises_to_the_right() {
    let seen = told(is(185.0), None);
    let stripes = areas(&seen, RANGE_RED).into_iter();
    let stripes: Vec<_> = stripes.filter(|one| one[0][0] == 231.5).collect();
    let low = stripes.first().unwrap()[0][1];
    let rising = [
        [231.5, low],
        [231.5, low - 9.0],
        [240.5, low - 18.0],
        [240.5, low - 9.0],
    ];
    assert_eq!(stripes.first().unwrap()[..], rising);
}

/// [2: PFD-017 normal]
#[test]
fn the_ticks_are_seen_on_the_strip() {
    let seen = told(is(70.0), None);
    let last = |found: &dyn Fn(&Seen) -> bool| seen.iter().rposition(found).unwrap();
    let green = last(&|one| one.colour == RANGE_GREEN);
    let first_tick = seen.iter().position(|one| {
        let one = std::slice::from_ref(one);
        !lines(one, WHITE, 2.0).is_empty()
    });
    assert!(first_tick.unwrap() > green);
}
