// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan on a map: 02177-03b#tab-5-10.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::map::{Along, Mark, Piece, Route, RoutePoint, Stands};

use super::marks::{Thing, symbol};
use super::view::View;
use crate::colours::{BLACK, MAGENTA, WHITE};

/// The width of the leg that is flown and of those ahead, of the others, and of a corner that is cut.
const THICK: f32 = 5.0;
const THIN: f32 = 3.0;
const CORNER: f32 = 1.5;
/// Of a leg that is flown already or lies in another phase.
const GREYER: Rgba8 = Rgba8::rgb(200, 200, 200);
/// An arrowhead: how long and how wide it is, and how far it is from one to the next on a heading and on the way to
/// the next course.
const HEAD: [f32; 2] = [14.0, 7.0];
const HEADINGS: f32 = 32.0;
const JOINING: f32 = 16.0;
/// The squares on such a way of a later leg: their sides, and how far it is from one to the next.
const SQUARE: f32 = 3.0;
const SQUARES: f32 = 7.0;
/// A waypoint that is flown over: its radius, the ring in it and the arms of its cross.
const TEAL: Rgba8 = Rgba8::rgb(0, 150, 150);
const OVERFLOWN: f32 = 7.5;
const IN_IT: [f32; 2] = [5.0, 1.2];
/// The end of a leg that ends at no waypoint: the radius of its disc and of the dark middle.
const PATH_FIX: [f32; 2] = [4.0, 1.8];
/// The label of a waypoint: where its lower left corner lies from the waypoint, its height, and how far it reaches
/// beyond the letters.
const LABEL_AT: [f32; 2] = [4.5, -5.0];
pub(super) const LABEL_HIGH: f32 = 17.0;
const LABEL_BESIDE: f32 = 3.0;
const LABEL: Text = Text::new(FaceId::Bold, 10.0, BLACK);
/// The ground of that of the active one.
const DARK: Rgba8 = Rgba8::rgb(20, 26, 30);
const FRAME: f32 = 1.5;

/// What is drawn of the plan, the leg that is flown over the others. The waypoint that the map is about has a sign of
/// its own.
pub(super) fn things<'a>(view: &View, route: &'a Route, subject: Option<&Mark>) -> Vec<Thing<'a>> {
    let mut things = Vec::new();
    for stands in [Stands::Apart, Stands::Ahead, Stands::Active] {
        let its = route.pieces.iter().filter(|piece| piece.stands == stands);
        its.for_each(|piece| way(&mut things, view, piece));
    }
    for is_active in [false, true] {
        let its = route
            .points
            .iter()
            .filter(|point| point.is_active == is_active)
            .filter(|point| subject.is_none_or(|subject| !subject.at.is_near(point.at)));
        things.extend(its.map(Thing::End));
    }
    things
}

fn way(things: &mut Vec<Thing<'_>>, view: &View, piece: &Piece) {
    let (width, colour) = match piece.stands {
        Stands::Active => (THICK, MAGENTA),
        Stands::Ahead => (THICK, WHITE),
        Stands::Apart => (THIN, GREYER),
    };
    let is_near = piece.is_next || piece.stands == Stands::Active;
    let mut line = |width| {
        let chains = view.chains(&piece.line).into_iter();
        things.extend(chains.map(|chain| Thing::Leg(chain, width, colour)));
    };
    match piece.along {
        Along::Course => return line(width),
        Along::Corner => return line(CORNER),
        Along::Heading | Along::Joining => {}
    }
    for chain in view.whole(&piece.line) {
        let along = |step| view.beads(&chain, step);
        things.push(match piece.along {
            Along::Joining if is_near => Thing::Arrows(along(JOINING), colour),
            Along::Joining => Thing::Squares(along(SQUARES), colour),
            _ => Thing::Arrows(along(HEADINGS), colour),
        });
    }
}

pub(super) fn arrows(canvas: &mut Canvas<'_>, beads: &[(Point, f32)], colour: Rgba8) {
    let [long, wide] = HEAD;
    for (at, angle) in beads {
        let foot = polar(*at, -long / 2.0, *angle);
        let side = angle + core::f32::consts::FRAC_PI_2;
        let corners = [
            polar(*at, long / 2.0, *angle),
            polar(foot, wide / 2.0, side),
            polar(foot, -wide / 2.0, side),
        ];
        canvas.polygon(&corners, colour);
    }
}

pub(super) fn squares(canvas: &mut Canvas<'_>, beads: &[(Point, f32)], colour: Rgba8) {
    for (at, _) in beads {
        canvas.fill(Rect::centred(*at, SQUARE, SQUARE), colour);
    }
}

/// Where the label of the waypoint `at` this place lies.
pub(super) fn plate(canvas: &mut Canvas<'_>, at: Point, ident: &str) -> Rect {
    let [x, y] = LABEL_AT;
    let wide = label_wide(canvas, ident);
    Rect::new(at.x + x, at.y + y - LABEL_HIGH, wide, LABEL_HIGH)
}

/// How wide the label of a waypoint is.
pub(super) fn label_wide(canvas: &mut Canvas<'_>, ident: &str) -> f32 {
    canvas.width(LABEL, ident) + 2.0 * LABEL_BESIDE
}

/// Writes the label on its `plate`.
pub(super) fn label(canvas: &mut Canvas<'_>, plate: Rect, ident: &str) {
    canvas.fill(plate, WHITE);
    canvas.text(plate.centre(), LABEL, ident);
}

/// Draws what ends a leg.
pub(super) fn point(canvas: &mut Canvas<'_>, view: &View, point: &RoutePoint) {
    // Its label can reach into the map from outside.
    let Some(at) = view.at(point.at).filter(|at| view.shows(*at, 100.0)) else {
        return;
    };
    let Some((ident, sign)) = &point.waypoint else {
        let [disc, middle] = PATH_FIX;
        canvas.disc(at, disc, WHITE);
        canvas.disc(at, middle, BLACK);
        return;
    };
    if point.is_overflown {
        let [ring, width] = IN_IT;
        canvas.disc(at, OVERFLOWN, TEAL);
        canvas.ring(at, ring, width, BLACK);
        canvas.line(pt(at.x - ring, at.y), pt(at.x + ring, at.y), width, BLACK);
        canvas.line(pt(at.x, at.y - ring), pt(at.x, at.y + ring), width, BLACK);
    } else {
        symbol(canvas, at, sign);
    }
    let plate = plate(canvas, at, ident);
    if !view.has_room(plate) {
        return;
    }
    if point.is_active {
        canvas.fill(plate, DARK);
        canvas.frame(plate, FRAME, WHITE);
        canvas.text(plate.centre(), LABEL.coloured(MAGENTA), ident.as_str());
    } else {
        label(canvas, plate, ident.as_str());
    }
}
