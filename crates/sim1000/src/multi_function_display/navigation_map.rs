// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The navigation map: the ring with its range, the flight plan and the aircraft, on dark ground.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-5, in which a pixel is a unit, to about a unit;
//! the colour of the ground in 02177-03b#fig-5-9.

mod lines;

use sim_glass::{Align, Canvas, FaceId, LayerId, MapProjection, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::navigation_map::{MapPoint, NavigationMap, Reach};

use crate::colours::{AMBER, BLACK, CYAN, LABEL, MAGENTA, WHITE};

/// The map: from the strip of the engine to the right edge, and from the title to the softkeys.
pub(super) const FIELD: Rect = Rect::new(151.0, 56.0, 873.0, 682.0);
/// The middle of the ring, where the aircraft is, and its radius.
const MIDDLE: Point = pt(587.0, 393.0);
const RADIUS: f32 = 174.0;
const RING: f32 = 2.0;
/// The ground without anything on it.
const GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);

const REACH: Rect = Rect::new(434.0, 258.0, 48.0, 22.0);
/// The room at both ends of a range that is wider than the box of the figure, which is assumed.
const REACH_ROOM: f32 = 5.0;
const REACH_TEXT: Text = Text::new(FaceId::Regular, 15.0, CYAN);
const ORIENTATION: Rect = Rect::new(152.0, 57.0, 87.0, 16.0);
const ORIENTATION_TEXT: Text = Text::new(FaceId::Regular, 13.0, CYAN);
/// The arrow to the north, from its tip on, and its letter.
const NORTH: [Point; 4] = [
    pt(177.0, 79.5),
    pt(192.0, 119.0),
    pt(177.0, 112.0),
    pt(162.0, 119.0),
];
const NORTH_AT: Point = pt(177.0, 100.0);
const NORTH_TEXT: Text = Text::new(FaceId::Bold, 13.0, BLACK);

/// How wide the active leg is, and the others.
const ACTIVE: f32 = 5.0;
const OTHER: f32 = 3.0;
/// The name of a point: how far the box lies to the right and above, its height, and the room at both ends.
const NAME: Text = Text::new(FaceId::Bold, 14.0, BLACK).left();
const NAME_BY: [f32; 2] = [6.0, 4.0];
const NAME_HIGH: f32 = 18.0;
const NAME_ROOM: f32 = 4.0;

/// Metres in a nautical mile.
const MILE_M: f64 = 1_852.0;

/// Draws the map.
pub(super) fn draw(canvas: &mut Canvas<'_>, map: &NavigationMap) {
    canvas.layer(LayerId::Background);
    canvas.fill(FIELD, GROUND);
    canvas.layer(LayerId::Annunciation);
    canvas.clipped(FIELD, |canvas| {
        if let Some(at) = map.at {
            let radius = f64::from(RADIUS);
            let there = MapProjection {
                lat_deg: at.lat_deg,
                lon_deg: at.lon_deg,
                zoom: MapProjection::zoom_for(at.lat_deg, map.reach.nm() * MILE_M, radius),
                up_true_deg: 0.0,
                rect: around(MIDDLE),
            };
            plan(canvas, &there, map);
            canvas.ring(MIDDLE, RADIUS, RING, WHITE);
            reach(canvas, map.reach);
            aircraft(canvas, map.nose_deg);
        } else {
            // Where it stands, and its colour, are assumed.
            let style = Text::new(FaceId::Regular, 18.0, AMBER);
            canvas.text(MIDDLE, style, "NO GPS POSITION");
        }
        orientation(canvas);
    });
}

/// A rectangle with its middle here that covers the map.
fn around(middle: Point) -> Rect {
    Rect::centred(middle, 2.0 * FIELD.w, 2.0 * FIELD.h)
}

