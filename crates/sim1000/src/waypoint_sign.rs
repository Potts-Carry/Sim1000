// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign that tells what a waypoint is.
//!
//! Sizes and colours are derived: measured in 02177-03b#tab-5-3 and in 02177-03b#fig-5-83.
//!
//! Not here yet, for a waypoint does not have it: which of the five kinds a VOR is of.

use core::f32::consts::TAU;

use avionics_base::navdata::PointKind;
use sim_glass::{Canvas, Point, Rect, Rgba8, pt};
use sim1000_avionics::waypoint::Waypoint;

use crate::colours::{BLACK, CYAN, WHITE};
use crate::multi_function_display::user_page::ORANGE;

/// An airport with a control tower, and one without. The second is the colour of a beacon too.
const BLUE: Rgba8 = Rgba8::rgb(62, 126, 200);
const PURPLE: Rgba8 = Rgba8::rgb(157, 67, 137);

/// The radius of an airport, and how wide the ring is that is a small one.
const AIRPORT: f32 = 8.0;
const RING: f32 = 3.0;
/// The bars around one that has services: how wide they are, and how far from the middle they reach.
const BAR: [f32; 2] = [4.0, 11.5];
/// Its runway, across the disc.
const RUNWAY: [f32; 2] = [3.0, 11.0];
/// The radius of a VOR.
const VOR: f32 = 5.0;
/// The dots of a beacon: the radius of each ring of them and their number, and the radius of a dot.
const BEACON: [(f32, u8); 2] = [(8.0, 16), (5.0, 10)];
const DOT: f32 = 0.8;
const CROSS: f32 = 2.5;
/// Half the width of an intersection, and half its height.
const FIX: [f32; 2] = [6.5, 3.5];
/// The width of a waypoint of the crew, as in 02177-03b#fig-5-33.
const OWN: f32 = 7.0;

/// Draws the sign of `waypoint` with its middle `at`.
pub(crate) fn draw(canvas: &mut Canvas<'_>, at: Point, waypoint: &Waypoint) {
    match waypoint.kind {
        PointKind::Airport => airport(canvas, at, waypoint),
        PointKind::Vor => canvas.outline(&around(at, VOR, 6), 1.5, CYAN),
        PointKind::Ndb => beacon(canvas, at),
        PointKind::User => {
            let square = Rect::new(at.x - OWN / 2.0, at.y - OWN / 2.0, OWN, OWN);
            canvas.fill(square, ORANGE);
        }
        // That a visual point has the sign of an intersection is assumed.
        PointKind::Fix | PointKind::VisualPoint => {
            let [wide, high] = FIX;
            let corners = [
                pt(at.x - wide, at.y + high),
                pt(at.x, at.y - high),
                pt(at.x + wide, at.y + high),
            ];
            canvas.edged_polygon(&corners, CYAN, 1.0, BLACK);
        }
        // None of them is a waypoint of a flight plan.
        PointKind::Runway | PointKind::City | PointKind::Centre | PointKind::FlightService => {}
    }
}

fn airport(canvas: &mut Canvas<'_>, at: Point, waypoint: &Waypoint) {
    let colour = if waypoint.is_towered { BLUE } else { PURPLE };
    if waypoint.has_services {
        let ([wide, far], from) = (BAR, AIRPORT - 1.0);
        let long = far - from;
        for bar in [
            Rect::new(at.x - wide / 2.0, at.y - far, wide, long),
            Rect::new(at.x - wide / 2.0, at.y + from, wide, long),
            Rect::new(at.x - far, at.y - wide / 2.0, long, wide),
            Rect::new(at.x + from, at.y - wide / 2.0, long, wide),
        ] {
            canvas.fill(bar, colour);
        }
    }
    if waypoint.is_small_airport() {
        canvas.ring(at, AIRPORT - RING / 2.0, RING, colour);
        return;
    }
    canvas.disc(at, AIRPORT, colour);
    let [wide, long] = RUNWAY;
    let runway = Rect::new(at.x - wide / 2.0, at.y - long / 2.0, wide, long);
    canvas.fill(runway, WHITE);
}

fn beacon(canvas: &mut Canvas<'_>, at: Point) {
    for (radius, dots) in BEACON {
        for dot in around(at, radius, dots) {
            canvas.disc(dot, DOT, PURPLE);
        }
    }
    canvas.fill(
        Rect::new(at.x - CROSS, at.y - 0.5, 2.0 * CROSS, 1.0),
        PURPLE,
    );
    canvas.fill(
        Rect::new(at.x - 0.5, at.y - CROSS, 1.0, 2.0 * CROSS),
        PURPLE,
    );
}

/// So many points evenly around `at`, the first of them at its right.
fn around(at: Point, radius: f32, points: u8) -> Vec<Point> {
    let angles = (0..points).map(|point| TAU * f32::from(point) / f32::from(points));
    let place = |angle: f32| pt(at.x + radius * angle.cos(), at.y + radius * angle.sin());
    angles.map(place).collect()
}

/// The word for what it is. Basis: that of a beacon is sourced from 02177-03b#fig-5-24, and the others are
/// assumed, as the settings of the map write them.
pub(crate) const fn word(kind: PointKind) -> &'static str {
    match kind {
        PointKind::Airport => "APT",
        PointKind::Vor => "VOR",
        PointKind::Ndb => "NDB",
        PointKind::Fix => "INT",
        PointKind::VisualPoint => "VRP",
        PointKind::User => "USR",
        PointKind::Runway | PointKind::City | PointKind::Centre | PointKind::FlightService => "",
    }
}

#[cfg(test)]
mod tests;
