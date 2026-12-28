// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{
    Bearing, Deflection, Failure, Heard, Message, NavSignal, Radio, Reading, Readings, UnitKind,
};
use avionics_base::step::{EventNumber, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::colours::WHITE;
use crate::seen::{At, Seen, Shape, areas, instrument, is, texts};

const FIRST: Source = Source::Radio(Which::First);
const SECOND: Source = Source::Radio(Which::Second);

fn told(heading: Reading<Bearing>, course: Course) -> Vec<Seen> {
    let display = FlightDisplay {
        heading,
        course,
        ..FlightDisplay::default()
    };
    instrument(&display, 5)
}

/// What is seen of a course of 60 degrees at a heading of 150, where the pointer leads straight to the left.
fn to_the_left(source: Source, deviation: Option<f64>, leads: Option<Leads>) -> Vec<Seen> {
    let course = Course {
        source,
        degrees: Some(60),
        deviation,
        leads,
        ..Course::default()
    };
    told(is(150.0), course)
}

/// Where that is on the pointer: how far to the right of it, and how far ahead of the middle.
fn on_pointer([x, y]: At) -> At {
    [581.0 - y, 460.0 - x]
}

fn same([a, b]: At, [c, d]: At) -> bool {
    (a - c).abs() < 0.05 && (b - d).abs() < 0.05
}

/// The ends of the pieces of the single pointer, which are as wide as its line.
fn pieces(seen: &[Seen], colour: Rgba8) -> Vec<[At; 2]> {
    let middle = |a: At, b: At| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let all = areas(seen, colour).into_iter();
    all.filter_map(|corners| {
        let [a, b, c, d] = corners[..] else {
            return None;
        };
        assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - LINE).abs() < 0.01);
        Some([middle(a, b), middle(c, d)].map(on_pointer))
    })
    .collect()
}

/// The corners of the head and of the mark.
fn triangles(seen: &[Seen], colour: Rgba8) -> Vec<Vec<At>> {
    let mut all = areas(seen, colour);
    all.retain(|corners| corners.len() == 3);
    all
}

/// [2: PFD-088]
#[test]
fn the_pointer_stands_on_the_card_at_the_course() {
    for (heading, degrees) in [(0.0, 360), (90.0, 45), (300.0, 10)] {
        let course = Course {
            degrees: Some(degrees),
            ..Course::default()
        };
        let head = triangles(&told(is(heading), course), MAGENTA);
        let [head] = &head[..] else {
            panic!("{head:?}")
        };
        let [x, y] = head[0];
        let (right, up) = (x - 460.0, 581.0 - y);
        let away = right.atan2(up).to_degrees() + heading as f32 - f32::from(degrees);
        let away = (away + 180.0).rem_euclid(360.0) - 180.0;
        assert!(away.abs() < 0.05, "{degrees}: {away}");
        assert!((right.hypot(up) - 129.0).abs() < 0.05);
    }
}

/// [2: PFD-088, PFD-117]
#[test]
fn the_pointer_is_a_single_line_and_a_double_one_for_the_second_radio() {
    for (source, colour) in [(Source::Satellites, MAGENTA), (FIRST, GREEN)] {
        let seen = to_the_left(source, None, None);
        let wanted = [[[0.0, 113.8], [0.0, 59.5]], [[0.0, -60.5], [0.0, -128.5]]];
        let pieces = pieces(&seen, colour);
        assert_eq!(pieces.len(), 2, "{source:?}");
        for (piece, wanted) in pieces.iter().zip(wanted) {
            assert!(same(piece[0], wanted[0]) && same(piece[1], wanted[1]));
        }
        assert_eq!(triangles(&seen, colour).len(), 1);
        assert_eq!(areas(&seen, IN_POINTER).len(), 0);
    }
    let seen = to_the_left(SECOND, None, None);
    assert!(pieces(&seen, GREEN).is_empty());
    assert!(areas(&seen, GREEN).is_empty());
    // The outline of the head and the closed piece at the tail.
    let outlines = outlines(&seen);
    assert_eq!(outlines.len(), 2);
    assert!(same(outlines[0][0], [0.0, 125.0]));
    let tail = &outlines[1];
    assert!(tail.iter().all(|[x, _]| (x.abs() - 4.0).abs() < 0.05));
    assert_eq!(areas(&seen, IN_POINTER).len(), 2);
}

/// The outlines of the double pointer.
fn outlines(seen: &[Seen]) -> Vec<Vec<At>> {
    let all = seen.iter().filter_map(|one| match &one.shape {
        Shape::Line(points, width) if one.colour == GREEN && (width - EACH).abs() < 1e-3 => {
            Some(points.iter().map(|at| on_pointer(*at)).collect())
        }
        _ => None,
    });
    all.collect()
}

