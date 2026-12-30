// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What looks ahead of the aircraft: its track, where it reaches the selected altitude and how far its fuel takes it. And
//! the arrow of the wind.
//!
//! Their look is derived: measured in 02177-03b#fig-5-18, 02177-03b#fig-5-19, 02177-03b#fig-5-20 and 02177-03b#fig-5-21.

use std::time::Duration;

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::map::{AltitudeArc, Line, Map, Reach, Vectors, WindArrow};

use super::marks::Thing;
use super::view::View;
use crate::colours::{AMBER, BLACK, CYAN, GREEN, WHITE};

/// A line and the dark one beneath it, by which it is seen over any ground.
const LINE: f32 = 2.0;
const DARK: f32 = 4.0;
/// The dots of the ring round the reserve: from one to the next, how long each is and how wide.
const STEP: f32 = 6.0;
const DOT: [f32; 2] = [3.0, 2.0];
/// The arc bulges ahead, whatever the range is: its radius, and how far it goes to each side.
const ARC: f32 = 67.0;
const HALF_DEG: i8 = 27;
/// The time at the ring, the ground beneath it, and from how many places round the ring one is chosen where it is seen.
const TIME: Text = Text::new(FaceId::Bold, 10.0, GREEN);
const TIME_ROOM: [f32; 2] = [54.0, 13.0];
const PLACES: u8 = 36;
/// The box with the wind: how far it stays from the upper right corner of the map, its size and its corners.
const FROM_CORNER: [f32; 2] = [6.0, 4.0];
const BOX: [f32; 2] = [77.0, 21.0];
const ROUND: f32 = 5.0;
const GROUND: Rgba8 = Rgba8::rgb(42, 48, 42);
const EDGE: Rgba8 = Rgba8::rgb(170, 172, 174);
const FIGURE: Text = Text::new(FaceId::Bold, 16.0, WHITE);
const UNIT: Text = Text::new(FaceId::Regular, 12.0, WHITE);
/// Where the figures end, and where the arrow has its middle, from the left edge of the box.
const FIGURES_END: f32 = 70.0;
const ARROW_AT: f32 = 12.0;
/// The arrow, pointing up, about its middle: its right half from the point to the foot.
const ARROW: [[f32; 2]; 4] = [[0.0, -9.5], [6.0, -2.0], [1.8, -2.0], [1.8, 9.5]];

/// The lines of them that are seen, the lowest first.
pub(super) fn things<'a>(view: &View, vectors: &Vectors) -> Vec<Thing<'a>> {
    let mut things = Vec::new();
    if let Some(fuel) = vectors.fuel {
        let is_short = fuel.to_the_reserve.is_none();
        let colour = if is_short { AMBER } else { GREEN };
        lines(
            &mut things,
            view,
            view.whole(&round(&fuel.to_the_last)),
            colour,
        );
        if let Some((reach, _)) = &fuel.to_the_reserve {
            for chain in view.whole(&round(reach)) {
                let dots = view.beads(&chain, STEP);
                if !dots.is_empty() {
                    let [long, wide] = DOT;
                    things.push(Thing::Dashes(dots.clone(), [long + 1.5, wide + 1.5], BLACK));
                    things.push(Thing::Dashes(dots, DOT, GREEN));
                }
            }
        }
    }
    if let Some(track) = &vectors.track {
        lines(&mut things, view, view.whole(track), CYAN);
    }
    if let Some(arc) = &vectors.altitude {
        lines(&mut things, view, vec![bow(view, arc)], CYAN);
    }
    things
}

fn lines(things: &mut Vec<Thing<'_>>, view: &View, chains: Vec<Vec<Point>>, colour: Rgba8) {
    let seen = view.cut(chains);
    things.extend(
        seen.iter()
            .map(|chain| Thing::Leg(chain.clone(), DARK, BLACK)),
    );
    things.extend(
        seen.into_iter()
            .map(|chain| Thing::Leg(chain, LINE, colour)),
    );
}

/// The ring at the end of this reach.
const fn round(reach: &Reach) -> Line {
    Line::Arc {
        centre: reach.middle,
        radius_nm: reach.radius_nm as f32,
        from_deg: 0.0,
        sweep_deg: 360.0,
    }
}

/// The arc across the track. Nothing where its place is not on the maps.
fn bow(view: &View, arc: &AltitudeArc) -> Vec<Point> {
    let Some(at) = view.at(arc.at) else {
        return Vec::new();
    };
    let ahead = view.turned(arc.track_deg);
    let middle = polar(at, -ARC, ahead);
    let corner = |aside: i8| polar(middle, ARC, ahead + f32::from(aside).to_radians());
    (-HALF_DEG..=HALF_DEG).step_by(3).map(corner).collect()
}

/// Writes how long it takes until only the reserve is left, at the uppermost place of its ring that is seen.
pub(super) fn time(canvas: &mut Canvas<'_>, view: &View, vectors: &Vectors) {
    let Some((reach, left)) = vectors.fuel.and_then(|fuel| fuel.to_the_reserve) else {
        return;
    };
    let up_deg = view.projection.up_true_deg;
    let place = |step: u8| {
        // To the right and to the left by turns.
        let aside = f64::from(step.div_ceil(2)) * 360.0 / f64::from(PLACES);
        let aside = if step.is_multiple_of(2) {
            -aside
        } else {
            aside
        };
        let at = reach.middle.place().moved(up_deg + aside, reach.radius_nm);
        view.of(at)
            .map(|at| Rect::centred(at, TIME_ROOM[0], TIME_ROOM[1]))
    };
    let is_seen = |field: &Rect| {
        let [wide, high] = TIME_ROOM;
        let inner = view.window.inset(1.0);
        let is_in = inner.contains(pt(field.x, field.y))
            && inner.contains(pt(field.x + wide, field.y + high));
        is_in && view.has_room(*field)
    };
    if let Some(field) = (0..PLACES).filter_map(place).find(is_seen) {
        canvas.fill(field, BLACK);
        canvas.text(field.centre(), TIME, &written(left));
    }
}

/// So many whole hours and minutes.
fn written(left: Duration) -> String {
    let minutes = left.as_secs() / 60;
    format!("{:02}h {:02}m", minutes / 60, minutes % 60)
}

/// Draws the box with the wind in the upper right corner of the map.
pub(super) fn wind(canvas: &mut Canvas<'_>, view: &View, map: &Map) {
    let Some(WindArrow { to_deg, speed_kt }) = map.vectors.wind.filter(|_| map.tells_directions())
    else {
        return;
    };
    let ([beside, below], [wide, high]) = (FROM_CORNER, BOX);
    let field = Rect::new(
        view.window.right() - beside - wide,
        view.window.y + below,
        wide,
        high,
    );
    canvas.rounded(field, ROUND, Some(GROUND), Some((1.5, EDGE)));
    let figure = format!("{speed_kt:.0}");
    let y = field.centre().y;
    canvas.runs(
        pt(field.x + FIGURES_END, y),
        Align::Right,
        &[(FIGURE, &figure), (UNIT, "KT")],
    );
    let middle = pt(field.x + ARROW_AT, y);
    let (sin, cos) = view.turned(to_deg).sin_cos();
    let left = ARROW.iter().rev().map(|[x, y]| [-x, *y]);
    let corners: Vec<_> = ARROW
        .into_iter()
        .chain(left)
        .map(|[x, y]| pt(middle.x + x * cos - y * sin, middle.y + x * sin + y * cos))
        .collect();
    canvas.outline(&corners, 3.0, BLACK);
    canvas.polygon(&corners, WHITE);
}
