// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::{CanvasBuffers, Faces};

use super::*;
use crate::seen::{At, lines, scene};

const WINDOW: Rect = Rect::new(100.0, 100.0, 800.0, 600.0);
const RED: Rgba8 = Rgba8::rgb(255, 0, 0);

/// The lines of this way on a map that looks at `middle`, with so many miles to a hundred units.
fn drawn(middle: LatLon, nm: f64, ends: [LatLon; 2]) -> Vec<[At; 2]> {
    let there = MapProjection {
        lat_deg: middle.lat_deg,
        lon_deg: middle.lon_deg,
        zoom: MapProjection::zoom_for(middle.lat_deg, nm * 1_852.0, 100.0),
        up_true_deg: 0.0,
        rect: WINDOW,
    };
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let drawn = buffers.scene(|canvas| draw(canvas, &there, WINDOW, ends, (3.0, RED)));
    lines(&scene(&drawn.unwrap()), RED, 3.0)
}

/// An aircraft in the middle of a way of 2,400 miles is on it, on the smallest map and on a large one.
#[test]
fn the_way_leads_through_the_places_on_it() {
    let ends = [LatLon::new(40.0, -74.0), LatLon::new(50.0, -10.0)];
    let course_deg = ends[0].course_deg(ends[1]);
    for nm in [0.04, 1.0, 25.0, 1_000.0] {
        for flown in [0.2, 0.5, 0.9] {
            let way_nm = ends[0].distance_nm(ends[1]) * flown;
            let lines = drawn(ends[0].moved(course_deg, way_nm), nm, ends);
            let away = lines.iter().map(|line| from_middle(*line));
            let away = away.fold(f32::MAX, f32::min);
            assert!(away < 1.0, "{away} at {nm}, {flown}");
            assert!(lines.len() < 200, "{}", lines.len());
        }
    }
}

/// How far the middle of the window is from a line.
fn from_middle([a, b]: [At; 2]) -> f32 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let to = [500.0 - a[0], 400.0 - a[1]];
    let long = along[0].hypot(along[1]);
    let part = (along[0] * to[0] + along[1] * to[1]) / (long * long);
    let part = part.clamp(0.0, 1.0);
    (to[0] - along[0] * part).hypot(to[1] - along[1] * part)
}

/// Over the date line it is the short way, and one that is nowhere near is not drawn.
#[test]
fn it_is_drawn_where_it_is_seen() {
    let over = [LatLon::new(0.0, 179.0), LatLon::new(0.0, -179.0)];
    let lines = drawn(LatLon::new(0.0, 180.0), 60.0, over);
    let long: f32 = lines.iter().map(|[a, b]| (b[0] - a[0]).abs()).sum();
    assert!((long - 200.0).abs() < 1.0, "{long}");
    assert_eq!(drawn(LatLon::new(40.0, 0.0), 60.0, over).len(), 0);
    let same = LatLon::new(0.0, 0.0);
    assert_eq!(drawn(same, 60.0, [same; 2]).len(), 0);
}

/// A line that leads out of the window on both sides goes to its edges.
#[test]
fn it_is_drawn_up_to_the_edge() {
    let far = [LatLon::new(0.0, -5.0), LatLon::new(0.0, 5.0)];
    let lines = drawn(LatLon::new(0.0, 0.0), 10.0, far);
    let across = lines.iter().flatten().map(|at| at[0]);
    let ends = [
        across.clone().fold(f32::MAX, f32::min),
        across.fold(f32::MIN, f32::max),
    ];
    assert!(ends[0] <= 100.0 && ends[1] >= 900.0, "{ends:?}");
}

/// What is beyond the edge is cut off there.
#[test]
fn a_line_ends_at_the_edge() {
    let window = Rect::new(0.0, 0.0, 10.0, 10.0);
    let cut = |a: At, b: At| {
        let ends = cut([a, b].map(|[x, y]| pt(x, y)), window);
        ends.map(|ends| ends.map(|end| [end.x, end.y]))
    };
    assert_eq!(cut([2.0, 3.0], [4.0, 5.0]), Some([[2.0, 3.0], [4.0, 5.0]]));
    let across = [[0.0, 5.0], [10.0, 5.0]];
    assert_eq!(cut([-1e6, 5.0], [1e6, 5.0]), Some(across));
    assert_eq!(
        cut([5.0, 30.0], [5.0, 5.0]),
        Some([[5.0, 10.0], [5.0, 5.0]])
    );
    assert_eq!(cut([-1.0, 5.0], [-1.0, 9.0]), None);
    assert_eq!(cut([-5.0, 4.0], [4.0, -5.0]), None);
}
