// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{EmptyNavDb, NavPoint};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::waypoint::{Found, Search};

use super::*;
use crate::seen::{Seen, Shape, right};
use sim1000_avionics::stored_plans::PlanName;
use sim1000_avionics::waypoint::Waypoint;

fn of(kind: PointKind) -> Waypoint {
    let point = NavPoint::new(Ident::new("ABC").unwrap(), kind, LatLon::new(1.0, 1.0));
    Waypoint::of_the_database(&point, &EmptyNavDb)
}

/// An airport whose longest runway has so many feet.
fn airport(ft: f64, is_towered: bool) -> Waypoint {
    let mut point = NavPoint::new(
        Ident::new("ABC").unwrap(),
        PointKind::Airport,
        LatLon::new(1.0, 1.0),
    );
    point.longest_runway_ft = Some(ft);
    point.towered = is_towered;
    Waypoint::of_the_database(&point, &EmptyNavDb)
}

/// The window in which this waypoint has been found, with the names of its boxes and their edges left out.
fn window(waypoint: Option<Waypoint>) -> Vec<Seen> {
    let list = PlanList {
        name: PlanName {
            ends: [None, None],
            ..PlanName::default()
        },
        lines: [None; _],
        procedures: [None; 3],
        above: 0,
        all: 0,
        active: None,
        on_name: None,
        cursor: None,
        window: Some(PlanWindow::Entry {
            search: Search::of(Entry {
                letters: *b"ABC   ",
                place: 0,
            }),
            is_dark: true,
            found: waypoint.map(|waypoint| Found {
                waypoint,
                has_others: false,
            }),
            way: Placed::default(),
            lists: None,
        }),
        menu: None,
    };
    let display = MultiFunctionDisplay {
        plan: Some(list),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

/// What only the waypoint brings in its ident box, beside letters and excluding the mini-map.
fn sign(waypoint: Waypoint) -> Vec<Seen> {
    let without = window(None);
    let mut seen = window(Some(waypoint));
    let in_ident = |one: &Seen| match &one.shape {
        Shape::Arc(at, _, _) | Shape::Disc(at, _) => at[1] < 200.0,
        Shape::Line(pts, _) | Shape::Area(pts) => pts.iter().all(|pt| pt[1] < 200.0),
        Shape::Text(..) => false,
    };
    seen.retain(|one| !without.contains(one) && in_ident(one));
    seen
}

fn colours(seen: &[Seen]) -> Vec<Rgba8> {
    let mut colours: Vec<_> = seen.iter().map(|one| one.colour).collect();
    colours.dedup();
    colours
}

/// The way across it in the table is 17 units.
///
/// [2: MAP-151]
#[test]
fn a_visual_point_is_a_triangle_in_a_ring_of_dashes() {
    let seen = sign(of(PointKind::VisualPoint));
    let dashes = |one: &&Seen| matches!(&one.shape, Shape::Line(ends, _) if ends.len() == 2);
    assert_eq!(seen.iter().filter(dashes).count(), 8);
    let corners = |one: &Seen| match &one.shape {
        Shape::Area(corners) => corners.clone(),
        _ => Vec::new(),
    };
    let inside: Vec<_> = seen.iter().flat_map(corners).collect();
    let ends = |one: &Seen| match &one.shape {
        Shape::Line(ends, _) if ends.len() == 2 => ends.clone(),
        _ => Vec::new(),
    };
    let ring: Vec<_> = seen.iter().flat_map(ends).collect();
    let width = |points: &[[f32; 2]]| {
        let x = points.iter().map(|[x, _]| *x);
        x.clone().fold(f32::MIN, f32::max) - x.fold(f32::MAX, f32::min)
    };
    assert_eq!(inside.len(), 3);
    assert!((width(&ring) + DASH - 17.0).abs() < 1.0, "{}", width(&ring));
    assert!(width(&inside) < width(&ring) - 3.0);
}

/// Blue is one with a tower, and a ring one without it and without a paved runway, however long that is.
///
/// [2: MAP-143, MAP-144]
#[test]
fn an_airport_tells_its_tower_its_surface_and_its_services() {
    for feet in [9_000.0, 3_000.0] {
        assert_eq!(colours(&sign(airport(feet, true))), [BLUE, WHITE]);
        let hard = sign(airport(feet, false));
        assert_eq!(colours(&hard), [PURPLE, WHITE]);
        // A ring has nothing in its middle.
        let mut soft = airport(feet, false);
        soft.is_soft = true;
        let ring = sign(soft);
        assert_eq!(colours(&ring), [PURPLE]);
        soft.has_services = true;
        let served = sign(soft);
        assert_eq!(served.len(), ring.len() + 4);
        assert_eq!(colours(&served), [PURPLE]);
        let mut towered = airport(feet, true);
        towered.is_soft = true;
        assert_eq!(colours(&sign(towered)), [BLUE, WHITE]);
    }
}

/// How far a sign reaches from its middle, left, up, right and down, and of how many lines and areas it is.
fn reach(sends: Option<NavaidKind>) -> ([f32; 4], [usize; 2]) {
    let mut waypoint = of(PointKind::Vor);
    waypoint.sends = sends;
    let (mut points, mut parts) = (Vec::new(), [0; 2]);
    for one in sign(waypoint) {
        assert_eq!(one.colour, CYAN);
        let (part, corners) = match one.shape {
            Shape::Line(corners, _) => (0, corners),
            Shape::Area(corners) => (1, corners),
            other => panic!("{other:?}"),
        };
        parts[part] += 1;
        points.extend(corners);
    }
    let [x, y] = [0, 1].map(|axis| points.iter().map(move |at| at[axis]));
    let least = |all: &mut dyn Iterator<Item = f32>| all.fold(f32::INFINITY, f32::min);
    let most = |all: &mut dyn Iterator<Item = f32>| all.fold(f32::NEG_INFINITY, f32::max);
    let sides = [
        least(&mut x.clone()),
        least(&mut y.clone()),
        most(&mut x.clone()),
        most(&mut y.clone()),
    ];
    let hexagon = sign(of(PointKind::Vor));
    let Shape::Line(corners, _) = &hexagon[0].shape else {
        panic!("{hexagon:?}");
    };
    let ends = |axis: usize| {
        let along = || corners.iter().map(|at| at[axis]);
        f32::midpoint(least(&mut along()), most(&mut along()))
    };
    let middle = [ends(0), ends(1)];
    let from = [0, 1, 2, 3].map(|side: usize| (sides[side] - middle[side % 2]).abs());
    (from, parts)
}

/// The five signs of 02177-03b#tab-5-3.
///
/// [2: MAP-149]
#[test]
fn a_station_has_the_sign_of_what_it_sends() {
    let is_near = |one: [f32; 4], other: [f32; 4]| {
        let apart = |(a, b): (f32, f32)| (a - b).abs();
        assert!(
            one.into_iter().zip(other).map(apart).all(|by| by < 0.05),
            "{one:?}"
        );
    };
    // The hexagon lies on one of its sides.
    let (hexagon, parts) = reach(Some(NavaidKind::Vor));
    is_near(hexagon, [5.0, 4.33, 5.0, 4.33]);
    assert_eq!(parts, [1, 0]);
    assert_eq!(reach(None), (hexagon, parts));
    // A square around a hexagon, and one with a cross.
    let (both, parts) = reach(Some(NavaidKind::VorDme));
    is_near(both, [5.0, 4.5, 5.0, 4.5]);
    assert_eq!(parts, [2, 0]);
    let (square, parts) = reach(Some(NavaidKind::Dme));
    is_near(square, both);
    assert_eq!(parts, [1, 2]);
    // One arm hangs down, and the two others reach to the sides and up.
    let (armed, parts) = reach(Some(NavaidKind::Vortac));
    is_near(armed, [5.905, 4.564, 5.905, 5.664]);
    assert_eq!(parts, [1, 3]);
    let (arms, parts) = reach(Some(NavaidKind::Tacan));
    is_near(arms, armed);
    assert_eq!(parts, [1, 0]);
}

#[test]
fn every_kind_of_waypoint_has_its_colour() {
    for (kind, colour) in [
        (PointKind::Vor, &[CYAN][..]),
        (PointKind::Ndb, &[PURPLE]),
        (PointKind::User, &[ORANGE]),
        (PointKind::Fix, &[CYAN, BLACK]),
        (PointKind::VisualPoint, &[ORANGE, BLACK]),
        (PointKind::City, &[]),
    ] {
        assert_eq!(colours(&sign(of(kind))), colour, "{kind:?}");
    }
}
