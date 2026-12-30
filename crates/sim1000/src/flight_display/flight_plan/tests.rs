// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim_glass::{Faces, Rgba8};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::leg_name::{LegEnd, LegName};
use sim1000_avionics::plan_comment::{CommentEntry, PlanComment};
use sim1000_avionics::plan_list::{
    ActiveLines, CursorOn, Line, ListCursor, NameCursor, Point, Stands,
};
use sim1000_avionics::stored_plans::PlanName;
use sim1000_avionics::vertical_navigation::PointAltitude;

use super::*;
use crate::colours::{BLACK, MAGENTA};
use crate::scroll_bar::COLOUR as BAR_COLOUR;
use crate::seen::{Seen, Shape, areas, instrument, texts, words};

/// The number of the window among the scenes of the display: over all the others.
const SCENE: usize = 12;

pub(crate) fn ident(name: &str) -> Option<Ident> {
    Some(Ident::new(name).unwrap())
}

pub(crate) fn point(
    name: &str,
    stands: Stands,
    course: Option<u16>,
    distance_nm: Option<f64>,
) -> Option<Line> {
    Some(Line::Point(Point {
        name: LegName {
            end: ident(name).map_or(LegEnd::Nameless, LegEnd::Point),
            ..LegName::default()
        },
        stands,
        course,
        distance_nm: distance_nm.map(Placed::Measured),
        altitude: PointAltitude::Room {
            is_open: stands != Stands::Behind,
        },
    }))
}

pub(crate) fn heading(
    name: &'static str,
    airport: Option<Ident>,
    runway: Option<Ident>,
) -> Option<Line> {
    Some(Line::Heading {
        name,
        airport,
        runway,
    })
}

/// The lines of the figure, but for the airway.
fn like_the_figure() -> PlanList<PLAN_LINES> {
    PlanList {
        name: PlanName {
            ends: [ident("KMKC"), ident("KCOS")],
            ..PlanName::default()
        },
        lines: [
            point("TIFTO", Stands::Behind, None, None),
            Some(Line::Enroute),
            point("TOP", Stands::Active, Some(61), Some(2.94)),
            point("ULNAZ", Stands::Ahead, Some(261), Some(12.44)),
            Some(Line::Room),
        ],
        procedures: [None; 3],
        above: 3,
        all: 20,
        active: Some(ActiveLines {
            from: Some(3),
            to: 5,
        }),
        on_name: None,
        cursor: None,
        window: None,
        menu: None,
    }
}