/// [2: PFD-116] [2: PFD-244 limit]
#[test]
fn the_bar_moves_to_the_second_dot_and_beyond_it_to_its_stop() {
    let dots: Vec<_> = to_the_left(FIRST, None, None)
        .iter()
        .filter_map(|one| match one.shape {
            Shape::Arc(at, radius, _) if (radius - DOT).abs() < 1e-3 => Some(on_pointer(at)),
            _ => None,
        })
        .collect();
    let wanted = [[-31.4, 0.0], [31.4, 0.0], [-62.8, 0.0], [62.8, 0.0]];
    assert_eq!(dots.len(), wanted.len());
    assert!(
        dots.iter()
            .zip(wanted)
            .all(|(dot, wanted)| same(*dot, wanted))
    );
    for (deviation, x) in [
        (0.0, 0.0),
        (0.5, 31.4),
        (-1.0, -62.8),
        (1.2, 75.36),
        (3.0, STOP),
        (-1e300, -STOP),
    ] {
        for source in [Source::Satellites, FIRST] {
            let seen = to_the_left(source, Some(deviation), None);
            let pieces = pieces(&seen, colour(source));
            let [_, _, [from, to]] = pieces[..] else {
                panic!("{pieces:?}")
            };
            assert!(same(from, [x, 54.5]) && same(to, [x, -54.5]), "{deviation}");
        }
        let outlines = outlines(&to_the_left(SECOND, Some(deviation), None));
        let [_, _, bar] = &outlines[..] else {
            panic!("{outlines:?}")
        };
        let middle = bar.iter().map(|[right, _]| right).sum::<f32>() / 4.0;
        assert!((middle - x).abs() < 0.05, "{deviation}");
    }
}

/// [2: PFD-089]
#[test]
fn the_mark_turns_with_the_pointer_and_shows_where_the_station_is() {
    for (leads, way) in [(Leads::To, 1.0), (Leads::From, -1.0)] {
        for source in [FIRST, SECOND] {
            let marks = triangles(&to_the_left(source, None, Some(leads)), GREEN);
            let mark: Vec<_> = marks
                .last()
                .unwrap()
                .iter()
                .copied()
                .map(on_pointer)
                .collect();
            let [tip, one, other] = mark[..] else {
                panic!("{mark:?}")
            };
            assert!(same(tip, [0.0, 71.5 * way]), "{leads:?}");
            assert!(same(one, [10.8, 60.0 * way]) && same(other, [-10.8, 60.0 * way]));
        }
    }
}

/// [2: PFD-096, PFD-098, PFD-117]
#[test]
fn the_name_and_the_box_say_what_the_course_goes_by() {
    for (source, is_localizer, name, label, colour) in [
        (Source::Satellites, false, "GPS", "DTK", MAGENTA),
        (FIRST, false, "VOR1", "CRS", GREEN),
        (SECOND, false, "VOR2", "CRS", GREEN),
        (FIRST, true, "LOC1", "CRS", GREEN),
        (SECOND, true, "LOC2", "CRS", GREEN),
    ] {
        let course = Course {
            source,
            is_localizer,
            degrees: Some(7),
            ..Course::default()
        };
        for heading in [is(20.0), Reading::no_data()] {
            let seen = told(heading, course);
            let coloured = texts(&seen, colour);
            let words: Vec<_> = coloured.iter().map(|(text, _)| text.as_str()).collect();
            assert_eq!(words, ["007\u{b0}", name]);
            assert!(texts(&seen, WHITE).iter().any(|(text, _)| text == label));
        }
    }
}

/// [2: PFD-243 invalid]
#[test]
fn without_a_heading_there_is_no_pointer() {
    for heading in [Reading::no_data(), Reading::failed(Failure::Told)] {
        for source in [Source::Satellites, FIRST, SECOND] {
            let course = Course {
                source,
                deviation: Some(0.0),
                leads: Some(Leads::To),
                ..Course::default()
            };
            let seen = told(heading, course);
            let colour = colour(source);
            assert!(areas(&seen, colour).is_empty());
            assert!(outlines(&seen).is_empty());
        }
    }
}

/// Where the bar stands on the screen, to the right of the aircraft symbol. The aircraft is half a scale to
/// the south of a localizer that leads in to the west, so the beam lies to the north of it. The deck works
/// the course out of what its first radio hears, once the crew has selected this one.
fn beside_the_beam(heading: f64, selected: i8) -> f32 {
    let khz = is(110_300.0);
    let signal = NavSignal {
        khz,
        heard: Reading::told(Heard::Localizer),
        inbound: is(270.0),
        beam: Deflection {
            by: is(0.5),
            is_least: false,
        },
        ..NavSignal::default()
    };
    let radio = Radio {
        active: khz,
        standby: is(108_000.0),
        ..Radio::default()
    };
    let (mut deck, mut now) = (Deck::default(), Time::START);
    for act in [Act::Softkey(6), Act::SelectedCourse(selected)] {
        now = now.after(STEP);
        let radios = [Message::measured(now, UnitKind::Nav, 1, radio)];
        let signals = [Message::measured(now, UnitKind::Nav, 1, signal)];
        let readings = Readings {
            radios: &radios,
            signals: &signals,
            ..Readings::NONE
        };
        let hand = Hand {
            on: Display::Flight,
            act,
        };
        let handed = HandedOver::new(EventNumber::default(), &readings);
        deck.step(now, handed, &[hand]).unwrap();
    }
    let course = deck.flight_display().unwrap().unit.shown().course;
    let seen = told(is(heading), course);
    let middles = areas(&seen, GREEN).into_iter().filter_map(|corners| {
        let [a, _, c, _] = corners[..] else {
            return None;
        };
        Some([(a[0] + c[0]) / 2.0, (a[1] + c[1]) / 2.0])
    });
    let bars: Vec<At> = middles.filter(|[_, y]| (y - 581.0).abs() < 0.1).collect();
    let [[x, _]] = bars[..] else {
        panic!("{bars:?}")
    };
    x - 460.0
}

