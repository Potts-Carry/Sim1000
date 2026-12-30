// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Attitude, Failure};
use sim1000_avionics::flight_display::{FlightDisplay, OverGround};
use sim1000_avionics::navigation_source::Source;
use sim1000_avionics::radios::Which;

use super::form::RADIUS;
use super::*;
use crate::seen::{At, Seen, areas, crossed, instrument, is, lines, texts};

/// A display whose navigation goes by a radio, so that nothing of the course is magenta.
fn by_radio() -> FlightDisplay {
    let course = Course {
        source: Source::Radio(Which::First),
        ..Course::default()
    };
    FlightDisplay {
        course: Placed::Measured(course),
        ..FlightDisplay::default()
    }
}

fn told(heading: Reading<Bearing>, track: Reading<Bearing>, turn: f64) -> Vec<Seen> {
    let display = FlightDisplay {
        heading,
        over_ground: OverGround {
            track: Placed::Measured(track),
            ..OverGround::default()
        },
        attitude: Attitude {
            turn: is(turn),
            ..Attitude::default()
        },
        ..by_radio()
    };
    instrument(&display, 5)
}

/// What is seen at this heading in straight flight, without a track.
fn at(heading: f64) -> Vec<Seen> {
    told(is(heading), Reading::no_data(), 0.0)
}

/// Degrees to the right of the lubber line, from -180 to 180, and the distance from the middle.
fn place([x, y]: At) -> (f32, f32) {
    let (right, up) = (x - 460.0, 581.0 - y);
    (right.atan2(up).to_degrees(), right.hypot(up))
}

/// How far two directions are apart.
fn apart(a: f32, b: f32) -> f32 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

/// The angles of the ticks between these two radii.
fn ticks(seen: &[Seen], from: f32, to: f32, wide: f32) -> Vec<f32> {
    let all = lines(seen, WHITE, wide).into_iter();
    all.map(|ends| ends.map(place))
        .filter(|[a, b]| (a.1 - from).abs() < 0.1 && (b.1 - to).abs() < 0.1)
        .map(|[a, _]| a.0)
        .collect()
}

/// [2: PFD-085 normal]
#[test]
fn the_card_turns_with_the_heading_and_names_every_thirty_degrees() {
    let names = [
        "N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33",
    ];
    for heading in [0.0, 144.0, 279.0] {
        let seen = at(heading);
        let shown = texts(&seen, WHITE);
        for (name, value) in names
            .iter()
            .zip((0..12_u8).map(|one| f32::from(one) * 30.0))
        {
            let (_, there) = shown.iter().find(|(text, _)| text == name).unwrap();
            let (angle, radius) = place(*there);
            assert!(
                apart(angle, value - heading as f32) < 8.0,
                "{heading} {name}"
            );
            assert!((radius - 113.5).abs() < 8.0, "{heading} {name}");
        }
        let long = ticks(&seen, 128.3, 142.5, 1.6);
        let short = ticks(&seen, 135.2, 142.5, 1.6);
        assert_eq!((long.len(), short.len()), (36, 36));
        for (all, first) in [(long, 0.0), (short, 5.0)] {
            for value in (0..36_u8).map(|ten| f32::from(ten) * 10.0 + first) {
                assert!(
                    all.iter()
                        .any(|one| apart(*one, value - heading as f32) < 0.1)
                );
            }
        }
    }
}

/// [2: PFD-092 normal]
#[test]
fn the_heading_stands_above_the_card_in_three_figures() {
    for (heading, wanted) in [
        (236.0, "236\u{b0}"),
        (17.4, "017\u{b0}"),
        (0.0, "360\u{b0}"),
        (359.6, "360\u{b0}"),
        (0.6, "001\u{b0}"),
    ] {
        let shown = texts(&at(heading), WHITE);
        let above: Vec<_> = shown.iter().filter(|(_, [_, y])| *y < 429.3).collect();
        let [(figures, _)] = above[..] else {
            panic!("{above:?}")
        };
        assert_eq!(figures, wanted);
    }
}

