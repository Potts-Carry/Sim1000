// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan on a map: 02177-03b#tab-5-10.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::leg_name::LegEnd;
use sim1000_avionics::map::{Along, Map, Piece, Route, RoutePoint, Stands};

use super::marks::{Thing, symbol};
use super::view::View;
use super::way_down::overlap;
use crate::colours::{BLACK, MAGENTA, WHITE};
use crate::procedure_loading;

/// The width of the leg that is flown and of those ahead, of the others, of the extended OBS course, and of a corner
/// that is cut.
const THICK: f32 = 5.0;
const THIN: f32 = 3.0;
const OBS_LINE: f32 = 2.0;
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
/// A point on the way beside a waypoint: its square, the dark middle of that, and the colour between the rim and the
/// middle. How far it is from its waypoint is written beside it, on no ground: 02177-03b#fig-5-60.
const BESIDE: [f32; 3] = [9.0, 7.0, 4.0];
const BESIDE_RIM: Rgba8 = Rgba8::rgb(202, 121, 58);
const FAR: Text = Text::new(FaceId::Bold, 10.0, WHITE);
/// The end of a leg that ends at no waypoint: the radius of its disc and of the dark middle.
const PATH_FIX: [f32; 2] = [4.0, 1.8];
/// The label at the end of a leg: where its lower left corner lies from that, its height, how far it reaches beyond the
/// letters, and how large the unit is behind an altitude.
const LABEL_AT: [f32; 2] = [4.5, -5.0];
pub(super) const LABEL_HIGH: f32 = 17.0;
const LABEL_BESIDE: f32 = 3.0;
const LABEL: Text = Text::new(FaceId::Bold, 10.0, BLACK);
const UNIT: f32 = 7.0;
/// The ground of that of the active one.
const DARK: Rgba8 = Rgba8::rgb(20, 26, 30);
const FRAME: f32 = 1.5;