fn told(plan: PlanList<PLAN_LINES>) -> Vec<Seen> {
    let display = FlightDisplay {
        window: Some(Window::Plan(plan)),
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// [2: FPL-044] [2: FPL-047]
#[test]
fn what_is_active_is_magenta_and_what_is_flown_has_dashes() {
    let seen = told(like_the_figure());
    let cyan = [
        "Flight Plan",
        "KMKC / KCOS",
        "TIFTO",
        "Enroute",
        "ULNAZ",
        "______",
    ];
    assert_eq!(all(&seen, CYAN), cyan);
    assert_eq!(all(&seen, MAGENTA), ["TOP", "061", "°", "2.9", "NM"]);
    let white = [
        "DTK", "DIS", "___", "°", "____", "NM", "261", "°", "12.4", "NM",
    ];
    assert_eq!(all(&seen, WHITE), white);
    let down = |word: &str| {
        let mut all = words(&seen, CYAN).into_iter().chain(words(&seen, MAGENTA));
        all.find(|(one, _)| one == word).unwrap().1
    };
    assert_eq!(down("TIFTO"), [PLACES.point, PLACES.first]);
    assert_eq!(
        down("Enroute"),
        [PLACES.heading[0], PLACES.first + PLACES.pitch]
    );
    assert_eq!(
        down("TOP"),
        [PLACES.point, PLACES.first + 2.0 * PLACES.pitch]
    );
}

/// [2: FPL-049] [2: FPL-052]
#[test]
fn a_heading_has_the_airport_and_the_runway_and_the_first_point_no_figures() {
    let plan = PlanList {
        name: PlanName {
            ends: [ident("KMKC"), None],
            ..PlanName::default()
        },
        lines: [
            heading("Origin", ident("KMKC"), ident("RW01")),
            point("RW01", Stands::First, None, None),
            heading("Destination", None, None),
            None,
            None,
        ],
        procedures: [None; 3],
        above: 0,
        all: 3,
        active: None,
        on_name: None,
        cursor: None,
        window: None,
        menu: None,
    };
    let seen = told(plan);
    let cyan = [
        "Flight Plan",
        "KMKC / ______",
        "Origin - KMKC - RW01",
        "RW01",
        "Destination - ____ - RW__",
    ];
    assert_eq!(all(&seen, CYAN), cyan);
    assert_eq!(all(&seen, WHITE), ["DTK", "DIS"]);
    // No active leg and nothing more above or below: neither bracket nor bar.
    assert_eq!(areas(&seen, MAGENTA).len(), 0);
    assert_eq!(areas(&seen, BAR_COLOUR).len(), 0);
}

#[test]
fn the_longest_heading_ends_before_the_scroll_bar() {
    let longest = heading("Destination", ident("KWWW"), ident("RW35R"));
    let mut plan = like_the_figure();
    plan.lines[1] = longest;
    let seen = told(plan);
    let written = |word: &str| {
        let mut texts = seen.iter().filter_map(|one| match &one.shape {
            Shape::Text(text, _, size, _) if text.starts_with(word) => Some((text, *size)),
            _ => None,
        });
        texts.next().unwrap()
    };
    let (text, size) = written("Destination");
    let faces = Faces::load().unwrap();
    let right = PLACES.heading[0] + faces.width(LARGE.face, size, text).unwrap();
    let [wide, _] = PLACES.bar.thumb;
    assert!(right < PLACES.bar.x - wide / 2.0, "ends at {right}");
    // Short names keep their size.
    assert!(size < written("TIFTO").1);
}

/// The upper and the lower edge of all areas of a colour.
fn reach(seen: &[Seen], colour: Rgba8) -> [f32; 2] {
    let of = seen.iter().filter(|one| one.colour == colour);
    let corners = of.flat_map(|one| match &one.shape {
        Shape::Area(corners) => corners.clone(),
        _ => Vec::new(),
    });
    corners.fold([f32::MAX, f32::MIN], |[top, foot], [_, y]| {
        [top.min(y), foot.max(y)]
    })
}

/// [2: FPL-047]
#[test]
fn the_bracket_goes_from_the_point_before_to_the_active_one() {
    let [_, width, _] = PLACES.bracket;
    let [_, half] = PLACES.head;
    let plan = like_the_figure();
    let foot = PLACES.first + 2.0 * PLACES.pitch + half;
    assert_eq!(
        reach(&told(plan), MAGENTA),
        [PLACES.first - width / 2.0, foot]
    );
    // Flown direct there is the arrow alone.
    let active = Some(ActiveLines { from: None, to: 5 });
    let direct = told(PlanList { active, ..plan });
    let top = PLACES.first + 2.0 * PLACES.pitch - half;
    assert_eq!(reach(&direct, MAGENTA), [top, foot]);
}

/// When the plan is inverted, the flown start leg can lie below the active line.
///
/// [2: FPL-047]
#[test]
fn the_bracket_runs_upward_when_its_start_lies_below_the_active_line() {
    let [left, width, _] = PLACES.bracket;
    let [_, half] = PLACES.head;
    let plan = PlanList {
        procedures: [None; 3],
        above: 0,
        active: Some(ActiveLines {
            from: Some(3),
            to: 1,
        }),
        ..like_the_figure()
    };
    let seen = told(plan);
    let top_middle = PLACES.first + PLACES.pitch;
    let foot_middle = PLACES.first + 3.0 * PLACES.pitch;
    assert_eq!(
        reach(&seen, MAGENTA),
        [top_middle - half, foot_middle + width / 2.0]
    );
    let stem = areas(&seen, MAGENTA).into_iter().find(|corners| {
        corners.len() == 4
            && (corners[0][0] - left).abs() < 0.01
            && (corners[1][0] - (left + width)).abs() < 0.01
            && corners[2][1] - corners[0][1] > PLACES.pitch
    });
    assert!(stem.is_some(), "expected positive-height vertical stem");
}

/// [2: FPL-044]
#[test]
fn the_thumb_goes_from_the_upper_to_the_lower_end_of_the_bar() {
    let thumb = |above| {
        let plan = PlanList {
            procedures: [None; 3],
            above,
            ..like_the_figure()
        };
        let [wide, _] = PLACES.bar.thumb;
        let seen = told(plan);
        let mut areas = areas(&seen, BAR_COLOUR).into_iter();
        let is_thumb = |corners: &Vec<[f32; 2]>| {
            let xs = corners.iter().map(|[x, _]| *x);
            corners.len() == 4 && xs.fold(f32::MIN, f32::max) == PLACES.bar.x + wide / 2.0
        };
        let corners = areas.find(is_thumb).unwrap();
        let ys = corners.iter().map(|[_, y]| *y);
        [
            ys.clone().fold(f32::MAX, f32::min),
            ys.fold(f32::MIN, f32::max),
        ]
    };
    let [top, foot] = PLACES.bar.ends;
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(thumb(0)[0], top), "{:?}", thumb(0));
    assert!(near(thumb(15)[1], foot), "{:?}", thumb(15));
    let middle = thumb(7)[0];
    assert!(middle > top && middle < foot);
}

/// The name under the cursor is dark, on magenta on the active leg and on cyan elsewhere. In the dark half of its
/// flashing only the triangle is left, which stands between this line and the one above.
///
/// [2: FPL-042] [2: FPL-043] [2: FPL-045]
#[test]
fn the_cursor_lights_a_name_and_a_triangle_says_what_comes_above_it() {
    let look = |line, is_dark| {
        let cursor = Some(ListCursor {
            line,
            on: CursorOn::Name,
            is_dark,
        });
        told(PlanList {
            cursor,
            ..like_the_figure()
        })
    };
    let rectangles = |seen: &[Seen], colour| {
        let areas = areas(seen, colour).into_iter();
        let is_at_the_name =
            |area: &Vec<[f32; 2]>| area.len() == 4 && area[0][0] == PLACES.point - 2.0;
        areas.filter(is_at_the_name).count()
    };
    // The plan shows its lines from the fourth on.
    for (line, name, colour, other) in [
        (5, "TOP", MAGENTA, CYAN),
        (6, "ULNAZ", CYAN, MAGENTA),
        (7, "______", CYAN, MAGENTA),
    ] {
        let lit = look(line, false);
        assert_eq!(all(&lit, BLACK), [name]);
        assert_eq!([colour, other].map(|one| rectangles(&lit, one)), [1, 0]);
        let dark = look(line, true);
        assert!(all(&dark, BLACK).is_empty());
        assert_eq!([colour, other].map(|one| rectangles(&dark, one)), [0, 0]);
        for seen in [lit, dark] {
            let mut triangles = areas(&seen, CYAN)
                .into_iter()
                .filter(|area| area.len() == 3);
            let tip = triangles.next().unwrap()[1];
            let middle = PLACES.first + PLACES.pitch * (line - 3) as f32;
            assert!(tip[0] < PLACES.point);
            assert!(tip[1] < middle && tip[1] > middle - PLACES.pitch / 2.0);
            assert_eq!(triangles.count(), 0);
        }
    }
    let without = told(like_the_figure());
    assert!(areas(&without, CYAN).iter().all(|area| area.len() != 3));
}

/// The whole name is lit, or the letter that is chosen, and a comment stands in the place of the airports.
///
/// [2: FPL-219]
#[test]
fn the_name_is_lit_under_the_cursor_and_a_comment_letter_by_letter() {
    let look = |comment: &str, place: Option<usize>, is_dark| {
        let comment = PlanComment::new(comment).unwrap();
        let mut entry = CommentEntry::of(&comment);
        entry.place = place.unwrap_or_default();
        let plan = like_the_figure();
        told(PlanList {
            name: PlanName {
                comment,
                ..plan.name
            },
            on_name: Some(NameCursor {
                entry: place.map(|_| entry),
                is_dark,
            }),
            ..plan
        })
    };
    assert_eq!(all(&look("", None, false), BLACK), ["KMKC / KCOS"]);
    assert_eq!(all(&look("WEEKEND", None, false), BLACK), ["WEEKEND"]);
    let dark = look("WEEKEND", None, true);
    assert!(all(&dark, BLACK).is_empty());
    // Behind the name of the window.
    assert_eq!(all(&dark, CYAN)[1], "WEEKEND");
    let lit = look("WEEKEND", Some(2), false);
    assert_eq!(all(&lit, BLACK), ["E"]);
    assert_eq!(all(&lit, CYAN)[1], "WE");
    // A blank would not be seen.
    assert_eq!(all(&look("WEEKEND", Some(7), false), BLACK), ["_"]);
    let dark = look("WEEKEND", Some(2), true);
    assert!(all(&dark, BLACK).is_empty());
    assert_eq!(all(&dark, CYAN)[1].trim_end(), "WEEKEND");
}