/// [2: PFD-093 normal]
#[test]
fn a_magenta_diamond_stands_on_the_card_at_the_track() {
    for (heading, track) in [(17.0, 1.0), (350.0, 10.0), (186.0, 171.5)] {
        let seen = told(is(heading), is(track), 0.0);
        let shown = areas(&seen, MAGENTA);
        let [corners] = &shown[..] else {
            panic!("{shown:?}")
        };
        let all: Vec<(f32, f32)> = corners.iter().copied().map(place).collect();
        let [outer, _, inner, _] = all[..] else {
            panic!("{all:?}")
        };
        for (angle, _) in [outer, inner] {
            assert!(apart(angle, (track - heading) as f32) < 0.1);
        }
        assert!(outer.1 > RADIUS && inner.1 < RADIUS);
    }
}

#[test]
fn without_a_track_there_is_no_diamond() {
    for track in [Reading::no_data(), Reading::failed(Failure::Told)] {
        assert!(areas(&told(is(40.0), track, 0.0), MAGENTA).is_empty());
    }
}

/// [2: PFD-101 normal]
#[test]
fn marks_for_half_and_for_all_of_the_standard_rate_stand_at_both_sides() {
    for heading in [0.0, 123.0] {
        let seen = at(heading);
        for (to, wanted) in [(153.5, 9.0), (161.5, 18.0)] {
            let mut marks = ticks(&seen, 146.0, to, 1.6);
            marks.sort_by(f32::total_cmp);
            let [left, right] = marks[..] else {
                panic!("{marks:?}")
            };
            assert!((left + wanted).abs() < 0.05 && (right - wanted).abs() < 0.05);
        }
    }
}

/// The angles of the corners of the arc and, when it has a head, that of its tip.
fn trend(turn: f64) -> (Option<[f32; 2]>, Option<f32>) {
    let seen = told(is(200.0), Reading::no_data(), turn);
    let mut drawn = areas(&seen, MAGENTA).into_iter();
    let ends = drawn.next().map(|corners| {
        let angles = corners.into_iter().map(|corner| place(corner).0);
        [
            angles.clone().fold(f32::MAX, f32::min),
            angles.fold(f32::MIN, f32::max),
        ]
    });
    (ends, drawn.next().map(|corners| place(corners[0]).0))
}

/// [2: PFD-102 normal]
#[test]
fn the_arc_of_the_turn_ends_at_the_heading_in_six_seconds() {
    for turn in [1.5, 3.0, -3.0, 4.0] {
        let (ends, head) = trend(turn);
        let [left, right] = ends.unwrap();
        let ahead = turn as f32 * 6.0;
        assert!((left - ahead.min(0.0)).abs() < 0.05, "{turn}: {left}");
        assert!((right - ahead.max(0.0)).abs() < 0.05, "{turn}: {right}");
        assert_eq!(head, None);
    }
    assert_eq!(trend(0.0), (None, None));
}

/// [2: PFD-103 limit]
#[test]
fn above_four_degrees_a_second_the_arc_has_a_head_and_grows_no_more() {
    for turn in [4.1, 9.0, -9.0] {
        let (ends, head) = trend(turn);
        let [left, right] = ends.unwrap();
        assert!((right - left - 24.0).abs() < 0.05);
        assert!((head.unwrap() - 29.8_f32.copysign(turn as f32)).abs() < 0.05);
    }
}

#[test]
fn without_a_rate_there_is_no_arc() {
    let display = FlightDisplay {
        heading: is(40.0),
        ..by_radio()
    };
    assert!(areas(&instrument(&display, 5), MAGENTA).is_empty());
}

