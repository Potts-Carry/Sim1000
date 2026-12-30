// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign that tells what a waypoint is.
//!
//! Sizes are derived: measured in 02177-03b#tab-5-3 and in 02177-03b#fig-5-83.

use core::f32::consts::TAU;

use avionics_base::navdata::{NavaidKind, PointKind};
use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::waypoint::{Letter, Sign};

use crate::colours::{BLACK, CYAN, ORANGE, WHITE};

/// An airport with a control tower, and one without. The second is the colour of a beacon too.
const BLUE: Rgba8 = Rgba8::rgb(48, 128, 245);
pub(crate) const PURPLE: Rgba8 = Rgba8::rgb(159, 50, 130);

/// The radius of an airport, and how wide the ring is that is one without a paved runway.
const AIRPORT: f32 = 8.0;
const RING: f32 = 3.0;
/// The bars around one that has services: how wide they are, and how far from the middle they reach.
const BAR: [f32; 2] = [4.0, 11.5];
/// Its runway, across the disc.
const RUNWAY: [f32; 2] = [3.0, 11.0];
/// The letter in its place.
const LETTER: Text = Text::new(FaceId::Bold, 9.5, WHITE);
/// The radius of the hexagon of a VOR: alone, and with a square around it.
const VOR: f32 = 5.0;
const VOR_IN_SQUARE: f32 = 3.8;
/// Half the width and half the height of the square of distance equipment.
const SQUARE: [f32; 2] = [5.0, 4.5];
/// The hexagon that has arms, how far the arms stand out of it, and the line of the arms alone.
const WITH_ARMS: f32 = 4.0;
const ARM: f32 = 2.2;
/// The dots of a beacon: the radius of each ring of them and their number, and the radius of a dot.
const BEACON: [(f32, u8); 2] = [(8.0, 16), (5.0, 10)];
const DOT: f32 = 0.8;
const CROSS: f32 = 2.5;
/// A locator: half the width and half the height of its dotted lid and how many dots that has, the ring in the
/// middle and how wide that is, and where the dashes beside the ring begin and end. As in 02177-03b#fig-5-33.
const LID: ([f32; 2], u8) = ([8.0, 4.0], 20);
const PUPIL: [f32; 2] = [1.75, 1.5];
const BESIDE: [f32; 2] = [3.5, 5.5];
/// Half the width of an intersection, and half its height.
const FIX: [f32; 2] = [6.5, 3.5];
/// A visual point: the radius of its ring and how wide that is, in how many dashes it is drawn and how much of the
/// way from one to the next each fills, and half the width and half the height of the triangle in it.
const VISUAL: f32 = 7.5;
const DASH: f32 = 1.5;
const DASHES: (u8, f32) = (8, 0.7);
const IN_RING: [f32; 2] = [5.0, 4.5];
/// The width of a waypoint of the crew, as in 02177-03b#fig-5-33.
const OWN: f32 = 7.0;

/// Draws `sign` with its middle `at`.
pub(crate) fn draw(canvas: &mut Canvas<'_>, at: Point, sign: &Sign) {
    match sign.kind {
        PointKind::Airport => airport(canvas, at, sign),
        PointKind::Vor => range(canvas, at, sign.sends),
        PointKind::Ndb if sign.sends == Some(NavaidKind::Locator) => locator(canvas, at),
        PointKind::Ndb => beacon(canvas, at),
        PointKind::User => {
            let square = Rect::new(at.x - OWN / 2.0, at.y - OWN / 2.0, OWN, OWN);
            canvas.fill(square, ORANGE);
        }
        PointKind::Fix => canvas.edged_polygon(&triangle(at, FIX), CYAN, 1.0, BLACK),
        PointKind::VisualPoint => visual(canvas, at),
        // None of them is a waypoint of a flight plan.
        PointKind::Runway | PointKind::City | PointKind::Centre | PointKind::FlightService => {}
    }
}

