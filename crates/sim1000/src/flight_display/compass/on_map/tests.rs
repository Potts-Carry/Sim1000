// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The compass with a map in its card.

use avionics_base::readings::{Attitude, Bearing, Reading};
use sim1000_avionics::bearings::{Name, Pointer, Stations};
use sim1000_avionics::flight_display::{FlightDisplay, OverGround};
use sim1000_avionics::flight_plan::{Held, Phase};
use sim1000_avionics::map::{Layers, Map, Room};
use sim1000_avionics::navigation_status::Ahead;

use super::*;
use crate::FlightFace;
use crate::colours::{AMBER, BAR_TOP, BEARING, CYAN, GREEN, MAGENTA};
use crate::flight_display::CARD as MAP_AT;
use crate::seen::{At, Seen, Shape, areas, crossed, instrument, is, lines, texts};

const MIDDLE: At = [460.0, 640.5];
const RIM: f32 = 174.5;
/// Where the aircraft stands on the map.
const AIRCRAFT: At = [460.0, 652.5];
const FIRST: Source = Source::Radio(Which::First);
const SECOND: Source = Source::Radio(Which::Second);

/// A display with a map in the compass, on this course.
fn display(heading: Reading<Bearing>, course: Course) -> FlightDisplay {
    let map = Map {
        room: Room::Compass,
        ..Map::default()
    };
    FlightDisplay {
        heading,
        selected_heading: Some(50),
        course: Placed::Measured(course),
        over_ground: OverGround {
            map: Some(map),
            track: Placed::Measured(is(20.0)),
            ..OverGround::default()
        },
        attitude: Attitude {
            turn: is(3.0),
            ..Attitude::default()
        },
        ..FlightDisplay::default()
    }
}

/// The scene of the compass, which lies over those of the map.
fn compass(display: &FlightDisplay) -> Vec<Seen> {
    let mut without = *display;
    without.over_ground.map = None;
    let [all, others] = [display, &without].map(|shown| {
        let frame = FlightFace::new().unwrap().frame(shown, &Layers::NONE);
        frame.unwrap().sheets[0].scenes.len()
    });
    instrument(display, MAP_AT + all - others)
}

fn told(source: Source, course: Course) -> Vec<Seen> {
    let course = Course {
        source,
        degrees: Some(60),
        ..course
    };
    compass(&display(is(30.0), course))
}

/// Degrees to the right of the lubber line, and the distance from the middle of the card.
fn place([x, y]: At) -> (f32, f32) {
    let [middle, down] = MIDDLE;
    let (right, up) = (x - middle, down - y);
    (right.atan2(up).to_degrees(), right.hypot(up))
}

fn angles(corners: &[At]) -> f32 {
    corners.iter().map(|at| place(*at).0).sum::<f32>() / corners.len() as f32
}

/// The areas of this colour in the box above the heading.
fn in_the_box(seen: &[Seen], colour: Rgba8) -> Vec<Vec<At>> {
    let mut all = areas(seen, colour);
    all.retain(|corners| corners.iter().all(|[_, y]| (397.0..=421.0).contains(y)));
    all
}

/// The card is larger, turns as the other one does, and the band hides its foot. Heading, track, bug and turn have the
/// same signs.
///
/// [2: PFD-086] [2: MAP-017]
#[test]
fn the_card_with_a_map_is_the_larger_part_of_a_circle() {
    let seen = told(Source::Satellites, Course::default());
    let words = texts(&seen, WHITE);
    let at = |word: &str| words.iter().find(|(text, _)| text == word).unwrap().1;
    for (word, wanted) in [("N", -30.0), ("3", 0.0), ("6", 30.0), ("E", 60.0)] {
        let (angle, far) = place(at(word));
        assert!((angle - wanted).abs() < 8.0, "{word} {angle}");
        assert!((far - 151.4).abs() < 8.0, "{word} {far}");
    }
    // The figures begin where they do above the other card, which has the same middle.
    let [x, y] = at("030\u{b0}");
    let whole = FlightDisplay {
        heading: is(30.0),
        ..FlightDisplay::default()
    };
    let whole = texts(&instrument(&whole, MAP_AT), WHITE);
    let (_, [begins, _]) = whole.iter().find(|(text, _)| text == "030\u{b0}").unwrap();
    assert_eq!(x, *begins);
    assert!((425.5..458.8).contains(&y), "{y}");
    let diamond = areas(&seen, MAGENTA).into_iter();
    let mut diamond = diamond.filter(|corners| corners.len() == 4 && corners[0][1] > 430.0);
    let its = diamond.find(|corners| (angles(corners) + 10.0).abs() < 0.5);
    let far = its.unwrap().iter().map(|at| place(*at).1).sum::<f32>() / 4.0;
    assert!((far - RIM).abs() < 0.5, "{far}");
    let bug = areas(&seen, CYAN).concat();
    assert!((angles(&bug) - 20.0).abs() < 1.0);
    assert!(bug.iter().all(|at| (156.0..168.9).contains(&place(*at).1)));
    // What turns at the rim comes before the band, which is laid over it.
    let last = |colour: Rgba8| seen.iter().rposition(|one| one.colour == colour).unwrap();
    let band = seen.iter().position(|one| one.colour == BAR_TOP).unwrap();
    assert!(last(CYAN) > band, "the figures of the selected heading");
    let turns = |one: &Seen| matches!(&one.shape, Shape::Area(at) if angles(at).abs() < 40.0 && at.iter().all(|at| place(*at).1 > 120.0) && one.colour == CYAN);
    assert!(seen.iter().rposition(turns).unwrap() < band);
}