/// [2: SYS-089, PFD-237 failure]
#[test]
fn without_a_heading_the_box_is_crossed_out_and_the_card_says_no_direction() {
    for heading in [Reading::no_data(), Reading::failed(Failure::Told)] {
        let seen = told(heading, is(90.0), 3.0);
        let field = Form::WHOLE.field();
        assert!(crossed(
            &within(&seen, field),
            [field.x, field.y],
            [field.right(), field.bottom()]
        ));
        // Only the boxes of what is selected keep their names.
        let mut white: Vec<_> = texts(&seen, WHITE)
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        white.sort();
        assert_eq!(white, ["CRS", "HDG"]);
        assert!(areas(&seen, MAGENTA).is_empty());
        // The ticks stay, all white, with one at the top.
        assert_eq!(ticks(&seen, 135.2, 142.5, 1.6).len(), 36);
        let long = ticks(&seen, 128.3, 142.5, 1.6);
        assert!(long.iter().any(|angle| angle.abs() < 0.05));
    }
}

/// What has a corner or an end in `field` or on its edge.
fn within(seen: &[Seen], field: Rect) -> Vec<Seen> {
    use crate::seen::Shape;
    let inside = |[x, y]: &At| {
        (field.x - 0.01..=field.right() + 0.01).contains(x)
            && (field.y - 0.01..=field.bottom() + 0.01).contains(y)
    };
    let kept = seen.iter().filter(|one| match &one.shape {
        Shape::Line(points, _) | Shape::Area(points) => points.iter().any(inside),
        Shape::Arc(at, ..) | Shape::Disc(at, _) | Shape::Text(_, at, ..) => inside(at),
    });
    kept.cloned().collect()
}

#[test]
fn the_aircraft_and_the_marks_beside_the_card_stand_still() {
    let still = |seen: &[Seen]| {
        let near = |part: &Vec<At>| part.iter().all(|corner| place(*corner).1 < 25.0);
        let mut parts = areas(seen, WHITE);
        parts.retain(near);
        (parts, ticks(seen, 146.7, 160.5, 2.8))
    };
    let (parts, marks) = still(&at(0.0));
    assert_eq!(parts.len(), 3);
    // Its nose is up, and it is as wide to the left as to the right.
    let all: Vec<At> = parts.iter().flatten().copied().collect();
    let sum: f32 = all.iter().map(|[x, _]| x - 460.0).sum();
    assert!(sum.abs() < 0.1);
    let widest = all.iter().max_by(|a, b| a[0].total_cmp(&b[0])).unwrap();
    assert!((widest[1] - 581.0).abs() < 3.0);
    assert_eq!(marks.len(), 4);
    for wanted in [-90.0, -45.0, 45.0, 90.0] {
        assert!(marks.iter().any(|mark| (mark - wanted).abs() < 0.05));
    }
    assert_eq!(still(&at(217.0)), (parts.clone(), marks.clone()));
    let lost = told(Reading::no_data(), Reading::no_data(), 0.0);
    assert_eq!(still(&lost), (parts, marks));
}

/// [2: PFD-094, PFD-098, AFC-131] [2: PFD-239 invalid]
#[test]
fn the_bug_stands_on_the_card_at_the_selected_heading_and_its_box_is_always_there() {
    let seen = |heading: Reading<Bearing>| {
        let display = FlightDisplay {
            heading,
            selected_heading: Some(174),
            ..by_radio()
        };
        instrument(&display, 5)
    };
    for (heading, angle) in [(144.0, 30.0), (354.0, 180.0), (174.0, 0.0), (264.0, -90.0)] {
        let seen = seen(is(heading));
        let halves = areas(&seen, CYAN);
        assert_eq!(halves.len(), 2);
        for corner in halves.concat() {
            let (at, far) = place(corner);
            assert!(
                apart(at, angle) < 5.5 && (127.9..141.0).contains(&far),
                "{at} {far}"
            );
        }
        assert!(
            texts(&seen, CYAN)
                .iter()
                .any(|(text, _)| text == "174\u{b0}")
        );
    }
    let seen = seen(Reading::no_data());
    assert_eq!(areas(&seen, CYAN).len(), 0);
    assert!(
        texts(&seen, CYAN)
            .iter()
            .any(|(text, _)| text == "174\u{b0}")
    );
}