/// What is drawn of the plan, the leg that is flown over the others. A waypoint that stands out on the `map` has a sign
/// of its own.
pub(super) fn things<'a>(view: &View, route: &'a Route, map: &Map) -> Vec<Thing<'a>> {
    let mut things = Vec::new();
    if let Some(obs) = &route.obs {
        let chains = view.chains(obs).into_iter();
        things.extend(chains.map(|chain| Thing::Leg(chain, OBS_LINE, MAGENTA)));
    }
    for stands in [Stands::Apart, Stands::Ahead, Stands::Active] {
        let its = route.pieces.iter().filter(|piece| piece.stands == stands);
        its.for_each(|piece| way(&mut things, view, piece));
    }
    for is_active in [false, true] {
        let its = route
            .points
            .iter()
            .filter(|point| point.is_active == is_active)
            .filter(|point| !map.marked().any(|mark| mark.at.is_near(point.at)));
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

/// Where the label of this `point` lies, which is `at` this place on the screen, and what stands on it: of a point
/// beside a waypoint only how far from that it is, as in 02177-03b#fig-5-60. None: there is no name for what ends its
/// leg.
pub(super) fn plate(
    canvas: &mut Canvas<'_>,
    at: Point,
    point: &RoutePoint,
) -> Option<(Rect, [(Text, String); 2])> {
    if point.name.end == LegEnd::Nameless {
        return None;
    }
    let (word, unit) = match point.name.along_nm {
        Some(nm) => (format!("{nm:+}"), ""),
        None => {
            let (word, unit, _) = procedure_loading::leg(&point.name);
            (word, unit)
        }
    };
    let runs = [(LABEL, word), (LABEL.sized(UNIT), unit.to_owned())];
    let mut wide = 2.0 * LABEL_BESIDE;
    for (style, word) in &runs {
        wide += canvas.width(*style, word);
    }
    let [x, y] = LABEL_AT;
    let plate = Rect::new(at.x + x, at.y + y - LABEL_HIGH, wide, LABEL_HIGH);
    Some((plate, runs))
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

/// Shifts a label plate clear of frame chrome when the default position overlaps it.
fn clear_plate(view: &View, at: Point, plate: Rect, kept: &[Rect]) -> Option<Rect> {
    let fits = |rect: Rect| {
        view.has_room(rect)
            && rect.x >= view.window.x
            && rect.y >= view.window.y
            && rect.right() <= view.window.right()
            && rect.bottom() <= view.window.bottom()
    };
    let clear = |rect: Rect| !kept.iter().any(|box_rect| overlap(box_rect, &rect));
    if view.has_room(plate) && clear(plate) {
        return Some(plate);
    }
    let (w, h) = (plate.w, plate.h);
    let [x, y] = LABEL_AT;
    let gap = 2.0;
    let mut sides = vec![
        Rect::new(at.x + x, at.y + 8.0, w, h),
        Rect::new(at.x + 10.0, at.y - h / 2.0, w, h),
        Rect::new(at.x - x - w, at.y + y - h, w, h),
        Rect::new(at.x - x - w, at.y + 8.0, w, h),
        Rect::new(at.x - 10.0 - w, at.y - h / 2.0, w, h),
    ];
    for hit in kept.iter().filter(|box_rect| overlap(box_rect, &plate)) {
        sides.push(Rect::new(hit.x + hit.w + gap, plate.y, w, h));
        sides.push(Rect::new(
            hit.x + hit.w + gap,
            hit.y + (hit.h - h) / 2.0,
            w,
            h,
        ));
        sides.push(Rect::new(plate.x, hit.y + hit.h + gap, w, h));
        sides.push(Rect::new(hit.x - gap - w, plate.y, w, h));
        sides.push(Rect::new(plate.x, hit.y - gap - h, w, h));
    }
    sides
        .into_iter()
        .find(|&rect| fits(rect) && clear(rect))
        .or_else(|| view.has_room(plate).then_some(plate))
}

/// Draws what ends a leg.
pub(super) fn point(canvas: &mut Canvas<'_>, view: &View, point: &RoutePoint, kept: &[Rect]) {
    // Its label can reach into the map from outside.
    let Some(at) = view.at(point.at).filter(|at| view.shows(*at, 100.0)) else {
        return;
    };
    let is_beside = point.name.along_nm.is_some();
    if is_beside {
        let [rim, middle, dark] = BESIDE;
        for (wide, colour) in [(rim, BLACK), (middle, BESIDE_RIM), (dark, BLACK)] {
            canvas.fill(Rect::centred(at, wide, wide), colour);
        }
    } else if point.sign.is_none() {
        let [disc, middle] = PATH_FIX;
        canvas.disc(at, disc, WHITE);
        canvas.disc(at, middle, BLACK);
    } else if point.is_overflown {
        let [ring, width] = IN_IT;
        canvas.disc(at, OVERFLOWN, TEAL);
        canvas.ring(at, ring, width, BLACK);
        canvas.line(pt(at.x - ring, at.y), pt(at.x + ring, at.y), width, BLACK);
        canvas.line(pt(at.x, at.y - ring), pt(at.x, at.y + ring), width, BLACK);
    } else if let Some(sign) = &point.sign {
        symbol(canvas, at, sign);
    }
    let label = plate(canvas, at, point).and_then(|(plate, runs)| {
        let placed = clear_plate(view, at, plate, kept)?;
        Some((placed, runs))
    });
    let Some((plate, runs)) = label else {
        return;
    };
    if is_beside {
        let [(_, far), _] = &runs;
        let colour = if point.is_active { MAGENTA } else { WHITE };
        canvas.edged_text(plate.centre(), FAR.coloured(colour), BLACK, far);
        return;
    }
    let colour = if point.is_active {
        canvas.fill(plate, DARK);
        canvas.frame(plate, FRAME, WHITE);
        MAGENTA
    } else {
        canvas.fill(plate, WHITE);
        BLACK
    };
    let runs = runs
        .each_ref()
        .map(|(style, word)| (style.coloured(colour), word.as_str()));
    canvas.runs(plate.centre(), Align::Centre, &runs);
}
