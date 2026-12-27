// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The shortest way between two places as it lies on the map, where it is no straight line.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, MapProjection, Point, Rect, Rgba8, pt};

/// How far a piece may lie beside the way that it stands for, units of the screen.
const BESIDE: f64 = 0.5;
/// How often a way is halved at most. The longest there is has pieces of 1.3 nautical miles then.
const HALVED: u32 = 13;
/// The radius of the earth, nautical miles.
const EARTH_NM: f64 = 3_440.0;

/// Draws the way between the `ends` where it crosses the `window`.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    there: &MapProjection,
    window: Rect,
    ends: [LatLon; 2],
    (wide, colour): (f32, Rgba8),
) {
    let [from, to] = ends;
    let (course_deg, whole_nm) = (from.course_deg(to), from.distance_nm(to));
    let middle = LatLon::new(there.lat_deg, there.lon_deg);
    let unit_nm = there.metres_per_pixel() / 1_852.0;
    // As far as the farthest corner. The scale of the map grows to the poles, so it is less than this.
    let sees_nm = f64::from(window.w.hypot(window.h)) * unit_nm;
    let place = |nm: f64| {
        let at = from.moved(course_deg, nm);
        there.project(at.lat_deg, at.lon_deg)
    };
    let mut open = vec![(0.0, whole_nm, 0)];
    while let Some((begins, ends, halved)) = open.pop() {
        let (half, long) = ((begins + ends) / 2.0, ends - begins);
        let away = middle.distance_nm(from.moved(course_deg, half));
        // A leg can begin where it ends, and is no line then.
        if long <= 0.0 || away > long / 2.0 + sees_nm {
            continue;
        }
        let beside = long * long / (8.0 * EARTH_NM) / unit_nm;
        if beside > BESIDE && halved < HALVED {
            // The first half comes first.
            open.push((half, ends, halved + 1));
            open.push((begins, half, halved + 1));
            continue;
        }
        if let Some([a, b]) = cut([place(begins), place(ends)], window.inset(-wide)) {
            canvas.line(a, b, wide, colour);
        }
    }
}

/// The part of a line that is in the window. A leg can end so far away that a screen cannot count to there.
fn cut([a, b]: [Point; 2], window: Rect) -> Option<[Point; 2]> {
    let (across, down) = (b.x - a.x, b.y - a.y);
    let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
    for (by, room) in [
        (-across, a.x - window.x),
        (across, window.right() - a.x),
        (-down, a.y - window.y),
        (down, window.bottom() - a.y),
    ] {
        if by < 0.0 {
            enters = enters.max(room / by);
        } else if by > 0.0 {
            leaves = leaves.min(room / by);
        } else if room < 0.0 {
            return None;
        }
    }
    let at = |part: f32| pt(a.x + across * part, a.y + down * part);
    (enters < leaves).then(|| [at(enters), at(leaves)])
}

#[cfg(test)]
mod tests;
