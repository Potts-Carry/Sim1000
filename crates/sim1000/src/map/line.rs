// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A line on the earth as a chain of points on the screen.

use avionics_base::earth::LatLon;
use sim_glass::{MapProjection, Point, Rect, pt};
use sim1000_avionics::map::{Line, is_on_maps};

/// A chain leaves the true line by less than this, pixels.
const OFF: f64 = 0.5;
/// The radius of the earth, and a nautical mile.
const EARTH_NM: f64 = 3_440.0;
const NM: f64 = 1_852.0;
/// The most corners of one line, which only one from continent to continent needs at a short range.
const MOST: f64 = 480.0;
/// Of an arc, degrees from corner to corner.
const STEP_DEG: f64 = 4.0;
/// So far beyond the window a line still matters for what is drawn along it, pixels.
const BESIDE: f64 = 40.0;

/// Where this place falls on the screen. None: it lies beyond the edge of the maps.
pub(super) fn on_map(projection: &MapProjection, place: LatLon) -> Option<Point> {
    is_on_maps(place).then(|| projection.project(place.lat_deg, place.lon_deg))
}

/// How far a place that is seen in `window` can be from the middle of the map, nautical miles. A pixel is the more of a
/// mile the nearer it is to the equator, and most there.
fn reach_nm(projection: &MapProjection, window: Rect) -> f64 {
    let middle = projection.rect.centre();
    let far = |one: f32, other: f32, middle: f32| (one - middle).abs().max((other - middle).abs());
    let wide = far(window.x, window.right(), middle.x);
    let high = far(window.y, window.bottom(), middle.y);
    let pixels = f64::from(wide.hypot(high)) + BESIDE;
    pixels * projection.metres_per_pixel() / projection.lat_deg.to_radians().cos() / NM
}

/// A chain on the screen. Where the line leaves the map on one side to come back on the other, or goes round a pole
/// beyond its edge, it is another one.
pub(super) type Chain = Vec<Point>;

/// The parts of `line` on this map. None of one that is wholly outside its `window`.
pub(super) fn chains(line: &Line, projection: &MapProjection, window: Rect) -> Vec<Chain> {
    let half = sim_glass::TILE_PX * projection.zoom.exp2() / 2.0;
    let mut chains: Vec<Chain> = vec![Vec::new()];
    for place in parted(&places(line, projection, window)) {
        let point = place.and_then(|place| on_map(projection, place));
        let last = chains.last().and_then(|chain| chain.last());
        let far = |(point, last): (Point, &Point)| (point.x - last.x).hypot(point.y - last.y);
        // The short way round the earth leads the other way from here on.
        let is_round = point
            .zip(last)
            .is_some_and(|both| f64::from(far(both)) > half);
        if is_round || point.is_none() {
            chains.push(Vec::new());
        }
        if let Some(chain) = chains.last_mut() {
            chain.extend(point);
        }
    }
    chains.retain(|chain| chain.len() > 1);
    chains
}

/// The corners of a chain along `line`. None of one that is wholly outside the `window`.
fn places(line: &Line, projection: &MapProjection, window: Rect) -> Vec<LatLon> {
    let middle = LatLon::new(projection.lat_deg, projection.lon_deg);
    let reach_nm = reach_nm(projection, window);
    match *line {
        Line::Straight(ends) => {
            let [from, to] = ends.map(|end| end.place());
            let (long_nm, course) = (from.distance_nm(to), from.course_deg(to));
            let half = from.moved(course, long_nm / 2.0);
            if middle.distance_nm(half) > long_nm / 2.0 + reach_nm {
                return Vec::new();
            }
            let step_nm = (8.0 * EARTH_NM * OFF * projection.metres_per_pixel() / NM).sqrt();
            let steps = (long_nm / step_nm).ceil().clamp(1.0, MOST) as u32;
            let part = |step| from.moved(course, long_nm * f64::from(step) / f64::from(steps));
            (0..steps).map(part).chain([to]).collect()
        }
        Line::Arc {
            centre,
            radius_nm,
            from_deg,
            sweep_deg,
        } => {
            let [radius_nm, from_deg, sweep_deg] = [radius_nm, from_deg, sweep_deg].map(f64::from);
            let centre = centre.place();
            if middle.distance_nm(centre) > radius_nm + reach_nm {
                return Vec::new();
            }
            let steps = (sweep_deg.abs() / STEP_DEG).ceil().clamp(1.0, MOST) as u32;
            let round = |step| from_deg + sweep_deg * f64::from(step) / f64::from(steps);
            let part = |step| centre.moved(round(step), radius_nm);
            (0..=steps).map(part).collect()
        }
    }
}

/// These places as far as they are on the maps, with one at the edge where the way between two of them leads over it.
/// None: the way is parted there.
fn parted(places: &[LatLon]) -> Vec<Option<LatLon>> {
    let mut parted = Vec::with_capacity(places.len());
    let mut before: Option<LatLon> = None;
    for place in places {
        let edge = before.and_then(|before| match [before, *place].map(is_on_maps) {
            [true, false] => Some(edge(before, *place)),
            [false, true] => Some(edge(*place, before)),
            _ => None,
        });
        parted.extend(edge.map(Some));
        parted.push(Some(*place).filter(|place| is_on_maps(*place)));
        before = Some(*place);
    }
    parted
}

/// The last place that is on the maps between one that is and one that is `off` them.
fn edge(mut on: LatLon, mut off: LatLon) -> LatLon {
    // Each time the way is halved. The longest one is some hundred miles.
    for _ in 0..16 {
        let half = on.moved(on.course_deg(off), on.distance_nm(off) / 2.0);
        *(if is_on_maps(half) { &mut on } else { &mut off }) = half;
    }
    on
}

/// The places along `chain` that follow each other after `step` pixels, the first of them after half a step, with
/// the direction there, as far as they are seen in `window`.
pub(super) fn beads(chain: &[Point], step: f32, window: Rect) -> Vec<(Point, f32)> {
    let seen = window.inset(-step);
    let mut beads = Vec::new();
    // How far it is to the next one from the corner that was passed last.
    let mut rest = step / 2.0;
    for (from, to) in chain.iter().zip(chain.iter().skip(1)) {
        let (x, y) = (to.x - from.x, to.y - from.y);
        let long = x.hypot(y);
        if long > 0.0 {
            let ([first, last], angle) = (within(*from, [x, y], long, seen), x.atan2(-y));
            // Those before the window are passed over at once: a leg can be a million pixels long.
            let skipped = ((first - rest) / step).ceil().max(0.0);
            let mut at = rest + skipped * step;
            while at <= last {
                beads.push((pt(from.x + x / long * at, from.y + y / long * at), angle));
                at += step;
            }
            let passed = ((long - rest) / step).floor() + 1.0;
            rest = if rest > long {
                rest - long
            } else {
                rest + passed * step - long
            };
        }
    }
    beads
}

/// The first and the last place along a line from `from` that is in `window`, pixels from its beginning. The last
/// lies before the first where there is none.
fn within(from: Point, [x, y]: [f32; 2], long: f32, window: Rect) -> [f32; 2] {
    let mut part = [0.0_f32, long];
    let sides = [
        (from.x, x / long, window.x, window.right()),
        (from.y, y / long, window.y, window.bottom()),
    ];
    for (start, goes, least, most) in sides {
        let [first, last] = part;
        if goes.abs() < 1e-6 {
            if start < least || start > most {
                return [1.0, 0.0];
            }
        } else {
            let (one, other) = ((least - start) / goes, (most - start) / goes);
            part = [first.max(one.min(other)), last.min(one.max(other))];
        }
    }
    part
}