/// [2: PFD-119] [2: PFD-244]
#[test]
fn the_bar_of_a_localizer_is_on_the_side_of_the_beam_while_its_front_course_is_selected() {
    // The number of clicks from north, to the west or to the east.
    let (front, opposite) = (-90, 90);
    let near = |x: f32, wanted: f32| (x - wanted).abs() < 0.1;
    // Flown in on the front course: north is to the right, and the bar too.
    assert!(near(beside_the_beam(270.0, front), 31.4));
    // Flown in on the back course: north is to the left, and the bar too.
    assert!(near(beside_the_beam(90.0, front), -31.4));
    // The same with the opposite course selected: the bar stands on the wrong side.
    assert!(near(beside_the_beam(90.0, opposite), 31.4));
}

/// [2: PFD-125]
#[test]
fn the_phase_of_the_flight_stands_beside_the_aircraft() {
    for (phase, wanted) in [
        (Phase::Departure, "DPRT"),
        (Phase::Terminal, "TERM"),
        (Phase::Enroute, "ENR"),
        (Phase::MissedApproach, "MAPR"),
    ] {
        let course = Course {
            phase: Some(phase),
            ..Course::default()
        };
        let seen = texts(&told(is(20.0), course), MAGENTA);
        let word = seen.iter().find(|(text, _)| text == wanted);
        assert_eq!(word.map(|(_, at)| *at), Some([502.5, 545.5]));
    }
}

/// [2: PFD-118]
#[test]
fn beyond_the_second_dot_the_distance_beside_the_course_stands_below_the_aircraft() {
    let words = |deviation: f64, across_nm: f64| {
        let course = Course {
            deviation: Some(deviation),
            across_nm: Some(across_nm),
            ..Course::default()
        };
        let seen = texts(&told(is(20.0), course), MAGENTA);
        let below = seen.into_iter().filter(|(_, [_, y])| *y > 581.0);
        below.map(|(text, _)| text).collect::<Vec<_>>()
    };
    for by in [0.0, 1.0, -1.0] {
        assert!(words(by, 2.0).is_empty(), "{by}");
    }
    assert_eq!(words(1.01, -5.5), ["XTK ", "5.50", "NM"]);
    assert_eq!(words(-3.0, 12.34), ["XTK ", "12.3", "NM"]);
    assert_eq!(words(-60.0, 120.4), ["XTK ", "120", "NM"]);
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(words(-60.0, bad).is_empty());
    }
}

#[test]
fn a_course_that_is_not_known_has_a_box_and_no_pointer() {
    let course = Course {
        degrees: None,
        ..Course::default()
    };
    let seen = told(is(20.0), course);
    assert!(
        texts(&seen, MAGENTA)
            .iter()
            .any(|(text, _)| text == "___\u{b0}")
    );
    assert!(triangles(&seen, MAGENTA).is_empty() && pieces(&seen, MAGENTA).is_empty());
}

/// The course that the crew has selected has the name of one, and is magenta like that of the plan.
///
/// [2: PFD-158] [2: PFD-097] [2: PFD-163]
#[test]
fn a_plan_that_stays_on_its_leg_says_so_below_the_aircraft() {
    for (held, word, label) in [
        (None, None, "DTK"),
        (Some(Held::ByCrew), Some("OBS"), "CRS"),
        (Some(Held::ByPlan), Some("SUSP"), "DTK"),
    ] {
        let course = Course {
            held,
            degrees: Some(331),
            ..Course::default()
        };
        let seen = told(is(20.0), course);
        let magenta = texts(&seen, MAGENTA);
        let found = magenta
            .iter()
            .find(|(text, _)| text == "OBS" || text == "SUSP");
        let wanted = word.map(|word| (word.to_owned(), [496.5, 639.5]));
        assert_eq!(found.cloned(), wanted);
        assert!(magenta.iter().any(|(text, _)| text == "331\u{b0}"));
        for name in ["DTK", "CRS"] {
            let is_there = texts(&seen, WHITE).iter().any(|(text, _)| text == name);
            assert_eq!(is_there, name == label, "{held:?}");
        }
    }
}

/// [2: PFD-126]
#[test]
fn a_leg_on_a_heading_is_named_below_the_aircraft() {
    for is_heading in [false, true] {
        let course = Course {
            is_heading,
            ..Course::default()
        };
        let seen = texts(&told(is(20.0), course), MAGENTA);
        let word = seen.iter().find(|(text, _)| text == "HDG LEG");
        assert_eq!(
            word.map(|(_, at)| *at),
            is_heading.then_some([457.0, 617.5])
        );
    }
}