fn airport(canvas: &mut Canvas<'_>, at: Point, sign: &Sign) {
    let colour = if sign.is_towered { BLUE } else { PURPLE };
    if sign.has_services {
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
    if let Some(letter) = sign.letter {
        canvas.disc(at, AIRPORT, colour);
        let letter = match letter {
            Letter::Restricted => "R",
            Letter::Heliport => "H",
            Letter::Unknown => "?",
        };
        canvas.text(at, LETTER, letter);
        return;
    }
    // The guide has no blue ring: requirement MAP-144.
    if sign.is_soft && !sign.is_towered {
        canvas.ring(at, AIRPORT - RING / 2.0, RING, colour);
        return;
    }
    canvas.disc(at, AIRPORT, colour);
    let [wide, long] = RUNWAY;
    let runway = Rect::new(at.x - wide / 2.0, at.y - long / 2.0, wide, long);
    canvas.fill(runway, WHITE);
}

/// A station that tells a direction, a distance or both. One of which the database does not say what it sends has
/// the hexagon.
fn range(canvas: &mut Canvas<'_>, at: Point, sends: Option<NavaidKind>) {
    let [wide, high] = SQUARE;
    let square = Rect::new(at.x - wide, at.y - high, 2.0 * wide, 2.0 * high);
    match sends {
        Some(NavaidKind::VorDme) => {
            canvas.frame(square, 1.0, CYAN);
            canvas.outline(&around(at, VOR_IN_SQUARE, 6), 1.0, CYAN);
        }
        Some(NavaidKind::Dme) => {
            canvas.frame(square, 1.5, CYAN);
            canvas.fill(Rect::new(at.x - 1.5, at.y - 0.5, 3.0, 1.0), CYAN);
            canvas.fill(Rect::new(at.x - 0.5, at.y - 1.5, 1.0, 3.0), CYAN);
        }
        Some(NavaidKind::Vortac) => {
            canvas.outline(&around(at, WITH_ARMS, 6), 1.0, CYAN);
            for arm in arms(at) {
                canvas.polygon(&arm, CYAN);
            }
        }
        Some(NavaidKind::Tacan) => canvas.outline(&arms(at).concat(), 1.0, CYAN),
        Some(NavaidKind::Vor | NavaidKind::Ndb | NavaidKind::Locator) | None => {
            canvas.outline(&around(at, VOR, 6), 1.5, CYAN);
        }
    }
}

/// The three arms on the hexagon around `at`: the lowest, and then clockwise the two upper ones. The corners of all
/// of them in turn go around the whole.
fn arms(at: Point) -> [[Point; 4]; 3] {
    [0.25, 0.25 + 1.0 / 3.0, 0.25 + 2.0 / 3.0].map(|turn| {
        let corner = |turn: f32| {
            let (sin, cos) = (TAU * turn).sin_cos();
            pt(at.x + WITH_ARMS * cos, at.y + WITH_ARMS * sin)
        };
        let (sin, cos) = (TAU * turn).sin_cos();
        let out = |from: Point| pt(from.x + ARM * cos, from.y + ARM * sin);
        let [from, to] = [corner(turn - 1.0 / 12.0), corner(turn + 1.0 / 12.0)];
        [from, out(from), out(to), to]
    })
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

/// A beacon at a marker of an instrument landing system has the sign of an eye.
fn locator(canvas: &mut Canvas<'_>, at: Point) {
    let ([wide, high], dots) = LID;
    for dot in around(pt(0.0, 0.0), 1.0, dots) {
        canvas.disc(pt(at.x + wide * dot.x, at.y + high * dot.y), DOT, PURPLE);
    }
    let [radius, line] = PUPIL;
    canvas.ring(at, radius, line, PURPLE);
    let [from, to] = BESIDE;
    for left in [at.x - to, at.x + from] {
        canvas.fill(Rect::new(left, at.y - 0.5, to - from, 1.0), PURPLE);
    }
}

/// The ring has gaps through which the ground is seen.
fn visual(canvas: &mut Canvas<'_>, at: Point) {
    let (dashes, filled) = DASHES;
    let on = |place: f32| {
        let angle = TAU * place / f32::from(dashes);
        pt(at.x + VISUAL * angle.cos(), at.y + VISUAL * angle.sin())
    };
    for dash in (0..dashes).map(f32::from) {
        canvas.line(on(dash), on(dash + filled), DASH, ORANGE);
    }
    canvas.edged_polygon(&triangle(at, IN_RING), ORANGE, 1.0, BLACK);
}

/// A triangle that stands on its long side, with half its width and half its height around `at`.
fn triangle(at: Point, [wide, high]: [f32; 2]) -> [Point; 3] {
    [
        pt(at.x - wide, at.y + high),
        pt(at.x, at.y - high),
        pt(at.x + wide, at.y + high),
    ]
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