/// The legs, the active one over the others, and then the points with their names.
fn plan(canvas: &mut Canvas<'_>, there: &MapProjection, map: &NavigationMap) {
    let points = || map.points.iter().flatten();
    let mut before = None;
    for point in points() {
        if let Some(from) = before.filter(|_| point.is_joined && !point.is_active) {
            lines::draw(canvas, there, FIELD, [from, point.at], (OTHER, WHITE));
        }
        before = Some(point.at);
    }
    let active = points().find(|point| point.is_active);
    if let Some((from, to)) = map.flown_from.zip(active) {
        lines::draw(canvas, there, FIELD, [from, to.at], (ACTIVE, MAGENTA));
    }
    let others = points().filter(|point| !point.is_active);
    for point in others.chain(active) {
        let at = there.project(point.at.lat_deg, point.at.lon_deg);
        if FIELD.inset(-100.0).contains(at) {
            named(canvas, at, point);
        }
    }
}

/// The sign of a point: the square of a waypoint of the crew, and a small ring for every other. Their own
/// signs come with the navigation data.
fn named(canvas: &mut Canvas<'_>, at: Point, point: &MapPoint) {
    if point.is_of_crew {
        canvas.fill(Rect::centred(at, 12.0, 12.0), BLACK);
        canvas.fill(Rect::centred(at, 10.0, 10.0), Rgba8::rgb(234, 127, 44));
    } else {
        canvas.disc(at, 5.0, LABEL);
        canvas.ring(at, 2.5, 1.5, BLACK);
    }
    let Some(ident) = point.ident else {
        return;
    };
    let style = if point.is_active {
        NAME.coloured(MAGENTA)
    } else {
        NAME
    };
    let wide = canvas.width(style, ident.as_str()) + 2.0 * NAME_ROOM;
    let [right, up] = NAME_BY;
    let field = Rect::new(at.x + right, at.y - up - NAME_HIGH, wide, NAME_HIGH);
    canvas.fill(field, WHITE);
    if point.is_active {
        canvas.fill(field.inset(2.0), BLACK);
    }
    let begins = pt(field.x + NAME_ROOM, field.centre().y);
    canvas.text(begins, style, ident.as_str());
}

/// The box on the ring.
fn reach(canvas: &mut Canvas<'_>, reach: Reach) {
    let (figure, unit) = match reach {
        Reach::Feet(feet) => (feet, "FT"),
        Reach::Miles(nm) => (nm, "NM"),
    };
    let figure = figure.to_string();
    let runs = [
        (REACH_TEXT, figure.as_str()),
        (REACH_TEXT.sized(11.0), unit),
    ];
    let text = runs.iter().map(|(style, text)| canvas.width(*style, text));
    let wide = text.sum::<f32>() + 2.0 * REACH_ROOM;
    let field = Rect::centred(REACH.centre(), wide.max(REACH.w), REACH.h);
    canvas.rounded(field, 5.0, Some(GROUND), Some((RING, WHITE)));
    canvas.runs(REACH.centre(), Align::Centre, &runs);
}

/// The aircraft with its nose this way, or a disc without a nose.
fn aircraft(canvas: &mut Canvas<'_>, nose_deg: Option<f64>) {
    let Some(nose_deg) = nose_deg else {
        canvas.disc(MIDDLE, 18.5, LABEL);
        canvas.disc(MIDDLE, 6.0, GROUND);
        return;
    };
    canvas.placed(MIDDLE, nose_deg.to_radians() as f32, |canvas| {
        let part = |left: f32, top: f32, foot: f32| {
            [
                pt(-left, top),
                pt(left, top),
                pt(left, foot),
                pt(-left, foot),
            ]
        };
        // The body with its nose up, the tail, and the wing over both.
        for corners in [
            part(1.8, -7.0, 13.0),
            part(5.0, 11.0, 14.5),
            part(15.0, -3.5, 1.5),
        ] {
            canvas.edged_polygon(&corners, WHITE, 1.5, BLACK);
        }
    });
}

/// What is up, and the arrow to the north.
fn orientation(canvas: &mut Canvas<'_>) {
    canvas.rounded(ORIENTATION, 4.0, Some(GROUND), Some((1.0, LABEL)));
    canvas.text(ORIENTATION.centre(), ORIENTATION_TEXT, "NORTH UP");
    canvas.edged_polygon(&NORTH, LABEL, 1.0, BLACK);
    canvas.text(NORTH_AT, NORTH_TEXT, "N");
}

#[cfg(test)]
mod tests;
