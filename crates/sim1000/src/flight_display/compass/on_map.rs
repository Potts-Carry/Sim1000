// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The course on the card with a map: the head of its pointer at the rim, and above the heading a box with the
//! deviation between the name of the source and the phase of the flight.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-17 and #fig-5-2, to about half a unit. In them is one
//! line with the signs of the satellites; what differs with a station is assumed.

use sim_glass::{Canvas, Point, Rect, Rgba8, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::navigation_source::{Course, Deviation, Leads, Source};
use sim1000_avionics::radios::Which;

use super::course::{self, NAME};
use super::form::Form;
use crate::colours::{BLACK, FIGURES, SIGN, WHITE};

/// The box with the deviation, and its line in the middle.
const BOX: Rect = Rect::new(371.0, 397.0, 179.0, 24.0);
const EDGE: f32 = 1.0;
/// The name of the source at its left, and the phase of the flight at its right.
const SOURCE: Rect = Rect::new(311.0, 397.5, 59.0, 23.0);
const PHASE: Rect = Rect::new(551.0, 397.5, 92.0, 23.0);
/// How far the two dots on each side are from the middle; the second one is a deviation of one.
const DOTS: [f32; 2] = [35.8, 71.2];
const DOT: f32 = 3.0;
/// Half the width of the sign and half its height, and how far it goes to a side.
const HALF: [f32; 2] = [10.0, 9.8];
const STOP: f32 = 79.0;
/// The distance beside the course stands below the aircraft. Basis: assumed.
const ACROSS_AT: Point = pt(457.0, 690.0);

/// Of the pointer: its tip, the foot of its head and the end of the line behind it from the middle of the card, half
/// the width of the head, the width of the line, and the dark edge round both.
const TIP: f32 = 158.7;
const FOOT: f32 = 146.5;
const END: f32 = 128.0;
const HEAD: f32 = 12.4;
const LINE: f32 = 5.5;
const DARK: f32 = 1.7;
/// The two lines of the pointer for the second station: half of what is between their middles, and how wide each is.
const APART: f32 = 4.0;
const EACH: f32 = 3.2;

/// The deviation with what stands beside it. It says nothing of the heading and stays without one.
pub(super) fn named(canvas: &mut Canvas<'_>, course: &Placed<Course>) {
    let (course, [colour, by_place]) = course::of(course);
    canvas.fill(SOURCE, SIGN);
    canvas.text(SOURCE.centre(), NAME.coloured(colour), course::name(course));
    if let Some(phase) = course::phase(course) {
        canvas.fill(PHASE, SIGN);
        canvas.text(
            PHASE.centre(),
            NAME.coloured(course::colour_of_phase(course, by_place)),
            &phase,
        );
    }
    course::beside(canvas, course, ACROSS_AT, [colour, by_place]);
    canvas.fill(BOX, SIGN);
    canvas.frame(BOX, EDGE, WHITE);
    let middle = BOX.centre();
    for dot in DOTS {
        for side in [-1.0, 1.0] {
            canvas.ring(pt(middle.x + side * dot, middle.y), DOT, 1.3, FIGURES);
        }
    }
    if let Some(deviation) = course.deviation {
        let [_, one] = DOTS;
        let aside = match deviation {
            Deviation::Right(by) => (by as f32 * one).clamp(-STOP, STOP),
            Deviation::AtStop { right: true } => STOP,
            Deviation::AtStop { right: false } => -STOP,
        };
        sign(canvas, pt(middle.x + aside, middle.y), course, by_place);
    }
}

/// The sign of the deviation: a diamond for a localizer, and otherwise an arrowhead, which points to the tail of the
/// aircraft once the station lies behind: requirements PFD-090 and PFD-091.
fn sign(canvas: &mut Canvas<'_>, at: Point, course: &Course, colour: Rgba8) {
    let [wide, high] = HALF;
    if course.is_localizer {
        let corners = [
            pt(at.x, at.y - high),
            pt(at.x + wide, at.y),
            pt(at.x, at.y + high),
            pt(at.x - wide, at.y),
        ];
        canvas.polygon(&corners, colour);
        return;
    }
    let up = if course.leads == Some(Leads::From) {
        -high
    } else {
        high
    };
    let corners = [
        pt(at.x, at.y - up),
        pt(at.x + wide, at.y + up),
        pt(at.x - wide, at.y + up),
    ];
    canvas.polygon(&corners, colour);
}

/// The head of the pointer at the rim, for a card whose upper end is at `heading`. There is none without a course.
pub(super) fn pointer(canvas: &mut Canvas<'_>, course: &Placed<Course>, form: &Form, heading: f32) {
    let (course, [colour, _]) = course::of(course);
    let Some(degrees) = course.degrees else {
        return;
    };
    let is_double = course.source == Source::Radio(Which::Second);
    let angle = f32::from(degrees) - heading;
    canvas.placed(form.centre, angle.to_radians(), |canvas| {
        let head = [pt(0.0, -TIP), pt(HEAD, -FOOT), pt(-HEAD, -FOOT)];
        canvas.edged_polygon(&head, colour, DARK, BLACK);
        let lines: &[(f32, f32)] = if is_double {
            &[(-APART, EACH), (APART, EACH)]
        } else {
            &[(0.0, LINE)]
        };
        let line = |x: f32, wide: f32| Rect::new(x - wide / 2.0, -FOOT, wide, FOOT - END);
        for (x, wide) in lines {
            canvas.fill(line(*x, wide + 2.0 * DARK), BLACK);
        }
        for (x, wide) in lines {
            canvas.fill(line(*x, *wide), colour);
        }
    });
}

#[cfg(test)]
mod tests;
