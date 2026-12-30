// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The course on the compass: its pointer with the bar of the deviation, the mark to or from a station, the
//! scale, the name of the source and the box with the figures.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-1 for the double pointer, and in #fig-2-16
//! and #fig-2-24 for the single one, which have the original size, to about half a unit.
//!
//! The phase of the flight and the distance beside the course are measured in #fig-2-22.
//! What stands there while the plan stays on its leg is measured in #fig-2-16 and #fig-2-30.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_plan::{Approach, Held, Phase};
use sim1000_avionics::navigation_source::{Course, Deviation, Leads, Source};
use sim1000_avionics::radios::Which;
use sim1000_avionics::setup::North;

use super::form::CENTRE;
use super::{DEGREES, HDG, SELECTED, TRUE};
use crate::colours::{AMBER, FIGURES, GREEN, IN_POINTER, MAGENTA, SIGN};
use crate::{direction, placed};

/// The box with the figures.
const BOX: Rect = Rect::new(551.8, SELECTED.y, 88.5, SELECTED.h);
/// The name of the source.
pub(super) const NAME: Text = Text::new(FaceId::Regular, 13.8, GREEN);
const NAME_AT: Point = pt(CENTRE.x - 44.0, CENTRE.y - 35.5);
/// The phase of the flight stands on the other side.
const PHASE_AT: Point = pt(CENTRE.x + 42.5, NAME_AT.y);
/// That the plan stays on its leg stands below it.
const HELD_AT: Point = pt(CENTRE.x + 36.5, CENTRE.y + 58.5);
/// That the place is only reckoned stands on the other side: 02177-03b#fig-5-83.
const RECKONED_AT: Point = pt(CENTRE.x - 37.0, HELD_AT.y);
/// The distance beside the course: its name, its figures and its unit, one behind the other about here.
const ACROSS_AT: Point = pt(CENTRE.x - 3.0, CENTRE.y + 36.5);
const ACROSS: [f32; 3] = [12.0, 14.0, 10.0];

/// How far the two dots on each side are from the middle; the second one is a deviation of one.
const DOTS: [f32; 2] = [31.4, 62.8];
const DOT: f32 = 4.2;
/// How far the bar goes to a side. Basis: assumed; no figure shows it farther out than here.
pub(super) const STOP: f32 = 80.0;

/// Along the pointer from the middle: its tip, the foot of its head, the end of the piece behind it, the
/// half of the bar, and both ends of the piece at the tail.
const TIP: f32 = 129.0;
const HEAD: f32 = 113.8;
const NEAR: f32 = 59.5;
const BAR: f32 = 54.5;
const TAIL: [f32; 2] = [60.5, 128.5];
/// Half the width of the head, and the width of the single line.
const HALF: f32 = 15.3;
const LINE: f32 = 5.0;
/// The double line: half of what is between the middles of its two lines, and how wide each is.
const DOUBLE: f32 = 4.0;
const EACH: f32 = 3.2;
/// The mark to or from a station: its foot and its tip from the middle, and half its foot.
const MARK: [f32; 2] = [60.0, 71.5];
const MARK_HALF: f32 = 10.8;

/// Magenta for what comes from the satellites, green for what comes from a station.
const fn colour(source: Source) -> Rgba8 {
    match source {
        Source::Satellites => MAGENTA,
        Source::Radio(_) => GREEN,
    }
}

/// The course with the colour of its source, and with that of what the place of the aircraft says of it.
pub(super) fn of(course: &Placed<Course>) -> (&Course, [Rgba8; 2]) {
    let (Placed::Measured(its) | Placed::Reckoned(its)) = course;
    let colour = colour(its.source);
    let (_, by_place) = placed::coloured(course.as_ref(), colour);
    (its, [colour, by_place])
}

pub(super) const fn name(course: &Course) -> &'static str {
    match (course.source, course.is_localizer) {
        (Source::Satellites, _) => "GPS",
        (Source::Radio(Which::First), false) => "VOR1",
        (Source::Radio(Which::Second), false) => "VOR2",
        (Source::Radio(Which::First), true) => "LOC1",
        (Source::Radio(Which::Second), true) => "LOC2",
    }
}