/// Half the standard rate and the whole one, and the arc to the heading in six seconds, as on the other card.
///
/// [2: MAP-286]
#[test]
fn the_turn_has_the_marks_and_the_arc_of_the_whole_card() {
    let seen = told(FIRST, Course::default());
    let marks = lines(&seen, WHITE, 1.6).into_iter();
    let marks = marks.map(|ends| ends.map(place));
    let marks = marks.filter(|[from, _]| (from.1 - 178.0).abs() < 0.1);
    let mut angles: Vec<_> = marks.map(|[from, _]| from.0.round()).collect();
    angles.sort_by(f32::total_cmp);
    assert_eq!(angles, [-18.0, -9.0, 9.0, 18.0]);
    let arc = areas(&seen, MAGENTA).into_iter();
    let arc = arc.max_by_key(Vec::len).unwrap().into_iter();
    let ends = arc.map(|at| place(at).0);
    assert!((ends.fold(0.0, f32::max) - 18.0).abs() < 0.1);
}

/// The sign points up on the way to the station and down behind it, and stands so far aside as the course is.
///
/// [2: PFD-090, PFD-091] [2: MAP-018]
#[test]
fn the_deviation_stands_in_a_box_above_the_heading() {
    let deviating = |by, leads, is_localizer| Course {
        deviation: Some(Deviation::Right(by)),
        leads,
        is_localizer,
        phase: Some(Phase::Terminal),
        ..Course::default()
    };
    for (source, colour) in [
        (Source::Satellites, MAGENTA),
        (FIRST, GREEN),
        (SECOND, GREEN),
    ] {
        for (by, aside) in [
            (0.0, 0.0),
            (0.5, 35.6),
            (-1.0, -71.2),
            (7.0, 79.0),
            (-7.0, -79.0),
        ] {
            for (leads, is_up) in [(Leads::To, true), (Leads::From, false)] {
                let seen = told(source, deviating(by, Some(leads), false));
                let its = in_the_box(&seen, colour);
                let [corners] = &its[..] else {
                    panic!("{its:?}")
                };
                let [tip, one, other] = corners[..] else {
                    panic!("{corners:?}")
                };
                assert!((tip[0] - 460.5 - aside).abs() < 0.1, "{tip:?}");
                assert_eq!(tip[1] < one[1], is_up);
                assert_eq!(one[1], other[1]);
            }
        }
    }
    let seen = told(FIRST, deviating(0.2, None, true));
    let its = in_the_box(&seen, GREEN);
    assert_eq!((its.len(), its[0].len()), (1, 4));
    let words = texts(
        &told(Source::Satellites, deviating(0.0, None, false)),
        MAGENTA,
    );
    let at = |word: &str| words.iter().find(|(text, _)| text == word).unwrap().1;
    assert!(at("GPS")[0] < 371.0 && at("TERM")[0] > 550.0);
    for word in ["GPS", "TERM"] {
        assert!((397.0..421.0).contains(&at(word)[1]));
    }
    // At a stop without a number it stands at its side, and without a deviation there is no sign.
    for (right, aside) in [(true, 79.0), (false, -79.0)] {
        let course = Course {
            deviation: Some(Deviation::AtStop { right }),
            ..Course::default()
        };
        let its = in_the_box(&told(FIRST, course), GREEN);
        assert!((its[0][0][0] - 460.5 - aside).abs() < 0.1);
    }
    assert!(in_the_box(&told(FIRST, Course::default()), GREEN).is_empty());
}

/// Only its head is there, at the rim: the leg itself lies on the map.
#[test]
fn the_pointer_stands_at_the_rim() {
    for (source, colour, lines) in [
        (Source::Satellites, MAGENTA, 1),
        (FIRST, GREEN, 1),
        (SECOND, GREEN, 2),
    ] {
        let seen = told(source, Course::default());
        let mut its = areas(&seen, colour);
        its.retain(|corners| (angles(corners) - 30.0).abs() < 3.0);
        assert_eq!(its.len(), 1 + lines, "{its:?}");
        for at in its.concat() {
            let (_, far) = place(at);
            assert!((127.9..158.8).contains(&far), "{far}");
        }
    }
    let nowhere = Course {
        degrees: None,
        ..Course::default()
    };
    let seen = compass(&display(is(30.0), nowhere));
    let heads = areas(&seen, MAGENTA).into_iter();
    assert_eq!(
        heads
            .filter(|corners| corners.iter().any(|at| place(*at).1 < 159.0))
            .count(),
        0
    );
}

