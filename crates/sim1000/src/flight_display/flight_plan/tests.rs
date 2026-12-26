// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim_glass::Faces;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{Seen, Shape, areas, instrument, texts, words};

/// The number of the window among the scenes of the display: over all the others.
const SCENE: usize = 12;

fn ident(name: &str) -> Option<Ident> {
    Some(Ident::new(name).unwrap())
}

fn point(
    name: &str,
    stands: Stands,
    course: Option<u16>,
    distance_nm: Option<f64>,
) -> Option<Line> {
    Some(Line::Point(Point {
        ident: ident(name),
        stands,
        course,
        distance_nm,
    }))
}

fn heading(name: &'static str, airport: Option<Ident>, runway: Option<Ident>) -> Option<Line> {
    Some(Line::Heading {
        name,
        airport,
        runway,
    })
}

/// The lines of the figure, but for the airway.
fn like_the_figure() -> PlanList<PLAN_LINES> {
    PlanList {
        ends: [ident("KMKC"), ident("KCOS")],
        lines: [
            point("TIFTO", Stands::Behind, None, None),
            heading("Enroute", None, None),
            point("TOP", Stands::Active, Some(61), Some(2.94)),
            point("ULNAZ", Stands::Ahead, Some(261), Some(12.44)),
            Some(Line::Room),
        ],
        above: 3,
        all: 20,
        active: Some(ActiveLines {
            from: Some(3),
            to: 5,
        }),
    }
}

fn told(plan: PlanList<PLAN_LINES>) -> Vec<Seen> {
    let display = FlightDisplay {
        plan: Some(plan),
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
        ROOM,
    ];
    assert_eq!(all(&seen, CYAN), cyan);
    assert_eq!(all(&seen, MAGENTA), ["TOP", "061", "°", "2.9", "NM"]);
    let white = [
        "DTK",
        "DIS",
        NO_COURSE,
        "°",
        NO_DISTANCE,
        "NM",
        "261",
        "°",
        "12.4",
        "NM",
    ];
    assert_eq!(all(&seen, WHITE), white);
    let down = |word: &str| {
        let mut all = words(&seen, CYAN).into_iter().chain(words(&seen, MAGENTA));
        all.find(|(one, _)| one == word).unwrap().1
    };
    assert_eq!(down("TIFTO"), [POINT_X, FIRST]);
    assert_eq!(down("Enroute"), [HEADING_X, FIRST + PITCH]);
    assert_eq!(down("TOP"), [POINT_X, FIRST + 2.0 * PITCH]);
}

/// [2: FPL-049] [2: FPL-052]
#[test]
fn a_heading_has_the_airport_and_the_runway_and_the_first_point_no_figures() {
    let plan = PlanList {
        ends: [ident("KMKC"), None],
        lines: [
            heading("Origin", ident("KMKC"), ident("RW01")),
            point("RW01", Stands::First, None, None),
            heading("Destination", None, None),
            None,
            None,
        ],
        above: 0,
        all: 3,
        active: None,
    };
    let seen = told(plan);
    let cyan = [
        "Flight Plan",
        "KMKC / ______",
        "Origin - KMKC - RW01",
        "RW01",
        "Destination",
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
    let right = HEADING_X + faces.width(LARGE.face, size, text).unwrap();
    let [wide, _] = THUMB;
    assert!(right < BAR_X - wide / 2.0, "ends at {right}");
    // Short names keep their size.
    assert!(size < written("TIFTO").1);
}

#[test]
fn a_distance_has_tenths_below_a_hundred() {
    for (nm, shown) in [
        (0.0, "0.0"),
        (99.94, "99.9"),
        (99.96, "100"),
        (242.4, "242"),
    ] {
        assert_eq!(distance(nm), shown);
    }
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
    let [_, width, _] = BRACKET;
    let [_, half] = HEAD;
    let plan = like_the_figure();
    let foot = FIRST + 2.0 * PITCH + half;
    assert_eq!(reach(&told(plan), MAGENTA), [FIRST - width / 2.0, foot]);
    // Flown direct there is the arrow alone.
    let active = Some(ActiveLines { from: None, to: 5 });
    let direct = told(PlanList { active, ..plan });
    let top = FIRST + 2.0 * PITCH - half;
    assert_eq!(reach(&direct, MAGENTA), [top, foot]);
}

/// [2: FPL-044]
#[test]
fn the_thumb_goes_from_the_upper_to_the_lower_end_of_the_bar() {
    let thumb = |above| {
        let plan = PlanList {
            above,
            ..like_the_figure()
        };
        let [wide, _] = THUMB;
        let seen = told(plan);
        let mut areas = areas(&seen, BAR_COLOUR).into_iter();
        let is_thumb = |corners: &Vec<[f32; 2]>| {
            let xs = corners.iter().map(|[x, _]| *x);
            corners.len() == 4 && xs.fold(f32::MIN, f32::max) == BAR_X + wide / 2.0
        };
        let corners = areas.find(is_thumb).unwrap();
        let ys = corners.iter().map(|[_, y]| *y);
        [
            ys.clone().fold(f32::MAX, f32::min),
            ys.fold(f32::MIN, f32::max),
        ]
    };
    let [top, foot] = BAR;
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(thumb(0)[0], top), "{:?}", thumb(0));
    assert!(near(thumb(15)[1], foot), "{:?}", thumb(15));
    let middle = thumb(7)[0];
    assert!(middle > top && middle < foot);
}