/// The name of the source, and with the plan the phase of the flight and how far the aircraft is beside the
/// course when the bar does not tell it. It says nothing of the heading and stays without one, as the box does.
pub(super) fn named(canvas: &mut Canvas<'_>, course: &Placed<Course>) {
    let (course, [colour, by_place]) = of(course);
    canvas.text(NAME_AT, NAME.coloured(colour), name(course));
    if let Some(phase) = phase(course) {
        let colour = colour_of_phase(course, by_place);
        canvas.text(PHASE_AT, NAME.coloured(colour), &phase);
    }
    beside(canvas, course, ACROSS_AT, [colour, by_place]);
}

/// The phase of the flight, or the scale of the bar if the crew has chosen that.
pub(super) fn phase(course: &Course) -> Option<String> {
    let phase = course.phase.map(|phase| match phase {
        Phase::Departure => "DPRT",
        Phase::Terminal => "TERM",
        Phase::Enroute => "ENR",
        Phase::Oceanic => "OCN",
        Phase::Approach(level) => match level {
            Approach::Lnav => "LNAV",
            Approach::LnavPlusV => "LNAV+V",
            Approach::Visual => "VISUAL",
            Approach::LnavVnav => "L/VNAV",
            Approach::Lp => "LP",
            Approach::LpPlusV => "LP+V",
            Approach::Lpv => "LPV",
        },
        Phase::MissedApproach => "MAPR",
    });
    // In which form a scale stands there is assumed: that of the page on which it is chosen.
    let chosen = course.chosen_nm.map(|nm| format!("{nm:.2}NM"));
    chosen.or_else(|| phase.map(str::to_owned))
}

/// The colour of the phase, where that of what comes of the place is `by_place`.
pub(super) const fn colour_of_phase(course: &Course, by_place: Rgba8) -> Rgba8 {
    if course.is_doubtful { AMBER } else { by_place }
}

/// That the plan stays on its leg, that this one is flown on a heading, and `at` this place the distance beside the
/// course.
pub(super) fn beside(
    canvas: &mut Canvas<'_>,
    course: &Course,
    at: Point,
    [colour, by_place]: [Rgba8; 2],
) {
    if let Some(held) = course.held {
        let word = match held {
            Held::ByCrew => "OBS",
            Held::ByPlan => "SUSP",
        };
        canvas.text(HELD_AT, NAME.coloured(colour), word);
    }
    // It has no line, and so no distance beside one. That it stands in the place of this one is assumed.
    if course.is_heading {
        canvas.text(at, NAME.coloured(colour), "HDG LEG");
    }
    let is_beyond = course.deviation.is_some_and(|deviation| match deviation {
        Deviation::Right(by) => by.abs() > 1.0,
        Deviation::AtStop { .. } => true,
    });
    if let Some(distance) = course.across_nm.filter(|_| is_beyond).and_then(across) {
        let [name, figures, unit] = ACROSS.map(|size| NAME.sized(size).coloured(by_place));
        let runs = [(name, "XTK "), (figures, distance.as_str()), (unit, "NM")];
        canvas.runs(at, Align::Centre, &runs);
    }
}

/// The sign that the place of the aircraft is only reckoned. It is there whatever the navigation goes by, as the
/// sign of the satellites is, and at an unusual attitude too. Basis: assumed.
pub(super) fn reckoned(canvas: &mut Canvas<'_>) {
    canvas.text(RECKONED_AT, NAME.coloured(AMBER), "DR");
}

/// The distance beside the course, on whichever side. Below ten miles it has two places behind the point, as
/// in the figure; that it has one below a hundred and none from there on is assumed.
pub(crate) fn across(nm: f64) -> Option<String> {
    match nm.abs() {
        near if near < 9.995 => Some(format!("{near:.2}")),
        near if near < 99.95 => Some(format!("{near:.1}")),
        far if far < 9_999.5 => Some(format!("{far:.0}")),
        _ => None,
    }
}

/// The box with the figures. A course that the crew has selected is no matter of the place, which is assumed.
pub(super) fn boxed(canvas: &mut Canvas<'_>, course: &Placed<Course>, north: North) {
    let (course, [colour, by_place]) = of(course);
    canvas.rounded(BOX, 5.0, Some(SIGN), None);
    let y = BOX.centre().y;
    let (label, colour) = match (course.source, course.held) {
        (Source::Radio(_), _) | (Source::Satellites, Some(Held::ByCrew)) => ("CRS", colour),
        (Source::Satellites, _) => ("DTK", by_place),
    };
    canvas.text(pt(BOX.x + 3.0, y), HDG, label);
    let degrees = direction::figures(course.degrees);
    let style = DEGREES.coloured(colour);
    let right = pt(BOX.right() - 2.0, y - 1.0);
    let runs = [
        (style, degrees.as_str()),
        (style.sized(TRUE), direction::letter(north)),
    ];
    canvas.runs(right, Align::Right, &runs);
}