/// They are as far from the rim as on the whole card.
///
/// [2: PFD-105] [2: MAP-285]
#[test]
fn the_pointers_to_stations_have_no_ring() {
    let to = Pointer {
        source: FIRST,
        name: Some(Name::Frequency(113_000)),
        to: Some(Placed::Measured(75.0)),
        distance_nm: None,
    };
    let shown = FlightDisplay {
        stations: Stations {
            pointers: [Some(to), Some(to)],
            dme: None,
        },
        ..display(is(30.0), Course::default())
    };
    let seen = compass(&shown);
    let round = |one: &&Seen| matches!(one.shape, Shape::Arc(_, radius, _) if radius > 50.0);
    assert_eq!(seen.iter().filter(round).count(), 0);
    let whole = FlightDisplay {
        over_ground: OverGround::default(),
        ..shown
    };
    let other = instrument(&whole, MAP_AT);
    assert_eq!(other.iter().filter(round).count(), 1);
    // They are as far from the rim as there, on both sides of the middle.
    let far = |seen: &[Seen], [x, y]: At| {
        let all = seen.iter().filter(|one| one.colour == BEARING);
        let ends = all.filter_map(|one| match &one.shape {
            Shape::Line(points, _) => Some(points.clone()),
            _ => None,
        });
        ends.flatten()
            .map(|at| (at[0] - x).hypot(at[1] - y))
            .fold(0.0, f32::max)
    };
    assert!((RIM - far(&seen, MIDDLE) - (142.5 - far(&other, [460.0, 581.0]))).abs() < 0.1);
}

/// What is not told by the box stands round the aircraft, as on the other card.
///
/// [2: MAP-283]
#[test]
fn what_the_plan_does_stands_round_the_aircraft() {
    let from_it = |seen: &[Seen], word: &str| {
        let words = texts(seen, MAGENTA);
        let (_, [x, y]) = *words.iter().find(|(text, _)| text == word)?;
        Some([x - AIRCRAFT[0], y - AIRCRAFT[1]])
    };
    for (held, word) in [(Held::ByCrew, "OBS"), (Held::ByPlan, "SUSP")] {
        let course = Course {
            held: Some(held),
            is_heading: true,
            ..Course::default()
        };
        let seen = told(Source::Satellites, course);
        let [right, down] = from_it(&seen, word).unwrap();
        assert!(
            right > 15.0 && right.hypot(down) < 60.0,
            "{word} {right} {down}"
        );
        let [right, down] = from_it(&seen, "HDG LEG").unwrap();
        assert!(right.abs() < 10.0 && (25.0..60.0).contains(&down));
        assert_eq!(texts(&seen, AMBER), []);
    }
    let mut reckoned = display(is(30.0), Course::default());
    reckoned.navigation.ahead = Placed::Reckoned(Ahead::default());
    let signs = texts(&compass(&reckoned), AMBER);
    let [(word, [x, y])] = &signs[..] else {
        panic!("{signs:?}")
    };
    let [left, down] = [AIRCRAFT[0] - x, y - AIRCRAFT[1]];
    assert_eq!(word, "DR");
    assert!(left > 15.0 && left.hypot(down) < 60.0, "{left} {down}");
    let course = Course {
        held: Some(Held::ByPlan),
        across_nm: Some(3.2),
        deviation: Some(Deviation::Right(2.0)),
        ..Course::default()
    };
    let seen = told(Source::Satellites, course);
    for word in ["XTK ", "3.20", "NM"] {
        let [right, down] = from_it(&seen, word).unwrap();
        assert!(
            right.abs() < 60.0 && (25.0..60.0).contains(&down),
            "{word} {right} {down}"
        );
    }
    // Both are there at once, one beside the aircraft and one below it.
    assert!(from_it(&seen, "SUSP").unwrap()[0] > 15.0);
}

/// [2: PFD-237 failure]
#[test]
fn without_a_heading_the_card_with_a_map_says_no_direction() {
    let course = Course {
        degrees: Some(60),
        deviation: Some(Deviation::Right(0.0)),
        leads: Some(Leads::To),
        ..Course::default()
    };
    let seen = compass(&display(Reading::no_data(), course));
    let field = Form::WITH_MAP.field();
    let (left, right) = ([field.x, field.y], [field.right(), field.bottom()]);
    let there = |[x, y]: &At| field.inset(-0.01).contains(pt(*x, *y));
    let its = seen.iter().filter(|one| match &one.shape {
        Shape::Line(points, _) | Shape::Area(points) => points.iter().any(there),
        Shape::Arc(at, ..) | Shape::Disc(at, _) | Shape::Text(_, at, ..) => there(at),
    });
    let its: Vec<_> = its.cloned().collect();
    assert!(crossed(&its, left, right));
    let mut white: Vec<_> = texts(&seen, WHITE).into_iter().map(|its| its.0).collect();
    white.sort();
    assert_eq!(white, ["DTK", "HDG"]);
    // The deviation does not go by the heading and stays.
    assert_eq!(areas(&seen, MAGENTA).len(), 1);
}