/// The pointer and the scale, for a card whose upper end is at `heading`. There is none without a course.
pub(super) fn pointer(canvas: &mut Canvas<'_>, course: &Placed<Course>, heading: f32) {
    let (course, [colour, by_place]) = of(course);
    let Some(degrees) = course.degrees else {
        return;
    };
    let angle = f32::from(degrees) - heading;
    let is_double = course.source == Source::Radio(Which::Second);
    canvas.placed(CENTRE, angle.to_radians(), |canvas| {
        for dot in DOTS {
            for side in [-1.0, 1.0] {
                canvas.ring(pt(side * dot, 0.0), DOT, 1.3, FIGURES);
            }
        }
        if is_double {
            head_of_two(canvas, colour);
            two(canvas, 0.0, TAIL, colour);
        } else {
            let corners = [pt(0.0, -TIP), pt(HALF, -HEAD), pt(-HALF, -HEAD)];
            canvas.polygon(&corners, colour);
            piece(canvas, 0.0, [-HEAD, -NEAR], colour);
            piece(canvas, 0.0, TAIL, colour);
        }
        if let Some(leads) = course.leads {
            mark(canvas, leads, colour);
        }
        if let Some(deviation) = course.deviation {
            let [_, one] = DOTS;
            let x = match deviation {
                Deviation::Right(by) => (by as f32 * one).clamp(-STOP, STOP),
                Deviation::AtStop { right: true } => STOP,
                Deviation::AtStop { right: false } => -STOP,
            };
            if is_double {
                two(canvas, x, [-BAR, BAR], by_place);
            } else {
                piece(canvas, x, [-BAR, BAR], by_place);
            }
        }
    });
}

/// The mark, whose tip shows the way to the station along the course.
fn mark(canvas: &mut Canvas<'_>, leads: Leads, colour: Rgba8) {
    let way = match leads {
        Leads::To => -1.0,
        Leads::From => 1.0,
    };
    let [foot, tip] = MARK.map(|along| along * way);
    let corners = [pt(0.0, tip), pt(MARK_HALF, foot), pt(-MARK_HALF, foot)];
    canvas.polygon(&corners, colour);
}

/// A single line at `x` from one place along the pointer to another. It ends there: a line that is stroked
/// would close the gaps beside the bar with its caps.
fn piece(canvas: &mut Canvas<'_>, x: f32, [from, to]: [f32; 2], colour: Rgba8) {
    canvas.fill(Rect::new(x - LINE / 2.0, from, LINE, to - from), colour);
}

/// Two lines beside `x` with closed ends, from one place along the pointer to another.
fn two(canvas: &mut Canvas<'_>, x: f32, [from, to]: [f32; 2], colour: Rgba8) {
    let inset = EACH / 2.0;
    let (top, foot) = (from + inset, to - inset);
    let corners = [
        pt(x - DOUBLE, top),
        pt(x + DOUBLE, top),
        pt(x + DOUBLE, foot),
        pt(x - DOUBLE, foot),
    ];
    canvas.edged_polygon(&corners, IN_POINTER, EACH, colour);
}

/// The head of the double pointer, through which the card is seen, in one with the two lines behind it.
fn head_of_two(canvas: &mut Canvas<'_>, colour: Rgba8) {
    let (inside, foot) = (HEAD - EACH / 2.0, -NEAR - EACH / 2.0);
    let line = Rect::new(-DOUBLE, -inside, 2.0 * DOUBLE, inside + foot);
    canvas.fill(line, IN_POINTER);
    let (tip, half) = (TIP - 4.0, HALF - 1.8);
    let corners = [
        pt(0.0, -tip),
        pt(half, -inside),
        pt(DOUBLE, -inside),
        pt(DOUBLE, foot),
        pt(-DOUBLE, foot),
        pt(-DOUBLE, -inside),
        pt(-half, -inside),
    ];
    canvas.outline(&corners, EACH, colour);
}

#[cfg(test)]
mod tests;
